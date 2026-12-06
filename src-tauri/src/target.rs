//! The target contract: the audio, the exact phoneme timings, and the model's own parameters
//! for those phonemes.
//!
//! Every field comes from one upstream source, so the audio, the timeline and the targets
//! cannot disagree. See `lat.md/specs/target-spec.md`.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::OnceLock;

use chimera::anatomy::human::{BodyMix, HumanBody, BODY_CHILD, BODY_FEMALE, BODY_MALE};
use chimera::control::score::ControlKey;
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::inventory;
use chimera::phonetics::planner::{expand, plan_utterance, plan_phrases, PhraseInput, PlanOptions};
use chimera::phonetics::{Intonation, Plan, PlannedSegment, Segment};
use chimera::voice::human_voice::{HumanVoice, SourcePatch};
use serde::Serialize;

/// The engine's sample rate.
pub const FS: f64 = 48_000.0;

/// The slowest a word may be planned: a quarter speed.
pub const RATE_MIN: f64 = 0.25;

/// The fastest a word may be planned: twice speed.
pub const RATE_MAX: f64 = 2.0;

/// The target contract's version.
pub const SPEC_VERSION: u32 = 1;

/// Everything the app knows about the thing the learner is asked to say.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TargetSpec {
    pub version: u32,
    pub word: String,
    pub body: String,
    pub focus: Option<String>,
    pub sample_rate: u32,
    pub total_duration_s: f64,
    pub phonemes: Vec<PhonemeTarget>,
}

/// One phoneme of the target, with the parameters to score against.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PhonemeTarget {
    pub ipa: String,
    pub t0: f64,
    pub t1: f64,
    pub stress: Option<u8>,
    pub kind: String,
    pub targets: PhonemeTargets,
    pub duration_target_s: Option<f64>,
}

/// The physical parameters of one phoneme.
#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct PhonemeTargets {
    /// the articulators this phoneme controls strongly; the learner is asked to move these
    pub dominant: Vec<String>,
    /// target constriction area, cm²
    pub area_cm2: Option<f64>,
    /// F1, F2, F3 in Hz (vowels)
    pub formants_hz: Vec<f64>,
    /// articulator coordinates in cm, keyed by articulator name
    pub artic: BTreeMap<String, f64>,
}

/// A planned target, ready to play.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedTarget {
    pub spec: TargetSpec,
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

/// One phone of a word, held open: the constant sound of that position.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SustainedPhone {
    /// the phone's IPA, as the planner expands it
    pub ipa: String,
    /// the phone's kind, as the plan words it ("vowel", "fricative", "stop", …)
    pub kind: String,
    /// the pitch the phone is held at (Hz)
    pub f0: f64,
    /// how long the phone is held (s)
    pub duration_s: f64,
    /// where the hold starts playing (s from the start of the audio): the phone's own onset for a
    /// phone that has a steady sound, its release for a stop
    pub entry_s: f64,
    /// where the steady part of the hold starts (s from the start of the audio): the part after
    /// the transition into the phone
    pub loop_start_s: f64,
    /// where the steady part of the hold ends (s from the start of the audio): the part before
    /// the release
    pub loop_end_s: f64,
    /// the rendered audio, mono
    pub samples: Vec<f32>,
    /// the audio's sample rate (Hz)
    pub sample_rate: u32,
}

/// The transition into the held phone, as a fraction of the hold: the articulator reaches its
/// target over the gesture's ramp, and the breath has to arrive first.
const ONSET: f64 = 0.10;

/// The release at the end of the held phone, as a fraction of the hold: the folds part and the
/// voice thins out.
const RELEASE: f64 = 0.03;


/// The phone at `phone_index` in the word, held open for `seconds`.
///
/// THE BREATHE MECHANIC: the engine holds a sound open with `PlanOptions.open_end` — the same
/// flag upstream's Breathe button and its held notes use — and a phone's length is a duration
/// override on its own segment (`Segment.dur`). So the phone is planned with its length stretched
/// and the phrase left open: the voice reaches the phone and goes on sounding, which is a steady
/// vowel or a steady hiss. The alternative — playing a slice of the word again — articulates the
/// phone over and over, and a learner asked to imitate that hears a stutter, not a sound.
///
/// THE PHONE IS PLANNED ALONE, AT ITS OWN IPA: a diphthong is planned as two phones, and each
/// half is planned here on its own, so what is held at a position is that position's own sound
/// and not the nucleus it belongs to.
pub fn sustain_phone(
    word: &str,
    body_name: &str,
    phone_index: usize,
    seconds: f64,
) -> Result<SustainedPhone, String> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err(format!(
            "the hold must be a positive number of seconds, got {seconds:?}"
        ));
    }
    let b = body(body_name)?;
    let mix = body_mix(body_name)?;
    let base_f0 = text_f0(body_name);

    let plan = plan_word(word, body_name, 1.0)?;
    let phone = plan.segments.get(phone_index).ok_or_else(|| {
        format!(
            "{word:?} is planned as {} phones, so there is no phone {phone_index}",
            plan.segments.len()
        )
    })?;
    let f0 = pitch_at(&plan, phone, base_f0);

    let mut seg = source_segment(word, phone_index)?;
    seg.ipa = phone.ipa.clone();
    seg.dur = Some(seconds);
    seg.stress = phone.stress;
    seg.f0 = None;
    seg.glide = None;
    seg.word_end = None;

    // A STOP IS NOT LOOPED: it is a closure and a release, and a closure is silence — a stop held
    // open is its closure, which is the quietest sound there is. So a stop's release is played
    // once, from the moment the hand arrives, and then the hold goes quiet rather than repeating
    // the click.
    //
    // A VOICELESS STOP IS ALSO HELD ASPIRATED: the engine aspirates a voiceless stop before a
    // vowel — a phone planned on its own has no vowel after it, so the default would leave the
    // stop's release a plain click. English aspirates these stops before a vowel anyway, so the
    // aspiration is asked for rather than left to a context that is not there.
    let def = inventory::phoneme(&phone.ipa, mix);
    let stop = def.is_some_and(|d| d.manner == inventory::Manner::Stop);
    if stop && def.is_some_and(|d| d.voicing == inventory::Voicing::Voiceless) {
        seg.aspirated = Some(true);
        seg.vot = None;
    }

    // THE HOLD IS PLANNED WITH THE PHONE BEFORE IT: a phone is reached from the sound before it,
    // so the transition into it is the real one — the articulator carries the previous phone's
    // posture into this one, the way it does in the word.
    //
    // THE NEIGHBOUR IS THE WORD'S OWN PLANNED PHONE, not the front end's segment: the plan's
    // phones are what the learner hears, and the phone before a diphthong's second half is that
    // diphthong's first half — the sound the ear is actually coming from.
    let mut segments: Vec<Segment> = Vec::with_capacity(2);
    if phone_index > 0 {
        if let Some(before) = plan.segments.get(phone_index - 1) {
            segments.push(Segment {
                ipa: before.ipa.clone(),
                dur: Some(before.t1 - before.t0),
                stress: before.stress,
                ..Default::default()
            });
        }
    }
    segments.push(seg);

    let held = plan_utterance(
        &segments,
        &PlanOptions {
            body: body_name.into(),
            t0: 0.05,
            f0: Some(f0),
            intonation: Some(Intonation::Flat),
            open_end: Some(true),
            ..Default::default()
        },
    );

    let mut voice = HumanVoice::new(FS, b, 2);
    voice.set_source(&SourcePatch::f0(f0));
    voice.schedule(&held.gestures);
    let total = (FS * (held.end + 0.3)).round() as usize;
    let mut samples = vec![0f32; total];
    for block in samples.chunks_mut(128) {
        voice.render(block);
    }

    // THE STEADY PART: the hold's span, less the transition into the phone and less the release
    // at its end. This is the part that goes on sounding, and it is what the client blends.
    //
    // A STOP'S STEADY PART IS ITS CLOSURE: a closure is silence, so a stop contributes quiet to
    // the blend and the release is played once, where the hand arrives, rather than looped.
    let span = held
        .segments
        .last()
        .map(|s| (s.t0, s.t1))
        .unwrap_or((0.05, 0.05 + seconds));
    let length = span.1 - span.0;
    let release_at = span.1 - RELEASE * length;
    let entry_s = if stop { release_at } else { 0.0 };
    let loop_start_s = span.0 + ONSET * length;
    let loop_end_s = release_at;

    Ok(SustainedPhone {
        ipa: phone.ipa.clone(),
        kind: phone.kind.clone(),
        f0,
        duration_s: held.end,
        entry_s,
        loop_start_s,
        loop_end_s,
        samples,
        sample_rate: FS as u32,
    })
}

/// The front end's own segment for the phone at `phone_index`.
///
/// ITS MARKS ARE THE PHONE'S MARKS: aspiration, breathiness and nasality are what the front end
/// decided, and they are what makes this phone this phone. The plan's phones are the front end's
/// segments expanded — a diphthong is planned as two phones — so the segment is found by
/// expanding each in turn and counting the phones they make.
fn source_segment(word: &str, phone_index: usize) -> Result<Segment, String> {
    let g = g2p()?;
    let mut seen = 0usize;
    for phrase in g.to_phrases(word) {
        for seg in &phrase.segments {
            let count = match expand(&seg.ipa) {
                Some(parts) => parts.len(),
                None => 1,
            };
            if phone_index < seen + count {
                return Ok(seg.clone());
            }
            seen += count;
        }
    }
    Err(format!("{word:?} has no phone {phone_index}"))
}

/// The pitch the word gives a phone: the F0 gesture sounding at the phone's middle.
///
/// A HELD PHONE IS A STEADY TONE, SO IT IS HELD AT ONE PITCH — the one the word gives that
/// position, so the held sound and the word agree on how high the voice is.
fn pitch_at(plan: &Plan, phone: &PlannedSegment, base_f0: f64) -> f64 {
    let mid = (phone.t0 + phone.t1) / 2.0;
    for g in &plan.gestures {
        if g.t0 <= mid && mid <= g.t1 {
            if let Some(f0) = g.targets.get(ControlKey::F0) {
                if f0.is_finite() && f0 > 0.0 {
                    return f0;
                }
            }
        }
    }
    base_f0
}

/// Plan a word: the phoneme timeline and the parameters for each phoneme, without audio.
pub fn plan(word: &str, body_name: &str) -> Result<TargetSpec, String> {
    let plan = plan_word(word, body_name, 1.0)?;
    spec_from_plan(word, body_name, &plan)
}

/// Plan a word and render it.
pub fn render(word: &str, body_name: &str) -> Result<RenderedTarget, String> {
    let b = body(body_name)?;
    let f0 = text_f0(body_name);
    let plan = plan_word(word, body_name, 1.0)?;

    let mut voice = HumanVoice::new(FS, b, 2);
    voice.set_source(&SourcePatch::f0(f0));
    voice.schedule(&plan.gestures);
    let total = (FS * (plan.end + 0.3)).round() as usize;
    let mut samples = vec![0f32; total];
    for block in samples.chunks_mut(128) {
        voice.render(block);
    }

    Ok(RenderedTarget {
        spec: spec_from_plan(word, body_name, &plan)?,
        samples,
        sample_rate: FS as u32,
    })
}

/// The plan for a word: CMUdict G2P, the phrase planner, English speech timing.
///
/// THE RATE IS A TIME SCALE, NOT A PITCH SHIFT: the planner divides every segment's duration by
/// the rate and leaves the pitch gestures alone (`crates/chimera/src/phonetics/planner.rs`,
/// `plan_timed`), so a plan made at half speed is the same voice at the same pitch, held longer.
pub(crate) fn plan_word(word: &str, body_name: &str, rate: f64) -> Result<Plan, String> {
    if !rate.is_finite() || rate <= 0.0 {
        return Err(format!("the speaking rate must be a positive number, got {rate:?}"));
    }
    let g = g2p()?;
    inventory::init();

    let phrases = g.to_phrases(word);
    if phrases.is_empty() {
        return Err(format!("no pronunciation found for {word:?}"));
    }
    let inputs: Vec<PhraseInput> = phrases
        .iter()
        .map(|p| PhraseInput {
            segments: p.segments.clone(),
            intonation: Some(p.intonation),
            pause: Some(p.pause),
        })
        .collect();
    Ok(plan_phrases(
        &inputs,
        &PlanOptions {
            body: body_name.into(),
            t0: 0.05,
            rate: Some(rate),
            f0: Some(text_f0(body_name)),
            english_speech: true,
            ..Default::default()
        },
    ))
}

/// The spec for a plan that already exists.
pub(crate) fn spec_from_plan(word: &str, body_name: &str, plan: &Plan) -> Result<TargetSpec, String> {
    let mix = body_mix(body_name)?;
    let table = chimera::phonetics::planner::vowel_table();
    let vowels = table.get(body_name);

    let phonemes = plan
        .segments
        .iter()
        .map(|s| {
            // A vowel's parameters live in the vowel table; a consonant's in the inventory.
            let vowel = vowels.and_then(|m| m.get(&s.ipa));
            let def = inventory::phoneme(&s.ipa, mix);

            let mut targets = PhonemeTargets::default();
            match vowel {
                Some(v) => {
                    for (k, x) in v.artic.iter() {
                        targets.artic.insert(k.name().to_string(), x);
                    }
                    targets.formants_hz = v.formants.iter().copied().take(3).collect();
                }
                None => {
                    if let Some(d) = &def {
                        targets.dominant = d.dominant.iter().map(|k| k.name().to_string()).collect();
                        targets.area_cm2 = d.area;
                        for (k, x) in d.targets.iter() {
                            targets.artic.insert(k.name().to_string(), x);
                        }
                    }
                }
            }

            PhonemeTarget {
                ipa: s.ipa.clone(),
                t0: s.t0,
                t1: s.t1,
                stress: s.stress,
                kind: s.kind.clone(),
                targets,
                duration_target_s: def.as_ref().map(|d| d.dur),
            }
        })
        .collect();

    Ok(TargetSpec {
        version: SPEC_VERSION,
        word: word.to_string(),
        body: body_name.to_string(),
        focus: None,
        sample_rate: FS as u32,
        total_duration_s: plan.end + 0.3,
        phonemes,
    })
}

/// The body's preset.
pub(crate) fn body(name: &str) -> Result<HumanBody, String> {
    match name {
        "male" => Ok(BODY_MALE),
        "female" => Ok(BODY_FEMALE),
        "child" => Ok(BODY_CHILD),
        _ => Err(format!("unknown body {name:?}; have male, female, child")),
    }
}

/// The body's mix for a preset (female 0..1, child 0..1).
fn body_mix(name: &str) -> Result<BodyMix, String> {
    match name {
        "male" => Ok(BodyMix::new(0.0, 0.0)),
        "female" => Ok(BodyMix::new(1.0, 0.0)),
        "child" => Ok(BodyMix::new(0.0, 1.0)),
        _ => Err(format!("unknown body {name:?}; have male, female, child")),
    }
}

/// The body's speaking pitch for speech.
pub(crate) fn text_f0(name: &str) -> f64 {
    match name {
        "female" => 205.0,
        "child" => 250.0,
        _ => 112.0,
    }
}

/// The CMU dictionary loaded into a G2P, once per process.
fn g2p() -> Result<&'static EnglishG2P, String> {
    static G: OnceLock<Result<EnglishG2P, String>> = OnceLock::new();
    match G.get_or_init(|| {
        let path = cmudict_path()?;
        let shown = path.display().to_string();
        let gz = std::fs::read(&path).map_err(|e| format!("{shown}: {e}"))?;
        let mut text = String::new();
        flate2::read::GzDecoder::new(&gz[..])
            .read_to_string(&mut text)
            .map_err(|e| format!("{shown}: {e}"))?;
        let mut g = EnglishG2P::new();
        g.load_dict(&text);
        Ok(g)
    }) {
        Ok(g) => Ok(g),
        Err(e) => Err(e.clone()),
    }
}

/// Where the CMU dictionary lives: an override, then the vendored copy.
fn cmudict_path() -> Result<PathBuf, String> {
    if let Ok(p) = std::env::var("PHONEME_COACH_CMUDICT") {
        return Ok(PathBuf::from(p));
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../vendor/chimera-vocal-synth/public/data/cmudict.txt.gz");
    if dev.exists() {
        return Ok(dev);
    }
    Err("CMUdict not found: set PHONEME_COACH_CMUDICT to cmudict.txt.gz".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The IPA of a plan, with primary stress marked — the form the CLI prints.
    fn stress_marked_ipa(spec: &TargetSpec) -> String {
        spec.phonemes
            .iter()
            .map(|p| {
                format!(
                    "{}{}",
                    if p.stress == Some(1) { "ˈ" } else { "" },
                    p.ipa
                )
            })
            .collect()
    }

    /// The expected IPA is the planner's, not the G2P's: the planner expands `ɚ` to `ɝ`
    /// (`crates/chimera/src/phonetics/planner.rs`, `expand`), which is the vowel the model
    /// renders. The CLI's printed IPA is the pre-expansion G2P string.
    #[test]
    fn plan_expands_the_r_coloured_vowel_the_way_the_model_renders_it() {
        let spec = plan("buttercup", "female").expect("a plan");
        assert_eq!(stress_marked_ipa(&spec), "bˈʌɾɝkʌp");
    }

    #[test]
    fn timings_are_monotonic_and_inside_the_utterance() {
        let spec = plan("buttercup", "female").expect("a plan");
        assert!(spec.phonemes.len() > 1);
        for pair in spec.phonemes.windows(2) {
            assert!(
                pair[0].t0 <= pair[1].t0,
                "onsets must not go backwards: {} then {}",
                pair[0].ipa,
                pair[1].ipa
            );
        }
        let last = spec.phonemes.last().expect("a last phoneme");
        assert!(last.t1 <= spec.total_duration_s + 0.001);
    }

    #[test]
    fn vowels_carry_three_formants_and_consonants_carry_targets() {
        let spec = plan("buttercup", "female").expect("a plan");

        let vowel = spec
            .phonemes
            .iter()
            .find(|p| p.ipa == "ʌ")
            .expect("the ʌ of buttercup");
        assert_eq!(vowel.targets.formants_hz.len(), 3, "F1, F2, F3");
        assert!(
            vowel.targets.formants_hz[0] > 400.0 && vowel.targets.formants_hz[0] < 900.0,
            "F1 of ʌ should be around 600-700 Hz, got {:?}",
            vowel.targets.formants_hz
        );
        assert!(
            !vowel.targets.artic.is_empty(),
            "a vowel must carry articulator coordinates"
        );

        let stop = spec
            .phonemes
            .iter()
            .find(|p| p.ipa == "k")
            .expect("the k of buttercup");
        assert!(
            !stop.targets.dominant.is_empty(),
            "a consonant must name the articulators to move"
        );
        assert!(
            stop.duration_target_s.is_some(),
            "a consonant must carry a target duration"
        );
    }

    /// Only the fricatives are calibrated to a constriction area, so only they carry one.
    #[test]
    fn constriction_areas_exist_for_fricatives_only() {
        let fricative_plan = plan("sash", "female").expect("a plan");
        let fricative = fricative_plan
            .phonemes
            .iter()
            .find(|p| p.ipa == "s")
            .expect("the s of sash");
        let area = fricative
            .targets
            .area_cm2
            .expect("a fricative carries a constriction area");
        assert!(
            area > 0.0 && area < 1.0,
            "the constriction area of /s/ should be a fraction of a cm², got {area}"
        );

        let stop_plan = plan("bake", "female").expect("a plan");
        let stop = stop_plan
            .phonemes
            .iter()
            .find(|p| p.ipa == "k")
            .expect("the k of bake");
        assert!(stop.targets.area_cm2.is_none());
        assert!(!stop.targets.dominant.is_empty());
    }

    #[test]
    fn articulator_coordinates_are_centimetres() {
        let spec = plan("buttercup", "female").expect("a plan");
        for p in &spec.phonemes {
            for (k, v) in &p.targets.artic {
                assert!(
                    v.is_finite() && v.abs() < 20.0,
                    "{k} = {v} is not a plausible coordinate in cm"
                );
            }
        }
    }

    #[test]
    fn render_produces_audio_at_the_engine_rate() {
        let r = render("buttercup", "female").expect("a render");
        assert_eq!(r.sample_rate, 48_000);
        let expected = (FS * r.spec.total_duration_s).round() as usize;
        assert!(
            r.samples.len().abs_diff(expected) <= 2,
            "sample count {} does not match the planned duration {}",
            r.samples.len(),
            expected
        );
        assert!(
            r.samples.iter().any(|s| s.abs() > 0.01),
            "the render must not be silence"
        );
    }

    #[test]
    fn an_unknown_body_is_an_error_not_a_panic() {
        let err = plan("buttercup", "giant").expect_err("an unknown body must fail");
        assert!(err.contains("unknown body"), "unhelpful error: {err}");
    }

    /// A held phone is a constant sound: it outlasts the phone it comes from, it is not
    /// silence, and it is held at the voice's own pitch.
    #[test]
    fn a_held_phone_outlasts_the_word_and_holds_the_voice_pitch() {
        let spec = plan("about", "female").expect("a plan");
        let index = spec
            .phonemes
            .iter()
            .position(|p| p.kind == "vowel")
            .expect("a vowel in about");
        let in_the_word = spec.phonemes[index].t1 - spec.phonemes[index].t0;

        let held = sustain_phone("about", "female", index, 1.5).expect("a held phone");

        assert_eq!(held.ipa, spec.phonemes[index].ipa, "the held phone is that phone");
        assert!(
            held.duration_s > in_the_word * 5.0,
            "the held phone ({} s) should outlast the phone in the word ({in_the_word} s)",
            held.duration_s
        );
        assert!(
            held.samples.iter().any(|s| s.abs() > 0.01),
            "the held phone must not be silence"
        );
        assert!(
            (held.f0 - 205.0).abs() < 205.0 * 0.35,
            "the held pitch ({} Hz) should be the voice's own, not another one's",
            held.f0
        );
    }

    /// A phone that is not there is an error, not a panic and not a silent answer.
    #[test]
    fn holding_a_phone_that_is_not_there_is_an_error() {
        let err = sustain_phone("about", "female", 99, 1.0).expect_err("no such phone");
        assert!(err.contains("no phone"), "unhelpful error: {err}");
        let err = sustain_phone("about", "female", 0, 0.0).expect_err("no time to hold");
        assert!(err.contains("positive"), "unhelpful error: {err}");
    }

    /// A held phone that has a steady sound holds it: the vowel of a word goes on sounding.
    #[test]
    fn a_held_vowel_holds_a_steady_sound() {
        let spec = plan("about", "female").expect("a plan");
        let index = spec
            .phonemes
            .iter()
            .position(|p| p.kind == "vowel")
            .expect("a vowel in about");
        let held = sustain_phone("about", "female", index, 1.2).expect("a held phone");

        let start = (held.loop_start_s * held.sample_rate as f64) as usize;
        let end = (held.loop_end_s * held.sample_rate as f64) as usize;
        let steady = &held.samples[start..end];
        assert!(!steady.is_empty(), "the hold must have a steady part");
        let rms = (steady.iter().map(|s| s * s).sum::<f32>() / steady.len() as f32).sqrt();
        assert!(
            rms > 0.02,
            "the held vowel must go on sounding, not stop (rms {rms})"
        );
    }

    /// A stop contributes its closure to the blend — a closure is silence — and its release is
    /// played once, where the hand arrives.
    #[test]
    fn a_held_stop_holds_its_closure_and_plays_its_release_once() {
        let spec = plan("about", "female").expect("a plan");
        let index = spec
            .phonemes
            .iter()
            .position(|p| p.ipa == "t")
            .expect("the t of about");
        let held = sustain_phone("about", "female", index, 1.2).expect("a held phone");

        assert!(
            held.loop_end_s > held.loop_start_s,
            "a stop's steady part is its closure, so there is something to blend"
        );
        let start = (held.entry_s * held.sample_rate as f64) as usize;
        let release = &held.samples[start..];
        let peak = release.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!(
            peak > 0.01,
            "the held stop's release must be audible where the hand arrives (peak {peak})"
        );
    }

    /// THE PLAN'S KIND AND THE RENDERED SOUND MUST AGREE: a phone the planner calls a stop is a
    /// closure, so its steady part is silence, and every other phone goes on sounding, so its
    /// steady part is audible.
    ///
    /// WHY THIS IS LOCKED: the drill classifies a phone as a carrier by the MEASURED RMS of the
    /// steady part, not by the plan's kind, so that the voice can never die in the scrubber even if
    /// the engine ever renders a vowel as a closure. That fallback is only safe while the two
    /// agree — if an engine update ever gave a stop an audible steady part, or silenced a vowel,
    /// the plan's kind would stop predicting what the drill does with it, and the guard would have
    /// to be rewritten by hand. This test is the thing that fails first, loudly, instead.
    ///
    /// THE ENTRY POINT IS NOT PART OF THIS: a stop's entry is its release and a carrier's entry is
    /// its onset, so the entry says where the hand arrives and says nothing about whether the hold
    /// sounds. Only the steady part does.
    #[test]
    fn a_stop_holds_silence_and_every_other_phone_holds_a_sound() {
        for word in ["about", "bad", "then", "think"] {
            let spec = plan(word, "female").expect("a plan");
            let mut checked = 0usize;

            for (index, phone) in spec.phonemes.iter().enumerate() {
                let Ok(held) = sustain_phone(word, "female", index, 1.2) else {
                    continue;
                };

                let start = (held.loop_start_s * held.sample_rate as f64) as usize;
                let end = (held.loop_end_s * held.sample_rate as f64) as usize;
                let steady = &held.samples[start..end];
                assert!(
                    !steady.is_empty(),
                    "{word} /{}/ must have a steady part to measure",
                    phone.ipa
                );
                let rms = (steady.iter().map(|s| s * s).sum::<f32>() / steady.len() as f32).sqrt();

                if phone.kind == "stop" {
                    assert!(
                        rms < 1e-3,
                        "{word} /{}/ is a stop, so its steady part is its closure and must be \
                         silent (rms {rms})",
                        phone.ipa
                    );
                } else {
                    assert!(
                        rms > 2e-3,
                        "{word} /{}/ is not a stop, so it must go on sounding (rms {rms})",
                        phone.ipa
                    );
                }
                checked += 1;
            }

            assert!(checked > 0, "{word} has no phone that could be held");
        }
    }
}

