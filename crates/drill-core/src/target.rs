//! The target contract: the audio, the exact phoneme timings, and the model's own parameters
//! for those phonemes.
//!
//! Every field comes from one upstream source, so the audio, the timeline and the targets
//! cannot disagree. See `lat.md/specs/target-spec.md`.
//!
//! THE DICTIONARY IS THE HOST'S: a word is planned through the CMU dictionary, and the core has
//! no filesystem, so the dictionary is handed in — as an argument by the functions that take one,
//! and as the installed one by the held phone.

use std::collections::BTreeMap;

use chimera::anatomy::human::{ArticKey, BodyName};
use chimera::control::score::ControlKey;
use chimera::phonetics::inventory;
use chimera::phonetics::ipa::{skipped_ipa, tokenize_ipa};
use chimera::phonetics::planner::{
    expand, plan_utterance, plan_phrases, vowel_artic, vowel_table, PhraseInput, PlanOptions,
    VowelTable,
};
use chimera::phonetics::{Intonation, Plan, PlannedSegment, Segment};
use chimera::voice::human_voice::{HumanVoice, SourcePatch};
use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::dictionary::{Dictionary, installed as installed_dictionary};

/// The body's continuous mix: the two weights that place a body between the three calibrated
/// bodies.
///
/// IT IS RE-EXPORTED HERE BECAUSE THE PLAN IS THE THING THAT CARRIES IT: a caller that plans a
/// word needs the body to plan it for, and the measurement is planned against the same body.
pub use chimera::anatomy::human::BodyMix;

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
    /// the body the target was planned for, as the two weights that place it between the three
    /// calibrated bodies — not a preset name, because the body is not a preset any more
    pub body: BodyMix,
    pub focus: Option<String>,
    pub sample_rate: u32,
    pub total_duration_s: f64,
    pub phonemes: Vec<PhonemeTarget>,
}

/// A body the client named or mixed, checked on the way in.
///
/// THE CLIENT SENDS EITHER A PRESET NAME OR A MIX: the three preset names (`"male"`,
/// `"female"`, `"child"`) still work, and a body anywhere between them is sent as the two
/// weights `{"female": f, "child": c}`.
///
/// AN UNKNOWN NAME IS AN ERROR: the engine's own deserializer falls back to the male body for
/// anything it does not know, and a learner who asked for a voice that does not exist would hear
/// the wrong one without being told. So the name is checked here, before it becomes a mix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyArg {
    mix: BodyMix,
}

impl BodyArg {
    /// The body's mix.
    pub fn mix(self) -> BodyMix {
        self.mix
    }

    /// The body a preset name stands for.
    pub fn from_name(name: &str) -> Result<Self, String> {
        Ok(BodyArg {
            mix: body_from_name(name)?,
        })
    }

    /// The body a pair of weights stands for.
    pub fn from_mix(female: f64, child: f64) -> Result<Self, String> {
        Ok(BodyArg {
            mix: mix_of(female, child)?,
        })
    }
}

impl<'de> Deserialize<'de> for BodyArg {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // the body as it comes over the wire: a preset name, or the two weights
        struct BodyVisitor;

        impl<'de> Visitor<'de> for BodyVisitor {
            type Value = BodyArg;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(
                    "a body name (\"male\", \"female\", \"child\") or a body mix {female, child}",
                )
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<BodyArg, E> {
                BodyArg::from_name(v).map_err(E::custom)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<BodyArg, A::Error> {
                let mut female: Option<f64> = None;
                let mut child: Option<f64> = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "female" => female = Some(map.next_value()?),
                        "child" => child = Some(map.next_value()?),
                        other => {
                            let _: serde::de::IgnoredAny = map.next_value()?;
                            return Err(A::Error::custom(format!(
                                "unknown body field {other:?}; have female, child"
                            )));
                        }
                    }
                }
                let female = female
                    .ok_or_else(|| A::Error::custom("the body's mix must name female and child"))?;
                let child = child
                    .ok_or_else(|| A::Error::custom("the body's mix must name female and child"))?;
                BodyArg::from_mix(female, child).map_err(A::Error::custom)
            }
        }

        d.deserialize_any(BodyVisitor)
    }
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
    mix: BodyMix,
    phone_index: usize,
    seconds: f64,
) -> Result<SustainedPhone, String> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err(format!(
            "the hold must be a positive number of seconds, got {seconds:?}"
        ));
    }
    let mix = check_mix(mix)?;
    let base_f0 = text_f0(mix);
    let dictionary = installed_dictionary()?;

    let plan = plan_word(word, mix, 1.0, dictionary)?;
    let phone = plan.segments.get(phone_index).ok_or_else(|| {
        format!(
            "{word:?} is planned as {} phones, so there is no phone {phone_index}",
            plan.segments.len()
        )
    })?;
    let f0 = pitch_at(&plan, phone, base_f0);

    let mut seg = source_segment(word, phone_index, dictionary)?;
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
            body: mix,
            t0: 0.05,
            f0: Some(f0),
            intonation: Some(Intonation::Flat),
            open_end: Some(true),
            ..Default::default()
        },
    );

    let mut voice = HumanVoice::new(FS, mix.body(), 2);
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
fn source_segment(word: &str, phone_index: usize, dictionary: &Dictionary) -> Result<Segment, String> {
    let g = dictionary.g2p();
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
pub fn plan(word: &str, mix: BodyMix, dictionary: &Dictionary) -> Result<TargetSpec, String> {
    let mix = check_mix(mix)?;
    let plan = plan_word(word, mix, 1.0, dictionary)?;
    spec_from_plan(word, mix, &plan)
}

/// Plan a word and render it.
pub fn render(word: &str, mix: BodyMix, dictionary: &Dictionary) -> Result<RenderedTarget, String> {
    let mix = check_mix(mix)?;
    let f0 = text_f0(mix);
    let plan = plan_word(word, mix, 1.0, dictionary)?;

    let mut voice = HumanVoice::new(FS, mix.body(), 2);
    voice.set_source(&SourcePatch::f0(f0));
    voice.schedule(&plan.gestures);
    let total = (FS * (plan.end + 0.3)).round() as usize;
    let mut samples = vec![0f32; total];
    for block in samples.chunks_mut(128) {
        voice.render(block);
    }

    Ok(RenderedTarget {
        spec: spec_from_plan(word, mix, &plan)?,
        samples,
        sample_rate: FS as u32,
    })
}

/// Plan an explicit-IPA target: the phoneme timeline and the parameters for each phoneme.
///
/// WHY THE IPA PATH EXISTS: the text path goes through CMUdict's G2P, and the G2P cannot say
/// everything a lesson needs said. The engine reduces an unstressed vowel and the lexicon marks
/// no length, so a contrast carried by vowel length — `ship` against `sheep` — has to be written
/// as IPA by hand. See [[lat.md/specs/lesson-package]] §3 R-4.
///
/// THE SPEC'S `word` HOLDS THE IPA: an IPA target has no word behind it, and the spec is the
/// contract the client reads, so it carries the IPA that was spoken.
pub fn plan_ipa(ipa: &str, mix: BodyMix) -> Result<TargetSpec, String> {
    let mix = check_mix(mix)?;
    let plan = plan_ipa_utterance(ipa, mix, 1.0)?;
    spec_from_plan(ipa, mix, &plan)
}

/// Plan an explicit-IPA target and render it.
///
/// THE PUBLIC COUNTERPART OF `render`: the IPA path needs one, so a lesson that renders an IPA
/// target outside the exercise runtime can ask for it. The exercise runtime itself plays its
/// stimuli through `stimulus_trajectory`, which renders the audio and the mouth's frames in one
/// pass, so this has no command of its own.
#[allow(dead_code)]
pub fn render_ipa(ipa: &str, mix: BodyMix) -> Result<RenderedTarget, String> {
    let mix = check_mix(mix)?;
    let f0 = text_f0(mix);
    let plan = plan_ipa_utterance(ipa, mix, 1.0)?;

    let mut voice = HumanVoice::new(FS, mix.body(), 2);
    voice.set_source(&SourcePatch::f0(f0));
    voice.schedule(&plan.gestures);
    let total = (FS * (plan.end + 0.3)).round() as usize;
    let mut samples = vec![0f32; total];
    for block in samples.chunks_mut(128) {
        voice.render(block);
    }

    Ok(RenderedTarget {
        spec: spec_from_plan(ipa, mix, &plan)?,
        samples,
        sample_rate: FS as u32,
    })
}

/// The IPA of a plan, with the primary stress marked — the form the learner is shown.
///
/// THE STRESS MARK GOES ON THE SYLLABLE, NOT ON EVERY HALF OF IT: the planner expands a
/// diphthong into its two halves and gives both of them the syllable's stress
/// (`crates/chimera/src/phonetics/planner.rs`, `plan_timed`), so the plan of `aɪ` carries two
/// stressed vowels. Marking both would print `ˈaˈɪ` for a word every learner reads as `ˈaɪ`, so
/// the mark goes on the nucleus — the first half — and the offglide follows it unmarked.
///
/// THE PLAN IS THE SOURCE: the IPA shown to the learner is the one the engine rendered, never
/// the one the dictionary wrote, because the planner rewrites some symbols before it speaks them
/// (`ɚ` becomes `ɝ`). See [[lat.md/specs/lesson-package]] §3 R-5.
pub fn stress_marked_ipa(spec: &TargetSpec) -> String {
    let mut out = String::new();
    let mut after_stressed_vowel = false;
    for phone in &spec.phonemes {
        let stressed = phone.stress == Some(1);
        if stressed && !after_stressed_vowel {
            out.push('ˈ');
        }
        out.push_str(&phone.ipa);
        after_stressed_vowel = stressed && phone.kind == "vowel";
    }
    out
}

/// The plan for an explicit-IPA utterance, the way the engine's own CLI plans one.
///
/// THE PLAN OPTIONS ARE THE CLI'S: the body, the voice-clock start, the speaking rate, the
/// body's pitch and English speech timing — contextual aspiration and weak-vowel timing. The IPA
/// goes through the engine's own IPA front end (`tokenize_ipa`), so the stress marks, the length
/// marks and the tie bars are read the way the engine reads them. The CLI does it in
/// `vendor/chimera-vocal-synth/crates/chimera-cli/src/render.rs`, function `speech`.
//
// @lat: [[lat.md/specs/lesson-package]]
///
/// WHAT THE ENGINE WILL NOT SAY IS REFUSED, NOT DROPPED: the tokenizer drops a symbol it does not
/// know, and a lesson whose stimulus silently lost a phone would teach the wrong thing, so the
/// gaps are reported before the plan is made.
pub(crate) fn plan_ipa_utterance(ipa: &str, mix: BodyMix, rate: f64) -> Result<Plan, String> {
    if !rate.is_finite() || rate <= 0.0 {
        return Err(format!("the speaking rate must be a positive number, got {rate:?}"));
    }
    // the body is checked first, so a body that cannot be used is a plain error
    let mix = check_mix(mix)?;

    let gaps = skipped_ipa(ipa);
    if !gaps.unknown.is_empty() {
        return Err(format!(
            "the IPA {ipa:?} holds symbols the engine does not know: {}",
            gaps.unknown.join(", ")
        ));
    }
    if !gaps.no_sound.is_empty() {
        return Err(format!(
            "the IPA {ipa:?} holds symbols the engine has no sound for: {}",
            gaps.no_sound.join(", ")
        ));
    }

    inventory::init();
    chimera::phonetics::ipa::init();
    let segments = tokenize_ipa(ipa);
    if segments.is_empty() {
        return Err(format!("the IPA {ipa:?} has no sounds in it"));
    }

    Ok(plan_utterance(
        &segments,
        &PlanOptions {
            body: mix,
            t0: 0.05,
            rate: Some(rate),
            f0: Some(text_f0(mix)),
            english_speech: true,
            ..Default::default()
        },
    ))
}

/// The plan for a word: CMUdict G2P, the phrase planner, English speech timing.
///
/// THE RATE IS A TIME SCALE, NOT A PITCH SHIFT: the planner divides every segment's duration by
/// the rate and leaves the pitch gestures alone (`crates/chimera/src/phonetics/planner.rs`,
/// `plan_timed`), so a plan made at half speed is the same voice at the same pitch, held longer.
pub(crate) fn plan_word(
    word: &str,
    mix: BodyMix,
    rate: f64,
    dictionary: &Dictionary,
) -> Result<Plan, String> {
    if !rate.is_finite() || rate <= 0.0 {
        return Err(format!("the speaking rate must be a positive number, got {rate:?}"));
    }
    let mix = check_mix(mix)?;
    let g = dictionary.g2p();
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
            body: mix,
            t0: 0.05,
            rate: Some(rate),
            f0: Some(text_f0(mix)),
            english_speech: true,
            ..Default::default()
        },
    ))
}

/// The spec for a plan that already exists.
pub(crate) fn spec_from_plan(word: &str, mix: BodyMix, plan: &Plan) -> Result<TargetSpec, String> {
    let mix = check_mix(mix)?;
    let table = vowel_table();

    let phonemes = plan
        .segments
        .iter()
        .map(|s| {
            // A vowel's parameters live in the vowel table; a consonant's in the inventory.
            let vowel = vowel_targets(&s.ipa, mix, table);
            let def = inventory::phoneme(&s.ipa, mix);

            let mut targets = PhonemeTargets::default();
            match vowel {
                Some(v) => {
                    targets.artic = v.artic;
                    targets.formants_hz = v.formants;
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
        body: mix,
        focus: None,
        sample_rate: FS as u32,
        total_duration_s: plan.end + 0.3,
        phonemes,
    })
}

/// A vowel's calibrated parameters for a body: the blended articulation and the blended formants.
struct VowelTargets {
    /// the articulators the vowel moves, in centimetres
    artic: BTreeMap<String, f64>,
    /// F1, F2, F3 in Hz
    formants: Vec<f64>,
}

/// The calibrated parameters of a vowel for a body, or None when the body does not know the vowel.
///
/// THE ARTICULATION IS THE ENGINE'S OWN: `vowel_artic` blends the presets' calibrated vowel
/// articulations by the body's weights, so a mixed body moves its articulators between the
/// presets' rather than snapping to one of them.
///
/// THE FORMANTS BLEND LINEARLY: they are the frequencies the presets' calibrations give, and the
/// body's weights average them. A preset whose table does not hold the vowel is left out of the
/// average.
///
/// THE TONGUE TIP IS THE PRESETS' OWN TOO: the engine's vowel patch leaves the tip out unless the
/// vowel is a rhotic, so the tip's coordinates are taken from the tables the same way the
/// articulation is — which keeps a preset's own numbers exactly what they were.
fn vowel_targets(ipa: &str, mix: BodyMix, table: &VowelTable) -> Option<VowelTargets> {
    let entries: Vec<(f64, &chimera::phonetics::planner::VowelTarget)> = mix
        .weights()
        .iter()
        .filter_map(|(b, w)| {
            if *w <= 0.0 {
                return None;
            }
            table
                .get(b.as_str())
                .and_then(|m| m.get(ipa))
                .map(|v| (*w, v))
        })
        .collect();
    if entries.is_empty() {
        return None;
    }

    let mut artic: BTreeMap<String, f64> = BTreeMap::new();
    if let Some(patch) = vowel_artic(ipa, mix) {
        for (k, x) in patch.iter() {
            artic.insert(k.name().to_string(), x);
        }
    }

    let mut names: Vec<&str> = Vec::new();
    for (_, v) in entries.iter() {
        for (k, _) in v.artic.iter() {
            if !names.contains(&k.name()) {
                names.push(k.name());
            }
        }
    }
    for name in names {
        if artic.contains_key(name) {
            continue;
        }
        let Some(key) = ArticKey::from_name(name) else {
            continue;
        };
        let mut sum = 0.0;
        let mut wsum = 0.0;
        for (w, v) in entries.iter() {
            if let Some(x) = v.artic.get(key) {
                sum += w * x;
                wsum += w;
            }
        }
        if wsum > 0.0 {
            artic.insert(name.to_string(), sum / wsum);
        }
    }

    let count = entries
        .iter()
        .map(|(_, v)| v.formants.len())
        .min()
        .unwrap_or(0)
        .min(3);
    let mut formants = Vec::with_capacity(count);
    for i in 0..count {
        let mut sum = 0.0;
        let mut wsum = 0.0;
        for (w, v) in entries.iter() {
            if let Some(x) = v.formants.get(i) {
                sum += w * x;
                wsum += w;
            }
        }
        formants.push(sum / wsum);
    }

    Some(VowelTargets { artic, formants })
}

/// The mix a preset name stands for.
pub fn body_from_name(name: &str) -> Result<BodyMix, String> {
    match name {
        "male" => Ok(BodyMix::MALE),
        "female" => Ok(BodyMix::FEMALE),
        "child" => Ok(BodyMix::CHILD),
        other => Err(format!("unknown body {other:?}; have male, female, child")),
    }
}

/// The mix a pair of weights stands for, checked.
fn mix_of(female: f64, child: f64) -> Result<BodyMix, String> {
    if !female.is_finite() || !child.is_finite() {
        return Err("the body's mix must be finite".to_string());
    }
    if !(0.0..=1.0).contains(&female) || !(0.0..=1.0).contains(&child) {
        return Err("the body's mix must be between 0 and 1".to_string());
    }
    Ok(BodyMix::new(female, child))
}

/// The mix a body may be used with, checked.
pub(crate) fn check_mix(mix: BodyMix) -> Result<BodyMix, String> {
    mix_of(mix.female, mix.child)
}

/// The speaking pitch of the adult male (Hz).
const F0_MALE: f64 = 112.0;

/// The speaking pitch of the adult female (Hz).
const F0_FEMALE: f64 = 205.0;

/// The speaking pitch of the child (Hz).
const F0_CHILD: f64 = 250.0;

/// The body's speaking pitch for speech (Hz).
///
/// A PITCH BLENDS GEOMETRICALLY, NOT LINEARLY: a pitch is a frequency, and a frequency is a
/// ratio, so the mix's pitch is the weighted mean of the presets' pitches in the log domain — the
/// geometric mean of the presets' pitches by the body's weights. At a preset it is exactly that
/// preset's pitch.
pub(crate) fn text_f0(mix: BodyMix) -> f64 {
    let log_f0: f64 = mix
        .weights()
        .iter()
        .map(|(b, w)| w * preset_f0(*b).ln())
        .sum();
    log_f0.exp()
}

/// The speaking pitch of one preset (Hz).
fn preset_f0(body: BodyName) -> f64 {
    match body {
        BodyName::Male => F0_MALE,
        BodyName::Female => F0_FEMALE,
        BodyName::Child => F0_CHILD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dictionary::testing::dictionary;

    /// The expected IPA is the planner's, not the G2P's: the planner expands `ɚ` to `ɝ`
    /// (`crates/chimera/src/phonetics/planner.rs`, `expand`), which is the vowel the model
    /// renders. The CLI's printed IPA is the pre-expansion G2P string.
    #[test]
    fn plan_expands_the_r_coloured_vowel_the_way_the_model_renders_it() {
        let spec = plan("buttercup", BodyMix::FEMALE, dictionary()).expect("a plan");
        assert_eq!(stress_marked_ipa(&spec), "bˈʌɾɝkʌp");
    }

    /// A diphthong is one syllable, so it carries one stress mark — not one per half.
    #[test]
    fn a_diphthong_carries_one_stress_mark() {
        let spec = plan("right", BodyMix::MALE, dictionary()).expect("a plan");
        assert_eq!(stress_marked_ipa(&spec), "ɹˈaɪt");
        let spec = plan("light", BodyMix::MALE, dictionary()).expect("a plan");
        assert_eq!(stress_marked_ipa(&spec), "lˈaɪt");
    }

    /// The IPA path says what it was told to say: the length mark is kept, and the vowel is the
    /// one the lesson wrote down.
    #[test]
    fn the_ipa_path_plans_the_ipa_it_was_given() {
        let short = plan_ipa("ʃˈɪp", BodyMix::MALE).expect("a plan");
        assert_eq!(stress_marked_ipa(&short), "ʃˈɪp");

        let long = plan_ipa("ʃˈiːp", BodyMix::MALE).expect("a plan");
        assert_eq!(stress_marked_ipa(&long), "ʃˈip");
        assert!(
            long.phonemes[1].t1 - long.phonemes[1].t0
                > short.phonemes[1].t1 - short.phonemes[1].t0,
            "the long vowel must last longer than the short one"
        );
    }

    /// The IPA path refuses what the engine would silently drop.
    #[test]
    fn ipa_the_engine_cannot_say_is_an_error_not_a_panic() {
        let error = plan_ipa("ʃˈɪʘ", BodyMix::MALE).expect_err("an unknown symbol must fail");
        assert!(error.contains("does not know"), "unhelpful error: {error}");

        let error = BodyArg::from_name("giant").expect_err("an unknown body must fail");
        assert!(error.contains("unknown body"), "unhelpful error: {error}");

        let error = plan_ipa("", BodyMix::MALE).expect_err("an empty IPA must fail");
        assert!(error.contains("no sounds"), "unhelpful error: {error}");
    }

    /// An IPA target renders audio at the engine's rate, like a word does.
    #[test]
    fn the_ipa_path_renders_audio_at_the_engine_rate() {
        let r = render_ipa("ʃˈiːp", BodyMix::MALE).expect("a render");
        assert_eq!(r.sample_rate, 48_000);
        assert!(
            r.samples.iter().any(|s| s.abs() > 0.01),
            "the render must not be silence"
        );
    }

    #[test]
    fn timings_are_monotonic_and_inside_the_utterance() {
        let spec = plan("buttercup", BodyMix::FEMALE, dictionary()).expect("a plan");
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
        let spec = plan("buttercup", BodyMix::FEMALE, dictionary()).expect("a plan");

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
        let fricative_plan = plan("sash", BodyMix::FEMALE, dictionary()).expect("a plan");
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

        let stop_plan = plan("bake", BodyMix::FEMALE, dictionary()).expect("a plan");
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
        let spec = plan("buttercup", BodyMix::FEMALE, dictionary()).expect("a plan");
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
        let r = render("buttercup", BodyMix::FEMALE, dictionary()).expect("a render");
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
        let err = body_from_name("giant")
            .and_then(|mix| plan("buttercup", mix, dictionary()))
            .expect_err("an unknown body must fail");
        assert!(err.contains("unknown body"), "unhelpful error: {err}");
    }

    /// A held phone is a constant sound: it outlasts the phone it comes from, it is not
    /// silence, and it is held at the voice's own pitch.
    #[test]
    fn a_held_phone_outlasts_the_word_and_holds_the_voice_pitch() {
        let _ = dictionary();
        let spec = plan("about", BodyMix::FEMALE, dictionary()).expect("a plan");
        let index = spec
            .phonemes
            .iter()
            .position(|p| p.kind == "vowel")
            .expect("a vowel in about");
        let in_the_word = spec.phonemes[index].t1 - spec.phonemes[index].t0;

        let held = sustain_phone("about", BodyMix::FEMALE, index, 1.5).expect("a held phone");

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
        let _ = dictionary();
        let err = sustain_phone("about", BodyMix::FEMALE, 99, 1.0).expect_err("no such phone");
        assert!(err.contains("no phone"), "unhelpful error: {err}");
        let err = sustain_phone("about", BodyMix::FEMALE, 0, 0.0).expect_err("no time to hold");
        assert!(err.contains("positive"), "unhelpful error: {err}");
    }

    /// A held phone that has a steady sound holds it: the vowel of a word goes on sounding.
    #[test]
    fn a_held_vowel_holds_a_steady_sound() {
        let _ = dictionary();
        let spec = plan("about", BodyMix::FEMALE, dictionary()).expect("a plan");
        let index = spec
            .phonemes
            .iter()
            .position(|p| p.kind == "vowel")
            .expect("a vowel in about");
        let held = sustain_phone("about", BodyMix::FEMALE, index, 1.2).expect("a held phone");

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
        let _ = dictionary();
        let spec = plan("about", BodyMix::FEMALE, dictionary()).expect("a plan");
        let index = spec
            .phonemes
            .iter()
            .position(|p| p.ipa == "t")
            .expect("the t of about");
        let held = sustain_phone("about", BodyMix::FEMALE, index, 1.2).expect("a held phone");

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
        let _ = dictionary();
        for word in ["about", "bad", "then", "think"] {
            let spec = plan(word, BodyMix::FEMALE, dictionary()).expect("a plan");
            let mut checked = 0usize;

            for (index, phone) in spec.phonemes.iter().enumerate() {
                let Ok(held) = sustain_phone(word, BodyMix::FEMALE, index, 1.2) else {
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



    /// The mean pitch of a body's rendering of a word, measured from the track's own telemetry.
    fn mean_f0(mix: BodyMix) -> f64 {
        let track = crate::trajectory::trajectory("buttercup", mix, 1.0, dictionary()).expect("a track");
        let voiced: Vec<f64> = track
            .frames
            .iter()
            .filter(|f| f.tele.voicing > 0.2 && f.tele.f0 > 0.0)
            .map(|f| f.tele.f0)
            .collect();
        assert!(!voiced.is_empty(), "the track must have voiced frames");
        voiced.iter().sum::<f64>() / voiced.len() as f64
    }

    /// The formants of the vowel's target in a spec.
    fn formants_of(spec: &TargetSpec, ipa: &str) -> Vec<f64> {
        spec.phonemes
            .iter()
            .find(|p| p.ipa == ipa)
            .unwrap_or_else(|| panic!("the spec has a {ipa}"))
            .targets
            .formants_hz
            .clone()
    }

    /// THE MIXED BODY IS A VOICE OF ITS OWN: it speaks, it is not either preset, and its pitch
    /// lies between the presets' — which is what a body halfway between a woman and a man should
    /// sound like.
    #[test]
    fn a_mixed_body_renders_between_the_presets() {
        let half = BodyMix::new(0.5, 0.0);
        let male = render("buttercup", BodyMix::MALE, dictionary()).expect("the male render");
        let female = render("buttercup", BodyMix::FEMALE, dictionary()).expect("the female render");
        let mixed = render("buttercup", half, dictionary()).expect("the mixed render");

        assert!(
            mixed.samples.iter().any(|s| s.abs() > 0.01),
            "the mixed render must not be silence"
        );
        assert!(
            mixed.samples != male.samples,
            "the mixed render must differ from the male one"
        );
        assert!(
            mixed.samples != female.samples,
            "the mixed render must differ from the female one"
        );

        let male_f0 = mean_f0(BodyMix::MALE);
        let mixed_f0 = mean_f0(half);
        let female_f0 = mean_f0(BodyMix::FEMALE);
        assert!(
            male_f0 < mixed_f0 && mixed_f0 < female_f0,
            "the mixed body's pitch ({mixed_f0} Hz) must lie between the male's ({male_f0} Hz) \
             and the female's ({female_f0} Hz)"
        );
    }

    /// A MIX ALONG THE CHILD AXIS WORKS TOO: the child's voice sits above the woman's.
    #[test]
    fn a_mixed_body_along_the_child_axis_renders_between_the_presets() {
        let half = BodyMix::new(0.0, 0.5);
        let mixed = render("buttercup", half, dictionary()).expect("the mixed render");
        assert!(
            mixed.samples.iter().any(|s| s.abs() > 0.01),
            "the mixed render must not be silence"
        );

        let male_f0 = mean_f0(BodyMix::MALE);
        let mixed_f0 = mean_f0(half);
        let child_f0 = mean_f0(BodyMix::CHILD);
        assert!(
            male_f0 < mixed_f0 && mixed_f0 < child_f0,
            "the mixed body's pitch ({mixed_f0} Hz) must lie between the male's ({male_f0} Hz) \
             and the child's ({child_f0} Hz)"
        );
    }

    /// THE MIXED BODY'S VOWEL TARGETS LIE BETWEEN THE PRESETS': the formants are the presets'
    /// averaged by the body's weights, and the articulators are the engine's own blend.
    #[test]
    fn a_mixed_body_blends_the_vowel_targets() {
        let half = BodyMix::new(0.5, 0.0);
        let male = plan("about", BodyMix::MALE, dictionary()).expect("a plan");
        let female = plan("about", BodyMix::FEMALE, dictionary()).expect("a plan");
        let mixed = plan("about", half, dictionary()).expect("a plan");

        let male_formants = formants_of(&male, "ə");
        let female_formants = formants_of(&female, "ə");
        let mixed_formants = formants_of(&mixed, "ə");
        assert_eq!(mixed_formants.len(), 3, "F1, F2, F3");
        for (i, mixed_f) in mixed_formants.iter().enumerate() {
            assert!(
                male_formants[i] < *mixed_f && *mixed_f < female_formants[i],
                "F{} of ə must lie between the presets': {} and {} against {}",
                i + 1,
                male_formants[i],
                female_formants[i],
                mixed_f
            );
        }

        let tb_x = |spec: &TargetSpec| {
            spec.phonemes
                .iter()
                .find(|p| p.ipa == "ə")
                .expect("the vowel")
                .targets
                .artic
                .get("tbX")
                .copied()
                .expect("the tongue body")
        };
        let male_tb = tb_x(&male);
        let mixed_tb = tb_x(&mixed);
        let female_tb = tb_x(&female);
        assert!(
            male_tb < mixed_tb && mixed_tb < female_tb,
            "the tongue body must lie between the presets': {male_tb} and {female_tb} against \
             {mixed_tb}"
        );
    }

    /// THE THREE PRESETS ARE UNCHANGED: a preset still gives exactly the numbers its own
    /// calibration gives, and it still speaks.
    #[test]
    fn the_three_presets_still_work_exactly_as_before() {
        let table = chimera::phonetics::planner::vowel_table();
        for (name, mix) in [
            ("male", BodyMix::MALE),
            ("female", BodyMix::FEMALE),
            ("child", BodyMix::CHILD),
        ] {
            let spec = plan("about", mix, dictionary()).expect("a plan");
            assert_eq!(spec.body, mix, "the spec names the body it was planned for");

            let calibrated = table
                .get(name)
                .and_then(|bodies| bodies.get("ə"))
                .expect("the calibrated vowel");
            let formants = formants_of(&spec, "ə");
            assert_eq!(
                formants,
                calibrated.formants.iter().copied().take(3).collect::<Vec<f64>>(),
                "the {name} body's formants are its own calibration's"
            );

            let vowel = spec
                .phonemes
                .iter()
                .find(|p| p.ipa == "ə")
                .expect("the vowel of about");
            for (key, x) in calibrated.artic.iter() {
                assert_eq!(
                    vowel.targets.artic.get(key.name()).copied(),
                    Some(x),
                    "the {name} body's {} is its own calibration's",
                    key.name()
                );
            }

            let rendered = render("about", mix, dictionary()).expect("a render");
            assert!(
                rendered.samples.iter().any(|s| s.abs() > 0.01),
                "the {name} body must still speak"
            );
        }
    }

    /// THE SPEC SAYS THE BODY AS A MIX: the two weights, and both of them.
    #[test]
    fn the_spec_says_the_body_as_a_mix() {
        let spec = plan("buttercup", BodyMix::new(0.5, 0.2), dictionary()).expect("a plan");
        let json = serde_json::to_value(&spec).expect("the spec as JSON");

        assert_eq!(json["body"]["female"], serde_json::json!(0.5));
        assert_eq!(json["body"]["child"], serde_json::json!(0.2));
        assert!(
            json["body"].get("female").is_some() && json["body"].get("child").is_some(),
            "the body must carry both weights: {body}",
            body = json["body"]
        );
    }

    /// THE BODY COMES IN EITHER WAY: a preset name, or the two weights.
    #[test]
    fn a_body_may_be_named_or_mixed() {
        let named: BodyArg = serde_json::from_str("\"female\"").expect("a named body");
        assert_eq!(named.mix(), BodyMix::FEMALE);

        let mixed: BodyArg =
            serde_json::from_str("{\"female\":0.5,\"child\":0.2}").expect("a mixed body");
        assert_eq!(mixed.mix(), BodyMix::new(0.5, 0.2));

        let child: BodyArg = serde_json::from_str("\"child\"").expect("a named body");
        assert_eq!(child.mix(), BodyMix::CHILD);
    }

    /// A MIX OUT OF RANGE IS AN ERROR, NOT A PANIC: the engine's own mix would clamp it, and a
    /// clamped body is not the body the client asked for.
    #[test]
    fn a_mix_out_of_range_is_an_error_not_a_panic() {
        assert!(BodyArg::from_mix(1.5, 0.0).is_err(), "a weight over 1");
        assert!(BodyArg::from_mix(0.0, -0.5).is_err(), "a weight under 0");
        assert!(BodyArg::from_mix(f64::NAN, 0.0).is_err(), "a weight that is not a number");
        assert!(BodyArg::from_mix(0.0, f64::INFINITY).is_err(), "an infinite weight");

        let out_of_range = BodyMix { female: 2.0, child: 0.0 };
        assert!(check_mix(out_of_range).is_err(), "an unchecked mix is caught");
        assert!(
            plan("about", out_of_range, dictionary()).is_err(),
            "a plan cannot be made for a body that cannot be used"
        );
        assert!(
            crate::trajectory::trajectory("about", out_of_range, 1.0, dictionary()).is_err(),
            "a track cannot be made for a body that cannot be used"
        );
    }
}
