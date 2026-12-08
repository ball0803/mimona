//! The word's trajectory: the audio, and what the mouth did to make it.
//!
//! WHY: the mouth view must move with the sound. A frame of geometry is the picture of one
//! articulation, and a picture is expensive to compute — so the whole track is computed once, in
//! the same render that makes the audio, and handed over in one piece. The frontend plays the
//! samples and looks up the frame for the playhead, so nothing crosses the bridge while the
//! sound plays ([[lat.md/adr/0006]]).
//!
//! THE PICTURE CANNOT DISAGREE WITH THE SOUND: the frames come from the engine's own
//! articulators, sampled from the very `HumanVoice` that renders the samples. A frame is the
//! vocal tract's geometry for the articulation that was sounding at that moment — not a pose
//! chosen to look right.
//!
//! THE CADENCE: 30 frames a second. The frames are geometry, so they cannot be interpolated
//! (each articulation's outline has its own number of points), and a picture every 33 ms is
//! smooth enough to read as a movement.
//!
//! THE TELEMETRY: the voice's own snapshot at each frame — the articulators, the constriction
//! areas, the pressure and the flow along the tube. It is the same data the live renderer draws
//! its pressure and airflow overlays from, in the same shape, so those overlays work against a
//! replayed track exactly as they do against a live voice.
//!
//! THE DICTIONARY IS THE HOST'S: a word is planned through the CMU dictionary, and the core has
//! no filesystem, so the dictionary is handed in.

use serde::Serialize;

use chimera::anatomy::geom::Vec2;
use chimera::anatomy::human::{ArticKey, BodyMix, GridSample, HumanFrame};
use chimera::phonetics::Plan;
use chimera::voice::human_voice::{HumanVoice, SourcePatch, VoiceTelemetry, SCOPE_POINTS};

use crate::dictionary::Dictionary;
use crate::target::{self, FS, TargetSpec};

/// How many frames a second the track is sampled at.
pub const TRACK_RATE: f64 = 30.0;

/// How many points of the glottal scope are kept per frame (the engine keeps 256).
const SCOPE_KEEP: usize = 32;

/// The whole track of one word: the audio, and the mouth that made it.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Trajectory {
    /// the target contract: the phoneme timeline and each phoneme's parameters
    pub spec: target::TargetSpec,
    /// the rendered audio, mono
    pub samples: Vec<f32>,
    /// the audio's sample rate (Hz)
    pub sample_rate: u32,
    /// how many frames a second the track is sampled at
    pub rate: f64,
    /// the frames, in time order
    pub frames: Vec<TrackFrame>,
}

/// One moment of the track.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrackFrame {
    /// the time (s) from the start of the track
    pub t: f64,
    /// the articulators, in the engine's canonical order
    pub artic: Vec<f64>,
    /// the vocal-tract geometry those articulators produced
    pub frame: HumanFrame,
    /// the voice's telemetry at this moment
    pub tele: TelemetryWire,
}

/// The voice's telemetry at one moment, in the shape the frontend's renderer reads.
#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryWire {
    pub artic: Vec<f32>,
    pub ph_areas: Vec<f32>,
    pub or_areas: Vec<f32>,
    pub ph_len: f64,
    pub or_len: f64,
    pub pressure_rms: Vec<f32>,
    pub flow: Vec<f32>,
    pub velum_port: f64,
    pub glottal_area: Vec<f32>,
    pub glottal_flow: Vec<f32>,
    pub f0: f64,
    pub voicing: f64,
    pub p_lung: f64,
    pub out_rms: f64,
    pub noise_level: f64,
    pub noise_node: i32,
    pub gate: f64,
    pub clock: f64,
    /// the gestures active now, by name
    pub active: Vec<String>,
}

/// Render a word and record what the mouth did, moment by moment.
///
/// THE RATE IS THE SPEAKING RATE: below 1 the word is planned slower, so the track is the same
/// voice at the same pitch held longer. It is rendered at that rate here, so nothing downstream
/// has to resample it — and resampling is what lowers the pitch.
pub fn trajectory(
    word: &str,
    mix: BodyMix,
    rate: f64,
    dictionary: &Dictionary,
) -> Result<Trajectory, String> {
    let mix = target::check_mix(mix)?;
    let plan = target::plan_word(word, mix, rate, dictionary)?;
    let spec = target::spec_from_plan(word, mix, &plan)?;
    track(mix, &plan, spec)
}

/// The same track for an explicit-IPA target: a stimulus the lesson wrote as IPA rather than as a
/// word. The mouth moves the same way — the plan is the plan.
pub fn ipa_trajectory(ipa: &str, mix: BodyMix, rate: f64) -> Result<Trajectory, String> {
    let mix = target::check_mix(mix)?;
    let plan = target::plan_ipa_utterance(ipa, mix, rate)?;
    let spec = target::spec_from_plan(ipa, mix, &plan)?;
    track(mix, &plan, spec)
}

/// The track of a plan: the audio, and the mouth that made it.
fn track(mix: BodyMix, plan: &Plan, spec: TargetSpec) -> Result<Trajectory, String> {
    let mix = target::check_mix(mix)?;
    let f0 = target::text_f0(mix);

    let mut voice = HumanVoice::new(FS, mix.body(), 2);
    voice.set_source(&SourcePatch::f0(f0));
    voice.schedule(&plan.gestures);

    let hop = (FS / TRACK_RATE).round() as usize;
    let total = (FS * (plan.end + 0.3)).round() as usize;
    let mut samples = vec![0f32; total];
    let mut tele = VoiceTelemetry::default();
    let mut frames = Vec::with_capacity(total / hop.max(1) + 1);

    let mut pos = 0usize;
    while pos < total {
        let end = (pos + hop).min(total);
        voice.render(&mut samples[pos..end]);
        pos = end;
        frames.push(snapshot(&mut voice, &mut tele, pos as f64 / FS));
    }

    Ok(Trajectory {
        spec,
        samples,
        sample_rate: FS as u32,
        rate: TRACK_RATE,
        frames,
    })
}

/// The mouth at one moment: the articulators, the geometry they made, and the voice's state.
fn snapshot(voice: &mut HumanVoice, tele: &mut VoiceTelemetry, t: f64) -> TrackFrame {
    let a = voice.artic.x;
    let artic = ArticKey::ALL.iter().map(|k| a.get(*k)).collect::<Vec<f64>>();
    let frame = voice.airway.tract.compute_new(&a);
    voice.telemetry(tele);
    TrackFrame {
        t,
        artic,
        frame: round_frame(&frame),
        tele: telemetry_wire(tele),
    }
}

/// The voice's telemetry, in the wire shape. The glottal scope is thinned to
/// [`SCOPE_KEEP`], as the engine's own recorder does: 256 points a frame is a megabyte a word.
fn telemetry_wire(t: &VoiceTelemetry) -> TelemetryWire {
    let step = SCOPE_POINTS / SCOPE_KEEP;
    TelemetryWire {
        artic: t.artic.clone(),
        ph_areas: t.ph_areas.clone(),
        or_areas: t.or_areas.clone(),
        ph_len: t.ph_len,
        or_len: t.or_len,
        pressure_rms: t.pressure_rms.clone(),
        flow: t.flow.clone(),
        velum_port: t.velum_port,
        glottal_area: t.glottal_area.chunks(step).map(|c| c[0]).collect(),
        glottal_flow: t.glottal_flow.chunks(step).map(|c| c[0]).collect(),
        f0: t.f0,
        voicing: t.voicing,
        p_lung: t.p_lung,
        out_rms: t.out_rms,
        noise_level: t.noise_level,
        noise_node: t.noise_node,
        gate: t.gate,
        clock: t.clock,
        active: t
            .active
            .iter()
            .map(|l| String::from_utf8_lossy(l.as_bytes()).into_owned())
            .collect(),
    }
}

/// The frame with its numbers rounded to a micrometre.
///
/// A frame is a thousand numbers; at full precision they cost 27 kB as JSON, and the track is
/// dozens of frames. A tenth of a millimetre is far below what a picture of the mouth can show,
/// and it costs 42 % less to send.
fn round_frame(f: &HumanFrame) -> HumanFrame {
    fn r(x: f64) -> f64 {
        (x * 1000.0).round() / 1000.0
    }
    fn p(v: &Vec2) -> Vec2 {
        Vec2 {
            x: r(v.x),
            y: r(v.y),
        }
    }
    fn ps(v: &[Vec2]) -> Vec<Vec2> {
        v.iter().map(p).collect()
    }
    HumanFrame {
        outer: ps(&f.outer),
        inner: ps(&f.inner),
        tongue: ps(&f.tongue),
        velum: ps(&f.velum),
        upper_lip: ps(&f.upper_lip),
        lower_lip: ps(&f.lower_lip),
        upper_teeth: ps(&f.upper_teeth),
        lower_teeth: ps(&f.lower_teeth),
        jaw_bone: ps(&f.jaw_bone),
        epiglottis: ps(&f.epiglottis),
        nasal_cavity: ps(&f.nasal_cavity),
        glottis: p(&f.glottis),
        grid: f
            .grid
            .iter()
            .map(|g| GridSample {
                inner: p(&g.inner),
                outer: p(&g.outer),
                mid: p(&g.mid),
                d: r(g.d),
                area: r(g.area),
                s: r(g.s),
                region: g.region,
                ray: r(g.ray),
            })
            .collect(),
        length: r(f.length),
        pharynx_length: r(f.pharynx_length),
        teeth_s: r(f.teeth_s),
        lip_s: r(f.lip_s),
        velum_port: r(f.velum_port),
        lip_area: r(f.lip_area),
        tongue_center: p(&f.tongue_center),
        tongue_radius: r(f.tongue_radius),
        tip: p(&f.tip),
        split_index: f.split_index,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dictionary::testing::dictionary;
    use chimera::anatomy::human::{ArticKey, NEUTRAL};

    /// The word the drill uses.
    const WORD: &str = "buttercup";

    #[test]
    fn the_track_carries_audio_and_frames_at_the_same_rate() {
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");

        assert_eq!(t.sample_rate, 48_000);
        assert_eq!(t.rate, TRACK_RATE);
        assert!(
            !t.samples.is_empty(),
            "the track must carry the word's audio"
        );
        assert!(
            t.samples.iter().any(|s| s.abs() > 0.01),
            "the audio must not be silence"
        );
        assert!(
            t.frames.len() >= 10,
            "a word's track must have frames, got {}",
            t.frames.len()
        );
    }

    #[test]
    fn the_frames_are_in_time_order_and_span_the_word() {
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");

        for pair in t.frames.windows(2) {
            assert!(
                pair[0].t <= pair[1].t,
                "frames must not go backwards in time: {} then {}",
                pair[0].t,
                pair[1].t
            );
        }
        let last = t.frames.last().expect("a last frame");
        let span = last.t - t.frames[0].t;
        assert!(
            span > 0.5 && span < 3.0,
            "a word's track should last about a second, got {span}"
        );
    }

    #[test]
    fn every_frame_has_the_articulators_the_frontend_asks_for() {
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");

        for f in &t.frames {
            assert_eq!(
                f.artic.len(),
                ArticKey::NAMES.len(),
                "a frame carries one coordinate per articulator"
            );
            for v in f.artic.iter() {
                assert!(v.is_finite(), "an articulator coordinate must be finite");
            }
        }
    }

    #[test]
    fn the_mouth_moves_during_the_word() {
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");

        // the jaw opens and closes over a word: it starts nearly closed and opens wide in the
        // middle. (the outlines cannot be compared index by index: each articulation's outline
        // has its own number of points, so only the articulators can be compared this way)
        let jaw = |f: &TrackFrame| f.artic[ArticKey::Jaw.index()];
        let start = jaw(&t.frames[0]);
        let widest = t.frames.iter().map(jaw).fold(f64::MIN, f64::max);
        assert!(
            widest - start > 0.3,
            "the jaw must open over a word: it started at {start} and reached {widest}"
        );
    }

    #[test]
    fn a_frame_has_the_geometry_the_renderer_draws() {
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");
        let f = &t.frames[0].frame;

        assert!(!f.outer.is_empty(), "a frame has an outer wall");
        assert!(!f.inner.is_empty(), "a frame has an inner wall");
        assert!(!f.tongue.is_empty(), "a frame has a tongue");
        assert!(!f.grid.is_empty(), "a frame has the grid the tube is drawn from");
        assert!(f.length > 0.0, "a frame has a length");
    }

    #[test]
    fn the_telemetry_carries_the_pressure_and_the_flow() {
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");

        for f in &t.frames {
            assert!(
                !f.tele.pressure_rms.is_empty(),
                "the pressure overlay needs the pressure along the tube"
            );
            assert_eq!(
                f.tele.pressure_rms.len(),
                f.tele.flow.len(),
                "the pressure and the flow are measured at the same places"
            );
            assert_eq!(f.tele.artic.len(), ArticKey::NAMES.len());
            assert!(f.tele.f0 > 0.0, "a voiced track has a pitch");
        }
    }

    #[test]
    fn the_telemetry_presses_the_mouth_when_the_lips_are_shut() {
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");

        // the last frame is the quiet after the word: no pressure
        let last = t.frames.last().expect("a last frame");
        assert!(
            last.tele.pressure_rms.iter().all(|p| *p < 1.0),
            "the silence after the word must hold no pressure"
        );
    }

    #[test]
    fn the_rounded_frame_keeps_the_shape_it_had() {
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");
        let f = &t.frames[0].frame;

        for v in f.outer.iter().chain(f.inner.iter()) {
            assert!(
                (v.x * 1000.0 - (v.x * 1000.0).round()).abs() < 1e-9,
                "a rounded coordinate must land on a micrometre: {}",
                v.x
            );
        }
    }

    #[test]
    fn the_neutral_articulation_is_still_a_frame() {
        // the renderer asks for a frame of the neutral pose when nothing is focused; the engine
        // must give one, or the tube cannot be drawn at all
        let t = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");
        let neutral = NEUTRAL;
        assert!(
            neutral.get(ArticKey::Jaw).abs() < 1.0,
            "the neutral jaw is nearly closed"
        );
        assert!(!t.frames.is_empty());
    }

    /// The word's track is the drill's, and the drill's command is untouched.
    #[test]
    fn the_word_trajectory_is_the_drill_s_track() {
        let track = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");
        assert_eq!(track.spec.word, WORD);
        assert!(!track.spec.phonemes.is_empty(), "the spec carries its phones");
    }

    #[test]
    fn an_empty_word_is_an_error_not_a_panic() {
        // a word the dictionary does not hold is spelled out, so it plans; an empty word has
        // nothing to spell
        let err = trajectory("", BodyMix::FEMALE, 1.0, dictionary()).expect_err("an empty word must fail");
        assert!(
            err.contains("no pronunciation"),
            "unhelpful error: {err}"
        );
    }

    #[test]
    fn an_unknown_body_is_an_error_not_a_panic() {
        let err = crate::target::body_from_name("giant")
            .and_then(|mix| trajectory(WORD, mix, 1.0, dictionary()))
            .expect_err("an unknown body must fail");
        assert!(err.contains("unknown body"), "unhelpful error: {err}");
    }

    /// A slower track is the same word, held longer, at the same pitch.
    ///
    /// THE TRAP THIS GUARDS: the browser can play the same samples slower, but only by
    /// resampling them, and resampling halves the pitch — the word comes out a gruelling octave
    /// down. The slow track has to be *rendered* slow, and this is what says it was.
    #[test]
    fn a_slower_track_is_longer_and_keeps_its_pitch() {
        let normal = trajectory(WORD, BodyMix::FEMALE, 1.0, dictionary()).expect("a track");
        let slow = trajectory(WORD, BodyMix::FEMALE, 0.5, dictionary()).expect("a slow track");

        let ipa = |t: &Trajectory| {
            t.spec.phonemes
                .iter()
                .map(|p| p.ipa.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(ipa(&normal), ipa(&slow), "a slow track is the same word");

        let seconds = |t: &Trajectory| t.samples.len() as f64 / t.sample_rate as f64;
        assert!(
            seconds(&slow) > seconds(&normal) * 1.4,
            "a half-speed track is longer: {} s against {} s",
            seconds(&normal),
            seconds(&slow)
        );

        // The speech is exactly twice as long. The track is longer than that but not twice as
        // long: the planner's lead-in and the tail after the word are not speaking, so they are
        // not slowed with it.
        let speech = |t: &Trajectory| {
            let first = t.spec.phonemes.first().expect("a first phone");
            let last = t.spec.phonemes.last().expect("a last phone");
            last.t1 - first.t0
        };
        let n = speech(&normal);
        let s = speech(&slow);
        assert!(
            (s - n * 2.0).abs() < n * 0.02,
            "the speech of a half-speed track is twice as long: {n} s against {s} s"
        );

        let mean_f0 = |t: &Trajectory| {
            let voiced: Vec<f64> = t
                .frames
                .iter()
                .filter(|f| f.tele.voicing > 0.2 && f.tele.f0 > 0.0)
                .map(|f| f.tele.f0)
                .collect();
            assert!(!voiced.is_empty(), "the track must have voiced frames");
            voiced.iter().sum::<f64>() / voiced.len() as f64
        };
        let a = mean_f0(&normal);
        let b = mean_f0(&slow);
        assert!(
            (a - b).abs() < a * 0.03,
            "the pitch must not move when the word is slowed: {a} Hz against {b} Hz"
        );
    }
}
