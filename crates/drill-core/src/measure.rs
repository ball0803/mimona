//! The learner's own voice, measured against the plan for the word.
//!
//! WHAT THIS IS: a measurement of the learner's own recording, against the plan the engine made
//! for the same word and the same body. It says how the learner's vowels, durations and stress
//! differ from the target's, and it reads the learner's utterance as IPA **aligned to the target**.
//!
//! WHAT THIS IS NOT: a score. There is no native-speaker reference distribution here, so nothing
//! in this module is ever a score and nothing in it claims anything about a native speaker. The
//! comparison is against the model's own target for that phone, for that body — the same
//! reference the drill's own attempt measurement uses
//! ([[lat.md/specs/scoring-spec]], [[lat.md/architecture/exercise-runtime]]).
//!
//! THE IPA IS ALIGNED, NOT RECOGNISED: the target's phone sequence is known before the learner
//! speaks, so the capture is lined up against it and the reading is what the alignment says the
//! learner produced. It is not a free transcription, and it is not a recognition: a phone the
//! alignment cannot place acoustically is reported as the target's own, not guessed at. The
//! graph's rule stands — a score never comes from a transcript
//! ([[lat.md/agents/agent-rules]]).
//!
//! WHY THE ENGINE MEASURES IT AND NOT THE BROWSER: the vendored engine already carries the
//! measurements this needs — YIN for pitch (`chimera::analysis::pitch`), LPC for formants
//! (`chimera::analysis::lpc`) — and the scoring contract asks for LPC at order 12. Measuring here
//! means the app, the browser preview and the scoring service later all read the same numbers.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use chimera::airway::decimator::design_lowpass;
use chimera::analysis::lpc::{FormantOpts, estimate_formants};
use chimera::analysis::pitch::{YinOpts, yin_pitch};
use chimera::phonetics::planner::VowelTable;
use serde::Serialize;

use crate::dictionary::Dictionary;
use crate::target::{plan, stress_marked_ipa, BodyMix, TargetSpec};

/// The first two formants of a sound, in Hz.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Formants {
    pub f1: f64,
    pub f2: f64,
}

/// One moment of the learner's own voice, measured.
#[derive(Serialize, Clone, Copy, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AttemptFrame {
    /// the time (s) from the start of the capture
    pub t: f64,
    /// the level, 0..1, over the capture's loudest frame
    pub level: f64,
    /// the pitch in Hz; 0 when the frame is not voiced
    pub f0: f64,
    /// the first formant in Hz; 0 when the frame is not voiced
    pub f1: f64,
    /// the second formant in Hz; 0 when the frame is not voiced
    pub f2: f64,
}

/// One phone of the target, as the learner made it.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PhoneMeasure {
    /// the phone's index in the plan
    pub index: usize,
    /// the phone's IPA, the target's own
    pub ipa: String,
    /// the phone's kind, the engine's own classification
    pub kind: String,
    /// the learner's own formants for this phone; null when the phone was not measured
    pub measured: Option<Formants>,
    /// the target's formants for this phone; null when the target has none
    pub target: Option<Formants>,
    /// how close the measurement was to the target, 0..100; null when not measured
    pub match_percent: Option<f64>,
    /// whether the learner made a different vowel than the target
    pub off: bool,
    /// the vowel the measurement was nearer to, when it was off
    pub closest_other: Option<String>,
    /// the learner's own duration for this phone, in seconds; null when not measured
    pub duration_s: Option<f64>,
    /// the learner's own start for this phone, in seconds from the start of the capture; null
    /// when the phone was not measured
    pub t0: Option<f64>,
    /// the learner's own end for this phone, in seconds from the start of the capture; null when
    /// the phone was not measured
    pub t1: Option<f64>,
    /// the target's duration for this phone, in seconds; null when the target has none
    pub target_duration_s: Option<f64>,
    /// the learner's duration over the target's; 1 is the same
    pub duration_ratio: Option<f64>,
    /// the learner's pitch over this phone, in Hz; null when the phone was not voiced
    pub f0: Option<f64>,
    /// whether the phone's duration is off by more than the tolerance
    pub duration_off: bool,
    /// whether the phone's stress is off
    pub stress_off: bool,
}

/// A sound the learner made that the target does not have.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ExtraSound {
    /// the sound's start, in seconds from the start of the capture
    pub t0: f64,
    /// the sound's end, in seconds from the start of the capture
    pub t1: f64,
    /// "vowel" or "consonant"
    pub kind: String,
    /// the nearest calibrated vowel, when the sound was a vowel
    pub nearest: Option<String>,
}

/// Everything the engine measured of one attempt.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AttemptMeasurement {
    /// the rate the capture was at
    pub sample_rate: u32,
    /// the capture's duration, in seconds, after the silence was trimmed
    pub duration_s: f64,
    /// the trimmed capture's samples, base64 of little-endian f32 — so the clip the learner hears
    /// back is exactly the audio that was measured
    pub samples: String,
    /// the silence taken off the front, in seconds
    pub trimmed_lead_s: f64,
    /// the silence taken off the end, in seconds
    pub trimmed_tail_s: f64,
    /// the long pauses inside the capture that were shortened, in seconds
    pub trimmed_inner_s: f64,
    /// the moments the capture was measured into, every 25 ms
    pub frames: Vec<AttemptFrame>,
    /// the capture's envelope, one value per bucket, for drawing
    pub peaks: Vec<f32>,
    /// the phones of the plan, measured against the learner
    pub phones: Vec<PhoneMeasure>,
    /// the target's own IPA, with its stress
    pub target_ipa: String,
    /// what the learner said, aligned to the target: the target's IPA with the changes in it
    pub heard_ipa: String,
    /// the sounds the learner made that the target does not have
    pub extras: Vec<ExtraSound>,
    /// the phones of the target the learner did not make
    pub missing: Vec<usize>,
    /// whether the stress is off
    pub stress_off: bool,
    /// why nothing could be measured, when nothing could
    pub reason: Option<String>,
}

/// The plan the measurement was made against, and the numbers read from the capture.
///
/// The plan is asked for here, from the same word and the same body, so the measurement and the
/// target the learner heard are the same plan — planning is arithmetic and costs nothing next to
/// a render, so there is no reason to make the client carry it back in.
pub fn measure_attempt(
    samples_base64: &str,
    sample_rate: u32,
    word: &str,
    mix: BodyMix,
    dictionary: &Dictionary,
) -> Result<AttemptMeasurement, String> {
    let spec = plan(word, mix, dictionary)?;
    let samples = decode_base64(samples_base64)?;
    measure_samples(&samples, sample_rate, &spec)
}

/// Measure a capture against a plan.
///
/// THE CAPTURE IS BYTES: little-endian f32 samples, the shape the client records in and the shape
/// the measurement is handed back in, so the clip the learner hears is exactly the audio that was
/// measured.
pub fn measure_samples(
    samples: &[u8],
    sample_rate: u32,
    spec: &TargetSpec,
) -> Result<AttemptMeasurement, String> {
    if sample_rate == 0 {
        return Err("the capture has no sample rate".to_string());
    }
    let target_ipa = stress_marked_ipa(spec);
    let pcm = samples_to_f32(samples)?;

    // A WORD WITH NO VOWEL CANNOT BE MEASURED: there is nothing to line the capture up with.
    let slots: Vec<Slot> = spec
        .phonemes
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == "vowel")
        .map(|(phone, p)| Slot {
            phone,
            ipa: p.ipa.clone(),
            stress: p.stress,
            target: plan_formants(p),
            target_duration_s: p.t1 - p.t0,
        })
        .collect();
    if slots.is_empty() {
        return Ok(empty_measurement(
            sample_rate,
            spec,
            &target_ipa,
            "The word has no vowel to measure.",
        ));
    }

    let trimmed = trim(&pcm, sample_rate);
    if !trimmed.spoke {
        return Ok(empty_measurement(
            sample_rate,
            spec,
            &target_ipa,
            "No voice was heard.",
        ));
    }

    let frames = measure_frames(&trimmed.samples, sample_rate);
    let stretches = voiced_stretches(&frames, FRAME_HOP_S);
    if stretches.is_empty() {
        return Ok(empty_measurement(
            sample_rate,
            spec,
            &target_ipa,
            "The capture was too short to line up with the plan.",
        ));
    }

    let table = blended_vowels(spec.body)?;
    let alignment = align(&stretches, &slots);
    let stress = stress_of(&slots, &stretches, &alignment);

    let mut phones = measure_phones(spec, &slots, &stretches, &alignment, &table);
    for phone in phones.iter_mut() {
        phone.stress_off = stress.per_phone.get(&phone.index).copied().unwrap_or(false);
    }

    let extras = extras_of(spec, &slots, &stretches, &alignment, &table, &frames, &trimmed);
    let heard_ipa = heard_ipa(spec, &slots, &stretches, &alignment, &table, &extras, &frames, &trimmed);

    let missing: Vec<usize> = slots
        .iter()
        .enumerate()
        .filter(|(j, _)| alignment.matched_slot[*j].is_none())
        .map(|(_, slot)| slot.phone)
        .collect();

    Ok(AttemptMeasurement {
        sample_rate,
        duration_s: trimmed.samples.len() as f64 / sample_rate as f64,
        samples: encode_base64(&f32_to_bytes(&trimmed.samples)),
        trimmed_lead_s: trimmed.lead_s,
        trimmed_tail_s: trimmed.tail_s,
        trimmed_inner_s: trimmed.inner_s,
        frames: frames
            .iter()
            .map(|f| AttemptFrame {
                t: f.t,
                level: f.level,
                f0: f.f0,
                f1: f.f1,
                f2: f.f2,
            })
            .collect(),
        peaks: peaks(&trimmed.samples, sample_rate),
        phones,
        target_ipa,
        heard_ipa,
        extras,
        missing,
        stress_off: stress.attempt,
        reason: None,
    })
}

/// Decode base64 into bytes. The standard alphabet, with or without padding.
pub fn decode_base64(text: &str) -> Result<Vec<u8>, String> {
    let mut values: Vec<u8> = Vec::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            b'=' => continue,
            other => values.push(
                base64_value(other)
                    .ok_or_else(|| format!("the capture is not base64: {:?}", other as char))?,
            ),
        }
    }
    if values.len() % 4 == 1 {
        return Err("the capture is not base64: a group of one character".to_string());
    }
    let mut out = Vec::with_capacity(values.len() / 4 * 3);
    for group in values.chunks(4) {
        let b0 = group[0] as u32;
        let b1 = group[1] as u32;
        out.push((((b0 << 2) | (b1 >> 4)) & 0xff) as u8);
        if group.len() > 2 {
            let b2 = group[2] as u32;
            out.push(((((b1 & 0x0f) << 4) | (b2 >> 2)) & 0xff) as u8);
            if group.len() > 3 {
                let b3 = group[3] as u32;
                out.push((((b2 & 0x03) << 6) | b3) as u8);
            }
        }
    }
    Ok(out)
}

/// Encode bytes as base64. The standard alphabet, with padding.
pub fn encode_base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let packed = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(packed >> 18) as usize & 63] as char);
        out.push(ALPHABET[(packed >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(packed >> 6) as usize & 63] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[packed as usize & 63] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// The value of a base64 character, or None when it is not one.
fn base64_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// The trim's hop, in seconds.
const TRIM_HOP_S: f64 = 0.010;
/// The trim's window, in seconds.
const TRIM_WIN_S: f64 = 0.020;
/// The silence kept around the speech, in seconds.
const TRIM_PAD_S: f64 = 0.040;
/// The longest internal silence left as it is, in seconds.
const INNER_MAX_S: f64 = 0.500;
/// The internal silence that is kept, in seconds.
const INNER_KEEP_S: f64 = 0.250;
/// The measurement's hop, in seconds.
const FRAME_HOP_S: f64 = 0.025;
/// The measurement's window, in seconds.
const FRAME_WIN_S: f64 = 0.050;
/// The rate the formants are read at: the band the capture is read in lands as close to it as the
/// capture's own rate allows.
///
/// WHY A BAND: an LPC of order 12 puts six pole pairs over the band it is given, so over a wide
/// band a vowel's F1 and F2 fall inside one broad envelope — every frame comes back without a
/// formant, and the alignment then has nothing to line the capture up with. It is the width of
/// the band and not the rate of the capture that decides it. Measured on a synthetic vowel with
/// F1 623 and F2 1714, read with the same order 12: a 48 kHz band and a 24 kHz band come back
/// with no root at all, a 12 kHz band with 603 and 1836, and an 8 kHz band with a spurious 827
/// root between the two formants, which the reading then takes for F2. A 16 kHz band comes back
/// with 625 and 1861, so the band may be a little wider than this rate but not much wider.
///
/// WHY THE CLOSEST BAND: the band is found by dividing the capture's rate down to this rate, so
/// the divisor is rounded rather than taken up: a 48 kHz capture is read at 12 kHz, a 44.1 kHz one
/// at 11.025 kHz, a 24 kHz one at 12 kHz, and a 16 kHz one is read as it is, because dividing it
/// further would put it in the 8 kHz band that reads F2 wrong.
///
/// Upstream reads its own formants this way: `chimera compare tsp` band-limits the recording and
/// decimates it to 12 kHz before it runs the LPC (`crates/chimera-cli/src/compare/tsp.rs`).
const FORMANT_RATE: u32 = 12_000;
/// The band-limiting filter's taps per phase of the decimation: the engine's own decimator
/// sizes its filter this way (`chimera::airway::decimator::Decimator`).
const BAND_TAPS_PER_PHASE: usize = 24;
/// The band-limiting filter's Kaiser shape: the engine's own decimator's.
const BAND_BETA: f64 = 8.5;
/// The band-limiting filter's cutoff, as a fraction of the decimated rate. The engine's own
/// decimator uses the same fraction of the rate it decimates to.
const BAND_CUTOFF: f64 = 0.46;
/// The gap between two stretches of voice that are still one stretch, in seconds.
const STRETCH_GAP_S: f64 = 0.120;
/// The shortest stretch of voice that is read, in seconds.
const MIN_STRETCH_S: f64 = 0.080;
/// How much of a stretch is read, at its middle: the onset and the offset are transitions.
const READ_MIDDLE: f64 = 0.60;
/// The cost of leaving a stretch or a slot unmatched, in the alignment.
const GAP_COST: f64 = 0.6;
/// The number of buckets the envelope is drawn in.
const PEAK_BUCKETS: usize = 240;
/// The bucket the envelope falls back to, in seconds.
const PEAK_BUCKET_S: f64 = 0.025;
/// How far above the unstressed mean the stressed phone's pitch has to be.
const STRESS_RATIO: f64 = 1.08;
/// The tolerance on a vowel's duration, as a fraction of the target.
const VOWEL_DURATION_TOLERANCE: f64 = 0.35;
/// The tolerance on a consonant's duration, as a fraction of the target.
const CONSONANT_DURATION_TOLERANCE: f64 = 0.5;
/// The symbol of a phone the learner did not make.
const MISSING_SYMBOL: &str = "\u{2205}";

/// A plan's vowel slot: a phone the learner has to make.
struct Slot {
    /// the phone's index in the plan
    phone: usize,
    /// the phone's IPA, the target's own
    ipa: String,
    /// the plan's stress on it
    stress: Option<u8>,
    /// the target's first two formants, when the plan has them
    target: Option<Formants>,
    /// how long the target holds it, in seconds
    target_duration_s: f64,
}

/// One moment of the capture, measured.
struct Frame {
    /// the time (s) from the start of the trimmed capture
    t: f64,
    /// the frame's own level
    rms: f64,
    /// the level over the loudest frame
    level: f64,
    /// the pitch in Hz; 0 when the frame is not voiced
    f0: f64,
    /// the first formant in Hz; 0 when the frame has none
    f1: f64,
    /// the second formant in Hz; 0 when the frame has none
    f2: f64,
}

/// A stretch of voice in the capture.
struct Stretch {
    /// the index of its first frame
    first: usize,
    /// the index of its last frame
    last: usize,
    /// where it starts, in seconds from the start of the trimmed capture
    t0: f64,
    /// where it ends, in seconds from the start of the trimmed capture
    t1: f64,
    /// how long it lasts, in seconds
    duration_s: f64,
    /// its formants, read from its middle
    mean: Option<Formants>,
    /// its pitch, read from its middle
    f0: Option<f64>,
}

/// The trimmed capture, and what the trim took off it.
struct Trimmed {
    /// the samples that were kept
    samples: Vec<f32>,
    /// the silence taken off the front, in seconds
    lead_s: f64,
    /// the silence taken off the end, in seconds
    tail_s: f64,
    /// the long pauses inside the capture that were shortened, in seconds
    inner_s: f64,
    /// the level the voice has to be above to count as speech
    threshold: f64,
    /// whether there was any speech at all
    spoke: bool,
}

/// Which stretches matched which slots.
struct Alignment {
    /// the stretch of each slot, when it was matched
    matched_slot: Vec<Option<usize>>,
    /// the stretches that were left over
    leftovers: Vec<usize>,
}

/// The stress, read off the learner's own pitch.
struct Stress {
    /// whether the attempt's stress is off
    attempt: bool,
    /// the stress flag of each phone
    per_phone: std::collections::BTreeMap<usize, bool>,
}

/// The plan's formants for a phone: the first two, when it has them.
fn plan_formants(phone: &crate::target::PhonemeTarget) -> Option<Formants> {
    let f = &phone.targets.formants_hz;
    if f.len() < 2 {
        return None;
    }
    Some(Formants { f1: f[0], f2: f[1] })
}

/// The bytes of a capture as little-endian f32 samples.
fn samples_to_f32(bytes: &[u8]) -> Result<Vec<f32>, String> {
    if bytes.len() % 4 != 0 {
        return Err(format!(
            "the capture is {} bytes, which is not a whole number of f32 samples",
            bytes.len()
        ));
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

/// The bytes of little-endian f32 samples.
fn f32_to_bytes(samples: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 4);
    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

/// The level of a stretch of samples.
fn rms_of(samples: &[f32]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f64 = samples.iter().map(|s| (*s as f64) * (*s as f64)).sum();
    (sum / samples.len() as f64).sqrt()
}

/// The value below which this fraction of the values lies.
fn percentile(values: &[f64], fraction: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let at = ((sorted.len() as f64) * fraction).floor() as usize;
    sorted[at.min(sorted.len() - 1)]
}

/// The level of each frame of the signal.
fn frame_levels(samples: &[f32], hop: usize, window: usize) -> Vec<f64> {
    if samples.is_empty() {
        return Vec::new();
    }
    let count = if samples.len() >= window {
        (samples.len() - window) / hop + 1
    } else {
        1
    };
    (0..count)
        .map(|i| {
            let start = i * hop;
            let end = (start + window).min(samples.len());
            rms_of(&samples[start..end])
        })
        .collect()
}

/// Take the silence off the capture.
///
/// THE ENGINE OWNS THE TRIM: the browser and the app both used to cut the silence themselves, and
/// each of them cut it a different way, so the same recording measured differently in the two.
/// The silence is found here, once, and the trimmed audio is handed back so that the clip the
/// learner hears is exactly the audio that was measured.
fn trim(pcm: &[f32], sample_rate: u32) -> Trimmed {
    let sr = sample_rate as f64;
    let hop = ((TRIM_HOP_S * sr).round() as usize).max(1);
    let window = ((TRIM_WIN_S * sr).round() as usize).max(1);
    let pad = ((TRIM_PAD_S * sr).round() as usize).max(1);

    let levels = frame_levels(pcm, hop, window);
    if levels.is_empty() {
        return Trimmed {
            samples: Vec::new(),
            lead_s: 0.0,
            tail_s: 0.0,
            inner_s: 0.0,
            threshold: 0.0,
            spoke: false,
        };
    }
    let floor = percentile(&levels, 0.10);
    let threshold = (floor * 3.0).max(floor + 0.005);
    let speech: Vec<usize> = (0..levels.len())
        .filter(|i| levels[*i] >= threshold)
        .collect();
    let Some(&first) = speech.first() else {
        return Trimmed {
            samples: Vec::new(),
            lead_s: 0.0,
            tail_s: 0.0,
            inner_s: 0.0,
            threshold,
            spoke: false,
        };
    };
    let last = *speech.last().expect("the speech is not empty");

    // the runs of silence between the first and the last speech frame
    let mut silences: Vec<(usize, usize)> = Vec::new();
    let mut i = first + 1;
    while i <= last {
        if levels[i] < threshold {
            let start = i;
            while i <= last && levels[i] < threshold {
                i += 1;
            }
            silences.push((start, i - 1));
        } else {
            i += 1;
        }
    }

    let keep_start = first * hop;
    let speech_end = last * hop + window;
    let keep_end = (speech_end + pad).min(pcm.len());
    let lead_start = keep_start.saturating_sub(pad);

    let mut samples: Vec<f32> = Vec::new();
    let mut cursor = lead_start;
    let mut inner_s = 0.0;
    for (a, b) in silences {
        let silence_start = (a - 1) * hop + window;
        let silence_end = (b + 1) * hop;
        let length = silence_end.saturating_sub(silence_start);
        let kept = if length as f64 / sr > INNER_MAX_S {
            (INNER_KEEP_S * sr).round() as usize
        } else {
            length
        };
        inner_s += (length - kept.min(length)) as f64 / sr;
        if silence_start > cursor {
            samples.extend_from_slice(&pcm[cursor..silence_start.min(pcm.len())]);
        }
        samples.extend_from_slice(&pcm[silence_start..(silence_start + kept).min(pcm.len())]);
        cursor = silence_end;
    }
    if keep_end > cursor {
        samples.extend_from_slice(&pcm[cursor..keep_end]);
    }

    Trimmed {
        samples,
        lead_s: lead_start as f64 / sr,
        tail_s: (pcm.len() - keep_end) as f64 / sr,
        inner_s,
        threshold,
        spoke: true,
    }
}

/// The capture in the band the formants are read in: the same voice, band-limited and decimated
/// to a rate an LPC of order 12 can resolve F1 and F2 in.
///
/// THE FILTER IS THE ENGINE'S OWN: `chimera::airway::decimator::design_lowpass`, applied the way
/// upstream applies its own — centred on the sample it keeps, so the decimated signal stays in
/// step with the capture it came from.
fn formant_band(pcm: &[f32], sample_rate: u32) -> FormantBand {
    let factor = ((sample_rate as f64 / FORMANT_RATE as f64).round() as usize).max(1);
    if factor == 1 {
        return FormantBand {
            samples: pcm.iter().map(|s| *s as f64).collect(),
            rate: sample_rate as f64,
            factor: 1,
        };
    }
    let taps = factor * BAND_TAPS_PER_PHASE + 1;
    let h = design_lowpass(taps, BAND_CUTOFF / factor as f64, BAND_BETA);
    let half = (taps - 1) / 2;
    let mut samples = Vec::with_capacity(pcm.len() / factor);
    for k in 0..pcm.len() / factor {
        let centre = k * factor;
        let mut acc = 0.0;
        for (j, hj) in h.iter().enumerate() {
            let i = centre as isize + j as isize - half as isize;
            if i >= 0 && (i as usize) < pcm.len() {
                acc += hj * pcm[i as usize] as f64;
            }
        }
        samples.push(acc);
    }
    FormantBand {
        samples,
        rate: sample_rate as f64 / factor as f64,
        factor,
    }
}

/// The capture as the formant analysis reads it.
struct FormantBand {
    /// the decimated samples
    samples: Vec<f64>,
    /// the rate they are at
    rate: f64,
    /// how many capture samples one of them stands for
    factor: usize,
}

/// Measure the capture into frames: the level, the pitch and the formants of each.
fn measure_frames(pcm: &[f32], sample_rate: u32) -> Vec<Frame> {
    let sr = sample_rate as f64;
    let hop = ((FRAME_HOP_S * sr).round() as usize).max(1);
    let window = ((FRAME_WIN_S * sr).round() as usize).max(1);
    if pcm.is_empty() {
        return Vec::new();
    }
    let count = if pcm.len() >= window {
        (pcm.len() - window) / hop + 1
    } else {
        1
    };

    let mut frames: Vec<Frame> = Vec::with_capacity(count);
    let mut loudest = 0.0f64;
    for i in 0..count {
        let start = i * hop;
        let end = (start + window).min(pcm.len());
        let rms = rms_of(&pcm[start..end]);
        loudest = loudest.max(rms);
        frames.push(Frame {
            t: start as f64 / sr,
            rms,
            level: 0.0,
            f0: 0.0,
            f1: 0.0,
            f2: 0.0,
        });
    }

    let band = formant_band(pcm, sample_rate);
    let factor = band.factor as f64;

    for (i, frame) in frames.iter_mut().enumerate() {
        frame.level = if loudest > 0.0 {
            (frame.rms / loudest).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let start = i * hop;
        let end = (start + window).min(pcm.len());
        let buffer: Vec<f64> = pcm[start..end].iter().map(|s| *s as f64).collect();

        let pitch = yin_pitch(
            &buffer,
            sr,
            YinOpts {
                min_f0: Some(60.0),
                max_f0: Some(500.0),
                threshold: Some(0.15),
            },
        );
        frame.f0 = pitch.f0;
        if pitch.f0 <= 0.0 {
            continue;
        }

        // THE FORMANTS ARE LPC AT ORDER 12: the order the scoring contract asks for, so the
        // number here is the number the scoring service will use. They are read from the
        // decimated copy of the capture, because an order-12 LPC cannot resolve a vowel's F1 and
        // F2 in the band a wide capture carries.
        let from = ((start as f64 / factor).round() as usize).min(band.samples.len());
        let to = ((end as f64 / factor).round() as usize).min(band.samples.len());
        if to <= from {
            continue;
        }
        let formants = estimate_formants(
            &band.samples[from..to],
            band.rate,
            FormantOpts {
                order: Some(12),
                pre_emph: Some(0.97),
                max_bw: Some(600.0),
                min_freq: Some(90.0),
            },
        );
        let f1 = formants
            .iter()
            .find(|x| x.freq >= 150.0 && x.freq <= 1100.0)
            .map(|x| x.freq);
        let f2 = f1.and_then(|f1| {
            formants
                .iter()
                .find(|x| x.freq > f1 + 200.0 && x.freq < 3200.0)
                .map(|x| x.freq)
        });
        if let (Some(f1), Some(f2)) = (f1, f2) {
            frame.f1 = f1;
            frame.f2 = f2;
        }
    }
    frames
}

/// The stretches of voice in the capture: the runs of voiced frames.
fn voiced_stretches(frames: &[Frame], hop_s: f64) -> Vec<Stretch> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < frames.len() {
        if frames[i].f0 > 0.0 {
            let start = i;
            while i < frames.len() && frames[i].f0 > 0.0 {
                i += 1;
            }
            runs.push((start, i - 1));
        } else {
            i += 1;
        }
    }

    // A SHORT GAP IS STILL THE SAME STRETCH OF VOICE: the voice does not stop for a moment.
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (a, b) in runs {
        match merged.last_mut() {
            Some(last) if (a as f64 - last.1 as f64 - 1.0) * hop_s <= STRETCH_GAP_S => {
                last.1 = b;
            }
            _ => merged.push((a, b)),
        }
    }

    // A CLICK AND A COUGH ARE NOT A VOWEL: a stretch that is over too quickly is not read.
    merged
        .into_iter()
        .filter(|(a, b)| (b - a + 1) as f64 * hop_s >= MIN_STRETCH_S)
        .map(|(a, b)| {
            let (from, count) = middle_range(b - a + 1);
            let middle = &frames[a + from..a + from + count];
            let mut f1 = 0.0;
            let mut f2 = 0.0;
            let mut read = 0usize;
            for frame in middle {
                if frame.f1 > 0.0 && frame.f2 > 0.0 {
                    f1 += frame.f1;
                    f2 += frame.f2;
                    read += 1;
                }
            }
            let mean = if read > 0 {
                Some(Formants {
                    f1: f1 / read as f64,
                    f2: f2 / read as f64,
                })
            } else {
                None
            };
            let mut pitches: Vec<f64> = middle
                .iter()
                .filter(|frame| frame.f0 > 0.0)
                .map(|frame| frame.f0)
                .collect();
            pitches.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            let f0 = if pitches.is_empty() {
                None
            } else if pitches.len() % 2 == 1 {
                Some(pitches[pitches.len() / 2])
            } else {
                Some((pitches[pitches.len() / 2 - 1] + pitches[pitches.len() / 2]) / 2.0)
            };
            Stretch {
                first: a,
                last: b,
                t0: frames[a].t,
                t1: frames[b].t + hop_s,
                duration_s: (b - a + 1) as f64 * hop_s,
                mean,
                f0,
            }
        })
        .collect()
}

/// The middle of a run of frames: the part that is read, at its middle.
fn middle_range(len: usize) -> (usize, usize) {
    let from = ((len as f64) * (1.0 - READ_MIDDLE) / 2.0).floor() as usize;
    let count = ((len as f64) * READ_MIDDLE).round().max(1.0) as usize;
    let from = from.min(len.saturating_sub(1));
    let count = count.min(len - from);
    (from, count)
}

/// The distance between two points in the vowel space: the metric the vowel chart uses.
fn vowel_distance(measured: &Formants, target: &Formants) -> f64 {
    ((measured.f1 / target.f1).ln() * 2.2).hypot((measured.f2 / target.f2).ln())
}

/// The catalogue's vowels, as this body produces them: the per-preset tables blended by the
/// body's weights.
///
/// THE ARITHMETIC IS THE CHART'S: a formant is the weighted mean of the bodies' formants, over
/// the bodies that have one, normalised by their weights — the same arithmetic the vowel map
/// uses to place the reference vowels, so the chart and the reference cannot disagree.
fn blended_vowels(mix: BodyMix) -> Result<Vec<(String, Formants)>, String> {
    let table = crate::catalog::vowel_table()?;
    let mut out: Vec<(String, Formants)> = Vec::new();
    let mut ipas: BTreeSet<String> = BTreeSet::new();
    for (body, weight) in mix.weights() {
        if weight <= 0.0 {
            continue;
        }
        if let Some(bodies) = table.get(body.as_str()) {
            for ipa in bodies.keys() {
                ipas.insert(ipa.clone());
            }
        }
    }
    for ipa in ipas {
        let f1 = blend_formant(&mix, table, &ipa, 0);
        let f2 = blend_formant(&mix, table, &ipa, 1);
        if let (Some(f1), Some(f2)) = (f1, f2) {
            out.push((ipa, Formants { f1, f2 }));
        }
    }
    Ok(out)
}

/// The formant of one vowel, blended for a body.
fn blend_formant(
    mix: &BodyMix,
    table: &VowelTable,
    ipa: &str,
    index: usize,
) -> Option<f64> {
    let mut sum = 0.0;
    let mut weights = 0.0;
    for (body, weight) in mix.weights() {
        if weight <= 0.0 {
            continue;
        }
        let Some(bodies) = table.get(body.as_str()) else {
            continue;
        };
        let Some(vowel) = bodies.get(ipa) else {
            continue;
        };
        let Some(value) = vowel.formants.get(index) else {
            continue;
        };
        sum += weight * value;
        weights += weight;
    }
    if weights > 0.0 { Some(sum / weights) } else { None }
}

/// The nearest calibrated vowel to a measurement.
fn nearest_in_table(measured: &Formants, table: &[(String, Formants)]) -> Option<String> {
    table
        .iter()
        .min_by(|(_, a), (_, b)| {
            vowel_distance(measured, a)
                .partial_cmp(&vowel_distance(measured, b))
                .unwrap_or(Ordering::Equal)
        })
        .map(|(ipa, _)| ipa.clone())
}

/// The calibrated vowel nearer to a measurement than the target is, when there is one.
fn nearest_other(
    measured: &Formants,
    target_ipa: &str,
    target: &Formants,
    table: &[(String, Formants)],
) -> Option<String> {
    let target_distance = vowel_distance(measured, target);
    let mut best: Option<(String, f64)> = None;
    for (ipa, vowel) in table {
        if ipa == target_ipa {
            continue;
        }
        let distance = vowel_distance(measured, vowel);
        if best.as_ref().is_none_or(|(_, b)| distance < *b) {
            best = Some((ipa.clone(), distance));
        }
    }
    match best {
        Some((ipa, distance)) if distance < target_distance => Some(ipa),
        _ => None,
    }
}

/// Line the stretches up with the plan's vowels.
///
/// THE ALIGNMENT IS MONOTONIC: the learner says the vowels in the order the plan has them, so the
/// stretches and the slots are lined up in one pass — a match costs the distance between the two,
/// and leaving either of them out costs a fixed price.
fn align(stretches: &[Stretch], slots: &[Slot]) -> Alignment {
    let n = stretches.len();
    let m = slots.len();
    let cost = |i: usize, j: usize| -> f64 {
        let (Some(mean), Some(target)) = (stretches[i].mean, slots[j].target) else {
            return f64::INFINITY;
        };
        vowel_distance(&mean, &target)
    };

    let mut table = vec![vec![f64::INFINITY; m + 1]; n + 1];
    table[0][0] = 0.0;
    for i in 1..=n {
        table[i][0] = i as f64 * GAP_COST;
    }
    for j in 1..=m {
        table[0][j] = j as f64 * GAP_COST;
    }
    for i in 1..=n {
        for j in 1..=m {
            let best = (table[i - 1][j - 1] + cost(i - 1, j - 1))
                .min(table[i - 1][j] + GAP_COST)
                .min(table[i][j - 1] + GAP_COST);
            table[i][j] = best;
        }
    }

    let mut matched_slot = vec![None; m];
    let mut leftovers: Vec<usize> = Vec::new();
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && table[i][j] == table[i - 1][j - 1] + cost(i - 1, j - 1) {
            matched_slot[j - 1] = Some(i - 1);
            i -= 1;
            j -= 1;
            continue;
        }
        if i > 0 && table[i][j] == table[i - 1][j] + GAP_COST {
            leftovers.push(i - 1);
            i -= 1;
            continue;
        }
        if j > 0 && table[i][j] == table[i][j - 1] + GAP_COST {
            j -= 1;
            continue;
        }
        break;
    }
    leftovers.reverse();
    leftovers.sort_unstable();

    Alignment {
        matched_slot,
        leftovers,
    }
}

/// The index of a slot among the slots.
fn slot_index_of(slot: &Slot, slots: &[Slot]) -> usize {
    slots
        .iter()
        .position(|s| s.phone == slot.phone)
        .expect("the slot is one of the slots")
}

/// Measure every phone of the plan against the learner.
fn measure_phones(
    spec: &TargetSpec,
    slots: &[Slot],
    stretches: &[Stretch],
    alignment: &Alignment,
    table: &[(String, Formants)],
) -> Vec<PhoneMeasure> {
    let matched_vowels: Vec<usize> = slots
        .iter()
        .enumerate()
        .filter(|(_, slot)| alignment.matched_slot[slot_index_of(slot, slots)].is_some())
        .map(|(_, slot)| slot.phone)
        .collect();

    let mut phones: Vec<PhoneMeasure> = Vec::with_capacity(spec.phonemes.len());

    for (index, phone) in spec.phonemes.iter().enumerate() {
        if phone.kind == "vowel" {
            let slot = slots
                .iter()
                .find(|s| s.phone == index)
                .expect("the phone is one of the slots");
            let j = slot_index_of(slot, slots);
            let Some(stretch_index) = alignment.matched_slot[j] else {
                phones.push(unmeasured_phone(index, phone));
                continue;
            };
            let stretch = &stretches[stretch_index];
            let measured = stretch.mean.expect("a matched stretch has formants");
            let target = slot.target.expect("a matched slot has a target");
            let distance = vowel_distance(&measured, &target);
            let percent = (100.0 * (-distance).exp()).round().clamp(0.0, 100.0);
            let other = nearest_other(&measured, &slot.ipa, &target, table);
            let ratio = if slot.target_duration_s > 0.0 {
                Some(stretch.duration_s / slot.target_duration_s)
            } else {
                None
            };
            phones.push(PhoneMeasure {
                index,
                ipa: phone.ipa.clone(),
                kind: phone.kind.clone(),
                measured: Some(measured),
                target: Some(target),
                match_percent: Some(percent),
                off: other.is_some(),
                closest_other: other,
                duration_s: Some(stretch.duration_s),
                t0: Some(stretch.t0),
                t1: Some(stretch.t1),
                target_duration_s: Some(slot.target_duration_s),
                duration_ratio: ratio,
                f0: stretch.f0,
                duration_off: ratio.is_some_and(|r| (r - 1.0).abs() > VOWEL_DURATION_TOLERANCE),
                stress_off: false,
            });
            continue;
        }

        // A CONSONANT HAS NO FORMANTS TO MEASURE: its slot is the gap between the vowels around
        // it, so what the learner did with it is how long that gap was.
        let before = matched_vowels.iter().rev().find(|v| **v < index);
        let after = matched_vowels.iter().find(|v| **v > index);
        let span = before.zip(after).and_then(|(p, n)| {
            let ps = slots.iter().find(|s| s.phone == *p).unwrap();
            let ns = slots.iter().find(|s| s.phone == *n).unwrap();
            let ps = alignment.matched_slot[slot_index_of(ps, slots)]?;
            let ns = alignment.matched_slot[slot_index_of(ns, slots)]?;
            let (start, end) = (stretches[ps].t1, stretches[ns].t0);
            if end <= start {
                return None;
            }
            Some((start, end))
        });
        let target_duration = phone.t1 - phone.t0;
        let ratio = span
            .filter(|(_, end)| *end > 0.0)
            .map(|(start, end)| (end - start) / target_duration);
        phones.push(PhoneMeasure {
            index,
            ipa: phone.ipa.clone(),
            kind: phone.kind.clone(),
            measured: None,
            target: None,
            match_percent: None,
            off: false,
            closest_other: None,
            duration_s: span.map(|(start, end)| end - start),
            t0: span.map(|(start, _)| start),
            t1: span.map(|(_, end)| end),
            target_duration_s: Some(target_duration),
            duration_ratio: ratio,
            f0: None,
            duration_off: ratio.is_some_and(|r| (r - 1.0).abs() > CONSONANT_DURATION_TOLERANCE),
            stress_off: false,
        });
    }

    phones
}

/// A phone the learner did not make.
fn unmeasured_phone(index: usize, phone: &crate::target::PhonemeTarget) -> PhoneMeasure {
    PhoneMeasure {
        index,
        ipa: phone.ipa.clone(),
        kind: phone.kind.clone(),
        measured: None,
        target: None,
        match_percent: None,
        off: false,
        closest_other: None,
        duration_s: None,
        t0: None,
        t1: None,
        target_duration_s: None,
        duration_ratio: None,
        f0: None,
        duration_off: false,
        stress_off: false,
    }
}

/// The stress, read off the learner's own pitch.
///
/// THE STRESSED VOWEL HAS TO BE CLEARLY ABOVE THE OTHERS: the plan says which vowel carries the
/// primary stress, and the learner's own pitch over the unstressed vowels is the reference it is
/// compared against — the learner's own voice, never a native speaker's.
fn stress_of(
    slots: &[Slot],
    stretches: &[Stretch],
    alignment: &Alignment,
) -> Stress {
    let unstressed: Vec<f64> = slots
        .iter()
        .enumerate()
        .filter(|(_, slot)| slot.stress != Some(1))
        .filter_map(|(j, _)| alignment.matched_slot[j])
        .filter_map(|i| stretches[i].f0)
        .collect();
    let mean = if unstressed.is_empty() {
        None
    } else {
        Some(unstressed.iter().sum::<f64>() / unstressed.len() as f64)
    };

    let mut per_phone = std::collections::BTreeMap::new();
    let mut attempt = false;
    for (j, slot) in slots.iter().enumerate() {
        if slot.stress != Some(1) {
            continue;
        }
        let pitch = alignment.matched_slot[j].and_then(|i| stretches[i].f0);
        let off = match (pitch, mean) {
            (None, _) => true,
            (Some(_pitch), None) => false,
            (Some(pitch), Some(mean)) => pitch < STRESS_RATIO * mean,
        };
        per_phone.insert(slot.phone, off);
        attempt = off;
    }
    Stress { attempt, per_phone }
}

/// The sounds the learner made that the target does not have.
fn extras_of(
    spec: &TargetSpec,
    slots: &[Slot],
    stretches: &[Stretch],
    alignment: &Alignment,
    table: &[(String, Formants)],
    frames: &[Frame],
    trimmed: &Trimmed,
) -> Vec<ExtraSound> {
    let mut extras: Vec<ExtraSound> = Vec::new();
    for index in &alignment.leftovers {
        let stretch = &stretches[*index];
        extras.push(ExtraSound {
            t0: stretch.t0,
            t1: stretch.t1,
            kind: "vowel".to_string(),
            nearest: stretch.mean.as_ref().and_then(|m| nearest_in_table(m, table)),
        });
    }

    // THE SOUND REGIONS: the runs of frames that carry energy. A region that belongs to a
    // stretch of voice is that stretch's; a region inside a consonant's slot is the consonant's;
    // anything else is a sound the target does not have.
    let mut regions: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < frames.len() {
        if frames[i].rms >= trimmed.threshold {
            let start = i;
            while i < frames.len() && frames[i].rms >= trimmed.threshold {
                i += 1;
            }
            regions.push((start, i - 1));
        } else {
            i += 1;
        }
    }
    for (start, end) in regions {
        let covered_by_stretch = stretches
            .iter()
            .any(|s| s.first <= end && start <= s.last);
        if covered_by_stretch {
            continue;
        }
        let covered_by_consonant = consonant_spans(spec, slots, stretches, alignment)
            .iter()
            .any(|(t0, t1)| frames[start].t >= *t0 && frames[end].t <= *t1);
        if covered_by_consonant {
            continue;
        }
        extras.push(ExtraSound {
            t0: frames[start].t,
            t1: frames[end].t + FRAME_HOP_S,
            kind: "consonant".to_string(),
            nearest: None,
        });
    }
    extras.sort_by(|a, b| a.t0.partial_cmp(&b.t0).unwrap_or(Ordering::Equal));
    extras
}

/// The spans of the consonants: the gaps between the vowels around them.
fn consonant_spans(
    spec: &TargetSpec,
    slots: &[Slot],
    stretches: &[Stretch],
    alignment: &Alignment,
) -> Vec<(f64, f64)> {
    let mut spans = Vec::new();
    for (index, phone) in spec.phonemes.iter().enumerate() {
        if phone.kind == "vowel" {
            continue;
        }
        let previous = (0..index).rev().find(|i| spec.phonemes[*i].kind == "vowel");
        let next = ((index + 1)..spec.phonemes.len())
            .find(|i| spec.phonemes[*i].kind == "vowel");
        let Some((previous, next)) = previous.zip(next) else {
            continue;
        };
        let Some(ps) = slots.iter().find(|s| s.phone == previous) else {
            continue;
        };
        let Some(ns) = slots.iter().find(|s| s.phone == next) else {
            continue;
        };
        let Some(ps) = alignment.matched_slot[slot_index_of(ps, slots)] else {
            continue;
        };
        let Some(ns) = alignment.matched_slot[slot_index_of(ns, slots)] else {
            continue;
        };
        spans.push((stretches[ps].t1, stretches[ns].t0));
    }
    spans
}

/// What the learner said, read against the target.
///
/// THE READING IS ALIGNED, NOT RECOGNISED: the plan's phone sequence is known, so each phone is
/// read as what the alignment put there — the target's own symbol when the learner made it, the
/// symbol of the vowel they made instead when they made another one, and the empty set when they
/// did not make it at all.
fn heard_ipa(
    spec: &TargetSpec,
    slots: &[Slot],
    stretches: &[Stretch],
    alignment: &Alignment,
    table: &[(String, Formants)],
    extras: &[ExtraSound],
    frames: &[Frame],
    trimmed: &Trimmed,
) -> String {
    // The symbols of the plan's phones, in the plan's order.
    let mut symbols: Vec<String> = Vec::with_capacity(spec.phonemes.len());
    let mut anchors: Vec<f64> = Vec::with_capacity(spec.phonemes.len());
    for (index, phone) in spec.phonemes.iter().enumerate() {
        if phone.kind == "vowel" {
            let slot = slots
                .iter()
                .find(|s| s.phone == index)
                .expect("the phone is one of the slots");
            let j = slot_index_of(slot, slots);
            match alignment.matched_slot[j] {
                Some(stretch_index) => {
                    let stretch = &stretches[stretch_index];
                    let measured = stretch.mean.expect("a matched stretch has formants");
                    let target = slot.target.expect("a matched slot has a target");
                    let symbol = match nearest_other(&measured, &slot.ipa, &target, table) {
                        Some(other) => other,
                        None => slot.ipa.clone(),
                    };
                    symbols.push(symbol);
                    anchors.push(stretch.t0);
                }
                None => {
                    symbols.push(MISSING_SYMBOL.to_string());
                    anchors.push(f64::NAN);
                }
            }
            continue;
        }
        // A CONSONANT WITH NO ENERGY IN ITS SPAN WAS NOT MADE.
        let span = consonant_span_of(spec, slots, stretches, alignment, index);
        let silent = match span {
            Some((t0, t1)) => !frames
                .iter()
                .any(|f| f.t >= t0 && f.t <= t1 && f.rms >= trimmed.threshold),
            None => false,
        };
        symbols.push(if silent {
            MISSING_SYMBOL.to_string()
        } else {
            phone.ipa.clone()
        });
        anchors.push(span.map(|(t0, _)| t0).unwrap_or(f64::NAN));
    }

    // The anchors of the plan's phones, filled in and made to run forwards, so the extras can be
    // put where they fell.
    let mut anchor = 0.0f64;
    for value in anchors.iter_mut() {
        if value.is_nan() {
            *value = anchor;
        }
        anchor = anchor.max(*value);
        *value = anchor;
    }

    // The stress mark goes where the plan puts it.
    let mut marks: Vec<bool> = Vec::with_capacity(spec.phonemes.len());
    let mut after_stressed_vowel = false;
    for phone in &spec.phonemes {
        let stressed = phone.stress == Some(1);
        marks.push(stressed && !after_stressed_vowel);
        after_stressed_vowel = stressed && phone.kind == "vowel";
    }

    // The tokens: the plan's phones, and the extras where they fell.
    let mut tokens: Vec<(f64, usize, String)> = Vec::new();
    for index in 0..spec.phonemes.len() {
        let text = if marks[index] {
            format!("ˈ{}", symbols[index])
        } else {
            symbols[index].clone()
        };
        tokens.push((anchors[index], index, text));
    }
    let vowel_extras: Vec<&ExtraSound> = extras
        .iter()
        .filter(|e| e.kind == "vowel")
        .collect();
    for extra in vowel_extras {
        let symbol = extra.nearest.clone().unwrap_or_else(|| MISSING_SYMBOL.to_string());
        let text = format!("({symbol})");
        let mut at = tokens.len();
        for (i, (anchor, _, _)) in tokens.iter().enumerate() {
            if *anchor >= extra.t0 {
                at = i;
                break;
            }
        }
        tokens.insert(at, (extra.t0, usize::MAX, text));
    }

    tokens
        .iter()
        .map(|(_, _, text)| text.clone())
        .collect::<Vec<String>>()
        .join("")
}

/// The span of one consonant: the gap between the vowels around it.
fn consonant_span_of(
    spec: &TargetSpec,
    slots: &[Slot],
    stretches: &[Stretch],
    alignment: &Alignment,
    index: usize,
) -> Option<(f64, f64)> {
    let previous = (0..index).rev().find(|i| spec.phonemes[*i].kind == "vowel")?;
    let next = ((index + 1)..spec.phonemes.len())
        .find(|i| spec.phonemes[*i].kind == "vowel")?;
    let ps = slots.iter().find(|s| s.phone == previous)?;
    let ns = slots.iter().find(|s| s.phone == next)?;
    let ps = alignment.matched_slot[slot_index_of(ps, slots)]?;
    let ns = alignment.matched_slot[slot_index_of(ns, slots)]?;
    Some((stretches[ps].t1, stretches[ns].t0))
}

/// The capture's envelope, for drawing.
fn peaks(pcm: &[f32], sample_rate: u32) -> Vec<f32> {
    if pcm.is_empty() {
        return Vec::new();
    }
    let sr = sample_rate as f64;
    let count = if pcm.len() >= PEAK_BUCKETS {
        PEAK_BUCKETS
    } else {
        let by_time = ((pcm.len() as f64 / sr) / PEAK_BUCKET_S).ceil() as usize;
        by_time.max(1)
    }
    .min(pcm.len());
    (0..count)
        .map(|i| {
            let start = (i as u64 * pcm.len() as u64 / count as u64) as usize;
            let end = (((i + 1) as u64 * pcm.len() as u64) / count as u64) as usize;
            pcm[start..end.max(start + 1)]
                .iter()
                .fold(0f32, |m, s| m.max(s.abs()))
        })
        .collect()
}

/// A measurement of nothing: the capture held no voice, or the word has no vowel to measure.
fn empty_measurement(
    sample_rate: u32,
    spec: &TargetSpec,
    target_ipa: &str,
    reason: &str,
) -> AttemptMeasurement {
    let phones = spec
        .phonemes
        .iter()
        .enumerate()
        .map(|(index, phone)| {
            if phone.kind == "vowel" {
                unmeasured_phone(index, phone)
            } else {
                PhoneMeasure {
                    index,
                    ipa: phone.ipa.clone(),
                    kind: phone.kind.clone(),
                    measured: None,
                    target: None,
                    match_percent: None,
                    off: false,
                    closest_other: None,
                    duration_s: None,
                    t0: None,
                    t1: None,
                    target_duration_s: Some(phone.t1 - phone.t0),
                    duration_ratio: None,
                    f0: None,
                    duration_off: false,
                    stress_off: false,
                }
            }
        })
        .collect();
    let missing: Vec<usize> = spec
        .phonemes
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == "vowel")
        .map(|(index, _)| index)
        .collect();

    AttemptMeasurement {
        sample_rate,
        duration_s: 0.0,
        samples: String::new(),
        trimmed_lead_s: 0.0,
        trimmed_tail_s: 0.0,
        trimmed_inner_s: 0.0,
        frames: Vec::new(),
        peaks: Vec::new(),
        phones,
        target_ipa: target_ipa.to_string(),
        heard_ipa: target_ipa.to_string(),
        extras: Vec::new(),
        missing,
        stress_off: false,
        reason: Some(reason.to_string()),
    }
}



#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::target::{PhonemeTarget, PhonemeTargets};

    /// The rate the synthetic captures are at.
    const SR: u32 = 16_000;

    /// The body the synthetic captures are measured against.
    const BODY: BodyMix = BodyMix::MALE;

    /// The pitch of the stressed vowel of the capture, in Hz.
    const STRESSED_F0: f64 = 260.0;

    /// The pitch of the unstressed vowel of the capture, in Hz.
    const UNSTRESSED_F0: f64 = 200.0;

    /// The calibrated formants of a vowel, as this body produces them.
    fn blended(ipa: &str) -> Vec<f64> {
        blended_vowels(BODY)
            .expect("the vowel table")
            .into_iter()
            .find(|(symbol, _)| symbol == ipa)
            .map(|(_, f)| vec![f.f1, f.f2])
            .unwrap_or_else(|| panic!("the body knows the vowel {ipa}"))
    }

    /// A vowel of the plan.
    fn vowel_phone(ipa: &str, t0: f64, t1: f64, stress: Option<u8>) -> PhonemeTarget {
        PhonemeTarget {
            ipa: ipa.to_string(),
            t0,
            t1,
            stress,
            kind: "vowel".to_string(),
            targets: PhonemeTargets {
                dominant: Vec::new(),
                area_cm2: None,
                formants_hz: blended(ipa),
                artic: BTreeMap::new(),
            },
            duration_target_s: None,
        }
    }

    /// A plan of two vowels: a front one and a lax one, so the two are far apart in the vowel
    /// space and cannot be mistaken for one another.
    fn two_vowel_spec(rate: u32, first: f64, second: f64) -> TargetSpec {
        TargetSpec {
            version: 1,
            word: "ae".to_string(),
            body: BODY,
            focus: None,
            sample_rate: rate,
            total_duration_s: 1.0,
            phonemes: vec![
                vowel_phone("æ", 0.05, 0.05 + first, Some(1)),
                vowel_phone("ɪ", 0.05 + first, 0.05 + first + second, Some(0)),
            ],
        }
    }

    /// Silence.
    fn silence(rate: u32, seconds: f64) -> Vec<f32> {
        vec![0.0; (seconds * rate as f64).round() as usize]
    }

    /// A synthetic vowel: a pulse train through two resonators, one at F1 and one at F2.
    ///
    /// IT IS BUILT BY HAND, FROM THE FORMANTS: two resonators are the simplest thing that makes
    /// a spectrum with two peaks in it, so the capture carries the formants the plan asks for.
    /// The pulse train is a harmonic tone whose harmonics fall away at 6 dB an octave, and the
    /// resonators are what put the two peaks into it.
    fn vowel(rate: u32, f1: f64, f2: f64, f0: f64, seconds: f64) -> Vec<f32> {
        let n = (seconds * rate as f64).round() as usize;
        let sr = rate as f64;
        let period = (sr / f0).round().max(1.0) as usize;
        let bands = [(f1, 70.0, 1.0), (f2, 110.0, 0.8)];
        let mut states = [[0.0f64; 2]; 2];
        let mut out: Vec<f64> = Vec::with_capacity(n);
        for i in 0..n {
            let excitation = if i % period == 0 { 1.0 } else { 0.0 };
            let mut value = 0.0;
            for (k, (freq, bandwidth, gain)) in bands.iter().enumerate() {
                let r = (-std::f64::consts::PI * bandwidth / sr).exp();
                let theta = 2.0 * std::f64::consts::PI * freq / sr;
                let b = 2.0 * r * theta.cos();
                let c = -r * r;
                let y = excitation + b * states[k][0] + c * states[k][1];
                states[k][1] = states[k][0];
                states[k][0] = y;
                value += gain * y;
            }
            out.push(value);
        }
        let peak = out.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-9);
        out.iter().map(|v| (v / peak * 0.5) as f32).collect()
    }

    /// The bytes of a capture, the way the client hands it over.
    fn bytes(samples: &[f32]) -> Vec<u8> {
        f32_to_bytes(samples)
    }

    /// The synthetic capture: a silence, a vowel, a silence, another vowel, a silence.
    fn capture(rate: u32, first: f64, gap: f64, second: f64) -> Vec<f32> {
        let low = blended("æ");
        let high = blended("ɪ");
        let mut samples = silence(rate, 0.2);
        samples.extend(vowel(rate, low[0], low[1], STRESSED_F0, first));
        samples.extend(silence(rate, gap));
        samples.extend(vowel(rate, high[0], high[1], UNSTRESSED_F0, second));
        samples.extend(silence(rate, 0.25));
        samples
    }

    #[test]
    fn base64_round_trips() {
        for bytes in [
            vec![],
            vec![0u8],
            vec![1u8, 2],
            vec![1u8, 2, 3],
            vec![1u8, 2, 3, 4],
            (0..=255u8).collect::<Vec<u8>>(),
        ] {
            let text = encode_base64(&bytes);
            assert_eq!(
                decode_base64(&text).expect("the text decodes"),
                bytes,
                "the round trip must give the bytes back"
            );
        }

        // the padding is optional on the way in
        let padded = encode_base64(&[1, 2, 3, 4]);
        assert!(padded.ends_with('='), "the encoder pads: {padded}");
        assert_eq!(
            decode_base64(padded.trim_end_matches('=')).expect("the text decodes"),
            vec![1, 2, 3, 4]
        );

        assert!(
            decode_base64("not base64!").is_err(),
            "text that is not base64 is an error"
        );
    }

    #[test]
    fn the_silence_around_the_capture_is_trimmed() {
        let spec = two_vowel_spec(SR, 0.3, 0.3);
        let samples = capture(SR, 0.3, 0.2, 0.3);
        let m = measure_samples(&bytes(&samples), SR, &spec).expect("a measurement");

        // the capture is 1.25 s: a fifth of a second of silence at the front, a quarter at the
        // back, and the pad of 40 ms that is kept around the voice
        assert!(
            (m.trimmed_lead_s - 0.15).abs() <= 0.03,
            "the lead silence must be trimmed: {}",
            m.trimmed_lead_s
        );
        assert!(
            (m.trimmed_tail_s - 0.20).abs() <= 0.03,
            "the tail silence must be trimmed: {}",
            m.trimmed_tail_s
        );
        assert_eq!(m.trimmed_inner_s, 0.0, "no long pause was shortened");
        assert!(
            (m.duration_s - 0.90).abs() <= 0.06,
            "what is left is the voice and the silence around it: {}",
            m.duration_s
        );

        // the clip the learner hears back is exactly the audio that was measured
        let trimmed = decode_base64(&m.samples).expect("the samples decode");
        assert_eq!(
            trimmed.len(),
            ((m.duration_s * SR as f64).round() as usize) * 4,
            "the samples are the trimmed capture, as little-endian f32"
        );
        assert!(!trimmed.is_empty(), "the trimmed capture is not empty");
        assert!(
            trimmed.len() % 4 == 0,
            "the samples are a whole number of f32 samples"
        );
    }

    #[test]
    fn the_two_vowels_are_matched_to_the_two_slots() {
        let spec = two_vowel_spec(SR, 0.3, 0.3);
        let samples = capture(SR, 0.3, 0.2, 0.3);
        let m = measure_samples(&bytes(&samples), SR, &spec).expect("a measurement");

        assert_eq!(m.phones.len(), 2, "the plan has two phones");
        assert!(m.missing.is_empty(), "both vowels were made: {:?}", m.missing);
        assert!(m.reason.is_none(), "the attempt was measured: {:?}", m.reason);

        for (phone, ipa) in m.phones.iter().zip(["æ", "ɪ"]) {
            assert_eq!(phone.ipa, ipa, "the phone keeps its IPA");
            assert_eq!(phone.kind, "vowel");
            assert!(!phone.off, "the learner made the vowel itself: {phone:?}");
            assert!(phone.closest_other.is_none());
            let measured = phone.measured.expect("the vowel was measured");
            let target = phone.target.expect("the plan has a target");
            assert!(
                (measured.f1 - target.f1).abs() < target.f1 * 0.15,
                "F1 of {ipa} must be near the target's: {measured:?} against {target:?}"
            );
            assert!(
                (measured.f2 - target.f2).abs() < target.f2 * 0.15,
                "F2 of {ipa} must be near the target's: {measured:?} against {target:?}"
            );
            assert!(
                phone.match_percent.expect("the match is scored") > 80.0,
                "the vowel is close to its target: {phone:?}"
            );
            assert!(
                (phone.duration_s.expect("the vowel has a duration") - 0.3).abs() <= 0.05,
                "the vowel lasts as long as the plan says: {phone:?}"
            );
            assert!(
                (phone.duration_ratio.expect("the ratio") - 1.0).abs() <= 0.35,
                "the duration is not off: {phone:?}"
            );
            assert!(!phone.duration_off, "the duration is not off: {phone:?}");
        }

        // the two vowels are in the right order along the capture
        assert!(
            m.phones[0].t0.expect("the first vowel") < m.phones[1].t0.expect("the second vowel"),
            "the first vowel comes first"
        );
        assert!(
            m.phones[0].t1.expect("the first vowel") <= m.phones[1].t0.expect("the second vowel"),
            "the first vowel ends before the second one starts"
        );
    }

    #[test]
    fn a_capture_at_the_rate_a_microphone_hands_over_is_measured() {
        // THE BUG THIS LOCKS DOWN: at the rate a browser's microphone hands over, the order-12 LPC
        // cannot resolve a vowel's F1 and F2 in the band it is given, so every frame came back
        // without a formant, every vowel was reported as "not said", and the learner overlay had
        // nothing to draw.
        let rate = 48_000;
        let spec = two_vowel_spec(rate, 0.3, 0.3);
        let samples = capture(rate, 0.3, 0.2, 0.3);
        let m = measure_samples(&bytes(&samples), rate, &spec).expect("a measurement");

        assert!(m.missing.is_empty(), "both vowels were made: {:?}", m.missing);
        assert!(m.reason.is_none(), "the attempt was measured: {:?}", m.reason);

        for (phone, ipa) in m.phones.iter().zip(["æ", "ɪ"]) {
            assert!(!phone.off, "the learner made the vowel itself: {phone:?}");
            let measured = phone.measured.expect("the vowel was measured");
            let target = phone.target.expect("the plan has a target");
            assert!(
                (measured.f1 - target.f1).abs() < target.f1 * 0.15,
                "F1 of {ipa} must be near the target's: {measured:?} against {target:?}"
            );
            assert!(
                (measured.f2 - target.f2).abs() < target.f2 * 0.15,
                "F2 of {ipa} must be near the target's: {measured:?} against {target:?}"
            );
            assert!(
                phone.match_percent.expect("the match is scored") > 80.0,
                "the vowel is close to its target: {phone:?}"
            );
        }
    }

    #[test]
    fn a_vowel_held_too_long_is_off() {
        let spec = two_vowel_spec(SR, 0.3, 0.3);
        let samples = capture(SR, 0.3, 0.2, 0.6);
        let m = measure_samples(&bytes(&samples), SR, &spec).expect("a measurement");

        let held = &m.phones[1];
        assert!(!held.off, "the vowel itself is the right one: {held:?}");
        let ratio = held.duration_ratio.expect("the ratio");
        assert!(ratio > 1.5, "the vowel was held too long: {ratio}");
        assert!(held.duration_off, "the duration is off: {held:?}");
        assert!(
            held.duration_s.expect("the duration") > 0.5,
            "the vowel really was longer: {held:?}"
        );
        assert!(
            !m.phones[0].duration_off,
            "the vowel that was not stretched is not off: {:?}",
            m.phones[0]
        );
    }

    #[test]
    fn the_heard_ipa_is_the_plans_own() {
        let spec = two_vowel_spec(SR, 0.3, 0.3);
        let samples = capture(SR, 0.3, 0.2, 0.3);
        let m = measure_samples(&bytes(&samples), SR, &spec).expect("a measurement");

        assert_eq!(
            m.heard_ipa,
            stress_marked_ipa(&spec),
            "a clean attempt reads as the target itself"
        );
        assert_eq!(m.target_ipa, stress_marked_ipa(&spec));
        assert!(
            m.extras.is_empty(),
            "the learner made nothing extra: {:?}",
            m.extras
        );
        assert!(!m.stress_off, "the stress is where the plan says it is");
        assert!(!m.phones[0].stress_off, "the stressed phone is not off");
        assert!(!m.phones[1].stress_off, "the unstressed phone is not off");
    }

    #[test]
    fn an_extra_vowel_is_an_extra() {
        let spec = two_vowel_spec(SR, 0.3, 0.3);
        let low = blended("æ");
        let high = blended("ɪ");
        let extra = blended("ʌ");
        let mut samples = silence(SR, 0.2);
        samples.extend(vowel(SR, low[0], low[1], STRESSED_F0, 0.3));
        samples.extend(silence(SR, 0.2));
        samples.extend(vowel(SR, high[0], high[1], UNSTRESSED_F0, 0.3));
        samples.extend(silence(SR, 0.2));
        samples.extend(vowel(SR, extra[0], extra[1], 230.0, 0.3));
        samples.extend(silence(SR, 0.25));

        let m = measure_samples(&bytes(&samples), SR, &spec).expect("a measurement");

        let vowels: Vec<&ExtraSound> = m.extras.iter().filter(|e| e.kind == "vowel").collect();
        assert_eq!(vowels.len(), 1, "the third vowel is an extra: {:?}", m.extras);
        assert!(
            vowels[0].nearest.is_some(),
            "the extra sound names the vowel it is nearest to: {:?}",
            m.extras
        );
        assert!(
            vowels[0].t0 > m.phones[1].t1.expect("the second vowel"),
            "the extra comes after the two vowels: {:?}",
            m.extras
        );

        assert!(
            m.heard_ipa.contains('(') && m.heard_ipa.contains(')'),
            "the extra vowel is in the reading: {}",
            m.heard_ipa
        );
        assert!(
            m.heard_ipa.starts_with(&stress_marked_ipa(&spec)),
            "the target's own reading is still there: {}",
            m.heard_ipa
        );
    }

    #[test]
    fn a_silent_capture_says_that_no_voice_was_heard() {
        let spec = two_vowel_spec(SR, 0.3, 0.3);
        let samples = silence(SR, 1.0);
        let m = measure_samples(&bytes(&samples), SR, &spec).expect("a measurement");

        assert_eq!(m.reason.as_deref(), Some("No voice was heard."));
        assert!(m.frames.is_empty(), "there is nothing to show");
        assert!(m.peaks.is_empty(), "there is nothing to draw");
        assert_eq!(m.heard_ipa, stress_marked_ipa(&spec));
        assert_eq!(m.missing, vec![0, 1], "neither vowel was made");
        for phone in &m.phones {
            assert!(phone.measured.is_none(), "the phone was not measured");
            assert!(phone.match_percent.is_none());
            assert!(!phone.off);
        }
    }
}
