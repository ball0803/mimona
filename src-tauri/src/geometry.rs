//! The vocal-tract geometry and the transfer function the frontend draws.
//!
//! The kept visual components — the tube, the 3D head, the vowel map, the spectrum — need the
//! same numbers the WASM engine used to return: the tract's node counts for a body, the frame
//! of an articulation, the constriction areas, and the vocal-tract transfer function with its
//! formant peaks. This module serves them over Tauri instead, out of the same Rust engine that
//! renders the audio, so the picture and the sound cannot disagree ([[lat.md/adr/0006]]).
//!
//! The semantics are the WASM engine's, exactly: the same oversampling, the same node counts,
//! the same 360 log-spaced frequencies from 60 Hz to 8 kHz, the same injection point and cut,
//! and the same peak finding. The JSON is camelCase, which is what the TypeScript types declare.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use chimera::airway::frequency::{find_peaks, transfer_function};
use chimera::anatomy::human::{BodyMix, HumanArtic, HumanBody, HumanFrame};
use chimera::math;
use chimera::voice::human_airway::HumanAirway;
use serde::Serialize;

/// How many frequencies the transfer function is sampled at.
pub const TRANSFER_POINTS: usize = 360;

/// The lowest frequency the transfer function samples (Hz).
pub const TRANSFER_MIN_HZ: f64 = 60.0;

/// The highest frequency the transfer function samples (Hz).
pub const TRANSFER_MAX_HZ: f64 = 8000.0;

/// The lowest frequency a formant peak may sit at (Hz).
pub const FORMANT_MIN_HZ: f64 = 150.0;

/// The lowest sample rate a model may be built at (Hz).
const MIN_SAMPLE_RATE: f64 = 1_000.0;

/// The highest sample rate a model may be built at (Hz).
const MAX_SAMPLE_RATE: f64 = 384_000.0;

/// A tube's branches in the airway network.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Branches {
    /// the network index of the tube's first internal branch
    pub base: usize,
    /// how many internal branches the tube has
    pub n: usize,
}

/// The identity of one airway model: the numbers the frontend needs to draw the tract.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AirwayModelInfo {
    /// the model's id, for the commands that use it
    pub model: u64,
    /// the body's dimensions, as the engine built them
    pub body: HumanBody,
    /// the pharynx tube's node count
    pub n_ph: usize,
    /// the oral tube's node count
    pub n_or: usize,
    /// the pharynx tube's branches in the network
    pub pharynx_branches: Branches,
    /// the oral tube's branches in the network
    pub oral_branches: Branches,
    /// the network node the glottis is at
    pub glottis_port: usize,
}

/// The tract's area function for one articulation: the cross-sections and the lengths.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AirwayAreas {
    /// the pharynx's cross-section area per node (cm²)
    pub ph_areas: Vec<f64>,
    /// the oral tube's cross-section area per node (cm²)
    pub or_areas: Vec<f64>,
    /// the pharynx's length (cm)
    pub ph_len: f64,
    /// the oral tube's length (cm)
    pub or_len: f64,
}

/// The vocal-tract transfer function for one articulation, and its formant peaks.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TransferFunction {
    /// the sampled frequencies (Hz), log-spaced from 60 Hz to 8 kHz
    pub freqs: Vec<f64>,
    /// the radiated response at each frequency (dB)
    pub db: Vec<f64>,
    /// the formant peaks (Hz), at most five of them
    pub formants: Vec<f64>,
}

/// One airway model, kept for as long as the frontend draws from it.
struct ModelEntry {
    /// the body the model was built for
    body: BodyMix,
    /// the internal sample rate (the requested rate times the oversampling)
    fs: f64,
    /// the airway itself
    airway: HumanAirway,
}

/// The airway models the app holds, addressed by id.
///
/// The frontend builds a model per body and drops it when it is done with it, so the models live
/// in the app's managed state rather than in the frontend.
pub struct GeometryState {
    models: HashMap<u64, ModelEntry>,
    /// the next model's id: ids are handed out in order and never reused
    next_id: u64,
}

impl Default for GeometryState {
    fn default() -> Self {
        Self::new()
    }
}

impl GeometryState {
    /// The state with no models in it.
    pub fn new() -> Self {
        GeometryState {
            models: HashMap::new(),
            next_id: 0,
        }
    }

    /// Build (or reuse) the airway model for a body at a sample rate.
    ///
    /// The engine simulates at an oversampled rate, as the voice does, so the model is built at
    /// `sample_rate · oversample_for(sample_rate)`. Asking again for the same body and rate
    /// gives the same model back, as the WASM engine did — the frontend's model is a cache key
    /// away from being rebuilt.
    pub fn create(&mut self, body: BodyMix, sample_rate: f64) -> Result<AirwayModelInfo, String> {
        let body = check_body(body)?;
        let fs = check_sample_rate(sample_rate)?;
        let m = chimera::voice::human_voice::oversample_for(fs) as f64;
        let internal = fs * m;

        if let Some((&id, entry)) = self
            .models
            .iter()
            .find(|(_, e)| e.body == body && e.fs == internal)
        {
            return Ok(model_info(id, entry));
        }

        let airway = HumanAirway::new(internal, body.body());
        let id = self.next_id;
        self.next_id += 1;
        let entry = ModelEntry {
            body,
            fs: internal,
            airway,
        };
        let info = model_info(id, &entry);
        self.models.insert(id, entry);
        Ok(info)
    }

    /// The tract frame for an articulation: the outlines the frontend draws.
    pub fn frame(&mut self, model_id: u64, artic: HumanArtic) -> Result<HumanFrame, String> {
        let entry = self.entry_mut(model_id)?;
        Ok(entry.airway.tract.compute_new(&artic))
    }

    /// The tract's area function for an articulation: the constrictions and their lengths.
    pub fn areas(&mut self, model_id: u64, artic: HumanArtic) -> Result<AirwayAreas, String> {
        let entry = self.entry_mut(model_id)?;
        let airway = &mut entry.airway;
        airway.apply(&artic, 0.0);
        Ok(AirwayAreas {
            ph_areas: airway.ph_areas.clone(),
            or_areas: airway.or_areas.clone(),
            ph_len: airway.ph_len,
            or_len: airway.or_len,
        })
    }

    /// The vocal-tract transfer function for an articulation, and its formant peaks.
    pub fn transfer(
        &mut self,
        model_id: u64,
        artic: HumanArtic,
    ) -> Result<TransferFunction, String> {
        let entry = self.entry_mut(model_id)?;
        let airway = &mut entry.airway;
        airway.apply(&artic, 0.0);
        let el = airway.net.linear_elements();
        let freqs: Vec<f64> = (0..TRANSFER_POINTS)
            .map(|i| {
                TRANSFER_MIN_HZ
                    * math::pow(
                        TRANSFER_MAX_HZ / TRANSFER_MIN_HZ,
                        i as f64 / (TRANSFER_POINTS - 1) as f64,
                    )
            })
            .collect();
        // injected at the first pharynx node, the glottis cut: an ideal flow source has infinite
        // internal impedance, which decouples the subglottal system
        let h = transfer_function(
            &el,
            airway.pharynx.first_node(),
            &freqs,
            &[airway.glottis_port],
        );
        let db: Vec<f64> = h.mag.iter().map(|x| 20.0 * math::log10(x + 1e-12)).collect();
        let formants: Vec<f64> = find_peaks(&freqs, &h.mag, FORMANT_MIN_HZ)
            .iter()
            .map(|p| p.freq)
            .take(5)
            .collect();
        Ok(TransferFunction { freqs, db, formants })
    }

    /// Release a model. Its id is invalid afterwards.
    pub fn release(&mut self, model_id: u64) -> Result<(), String> {
        match self.models.remove(&model_id) {
            Some(_) => Ok(()),
            None => Err(format!("no airway model {model_id}")),
        }
    }

    /// The model with this id.
    fn entry_mut(&mut self, model_id: u64) -> Result<&mut ModelEntry, String> {
        self.models
            .get_mut(&model_id)
            .ok_or_else(|| format!("no airway model {model_id}"))
    }
}

/// A model's identity, from the model itself.
fn model_info(id: u64, entry: &ModelEntry) -> AirwayModelInfo {
    let airway = &entry.airway;
    AirwayModelInfo {
        model: id,
        body: airway.body,
        n_ph: airway.n_ph,
        n_or: airway.n_or,
        pharynx_branches: Branches {
            base: airway.pharynx.branch_base,
            n: airway.pharynx.n,
        },
        oral_branches: Branches {
            base: airway.oral.branch_base,
            n: airway.oral.n,
        },
        glottis_port: airway.glottis_port,
    }
}

/// The sample rate a model may be built at.
fn check_sample_rate(fs: f64) -> Result<f64, String> {
    if !fs.is_finite() {
        return Err("the sample rate must be a finite number".to_string());
    }
    if fs < MIN_SAMPLE_RATE || fs > MAX_SAMPLE_RATE {
        return Err(format!(
            "the sample rate {fs} Hz is outside {MIN_SAMPLE_RATE}–{MAX_SAMPLE_RATE} Hz"
        ));
    }
    Ok(fs)
}

/// The body a model may be built for.
fn check_body(body: BodyMix) -> Result<BodyMix, String> {
    if !body.female.is_finite() || !body.child.is_finite() {
        return Err("the body's mix must be finite".to_string());
    }
    if !(0.0..=1.0).contains(&body.female) || !(0.0..=1.0).contains(&body.child) {
        return Err("the body's mix must be between 0 and 1".to_string());
    }
    Ok(body)
}

/// The geometry state, locked. A poisoned lock is an error, not a panic.
fn lock(state: &Mutex<GeometryState>) -> Result<MutexGuard<'_, GeometryState>, String> {
    state
        .lock()
        .map_err(|_| "the geometry state is poisoned".to_string())
}

/// Build the airway model for a body at a sample rate, and return its identity.
#[tauri::command]
pub fn airway_model(
    state: tauri::State<'_, Mutex<GeometryState>>,
    body: BodyMix,
    sample_rate: f64,
) -> Result<AirwayModelInfo, String> {
    lock(&state)?.create(body, sample_rate)
}

/// The tract frame for an articulation: the outlines the frontend draws.
#[tauri::command]
pub fn airway_frame(
    state: tauri::State<'_, Mutex<GeometryState>>,
    model_id: u64,
    artic: HumanArtic,
) -> Result<HumanFrame, String> {
    lock(&state)?.frame(model_id, artic)
}

/// The tract's area function for an articulation: the constrictions and their lengths.
#[tauri::command]
pub fn airway_areas(
    state: tauri::State<'_, Mutex<GeometryState>>,
    model_id: u64,
    artic: HumanArtic,
) -> Result<AirwayAreas, String> {
    lock(&state)?.areas(model_id, artic)
}

/// The vocal-tract transfer function for an articulation, and its formant peaks.
#[tauri::command]
pub fn airway_transfer(
    state: tauri::State<'_, Mutex<GeometryState>>,
    model_id: u64,
    artic: HumanArtic,
) -> Result<TransferFunction, String> {
    lock(&state)?.transfer(model_id, artic)
}

/// Release a model. Its id is invalid afterwards.
#[tauri::command]
pub fn drop_airway_model(
    state: tauri::State<'_, Mutex<GeometryState>>,
    model_id: u64,
) -> Result<(), String> {
    lock(&state)?.release(model_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chimera::anatomy::human::{ArticKey, NEUTRAL};

    /// The sample rate the app runs at.
    const FS: f64 = 48_000.0;

    /// A vowel's articulation, in the template coordinates the engine takes: the neutral
    /// articulation with the calibrated vowel on top of it.
    fn vowel_artic(body: &str, ipa: &str) -> HumanArtic {
        let mut artic = NEUTRAL;
        let table = chimera::phonetics::planner::vowel_table();
        if let Some(bodies) = table.get(body) {
            if let Some(vowel) = bodies.get(ipa) {
                for (key, x) in vowel.artic.iter() {
                    artic.set(key, x);
                }
            }
        }
        artic
    }

    /// The model's identity, from the engine's own airway.
    fn reference_model(body: BodyMix, fs: f64) -> HumanAirway {
        let m = chimera::voice::human_voice::oversample_for(fs) as f64;
        HumanAirway::new(fs * m, body.body())
    }

    #[test]
    fn the_model_info_reports_the_node_counts_the_wasm_path_would() {
        let body = BodyMix::FEMALE;
        let mut state = GeometryState::new();
        let info = state.create(body, FS).expect("a model");
        let reference = reference_model(body, FS);

        assert_eq!(info.n_ph, reference.n_ph, "pharynx nodes");
        assert_eq!(info.n_or, reference.n_or, "oral nodes");
        assert_eq!(
            info.pharynx_branches.base, reference.pharynx.branch_base,
            "pharynx branches"
        );
        assert_eq!(info.pharynx_branches.n, reference.pharynx.n);
        assert_eq!(info.oral_branches.base, reference.oral.branch_base);
        assert_eq!(info.oral_branches.n, reference.oral.n);
        assert_eq!(info.glottis_port, reference.glottis_port);
        assert_eq!(info.body, reference.body);
        assert!(
            info.n_ph >= 8 && info.n_or >= 8,
            "both tubes keep at least eight nodes: {} and {}",
            info.n_ph,
            info.n_or
        );
    }

    #[test]
    fn the_model_info_is_camel_case() {
        let mut state = GeometryState::new();
        let info = state.create(BodyMix::FEMALE, FS).expect("a model");
        let json = serde_json::to_value(&info).expect("the model as JSON");

        for key in [
            "model",
            "body",
            "nPh",
            "nOr",
            "pharynxBranches",
            "oralBranches",
            "glottisPort",
        ] {
            assert!(json.get(key).is_some(), "the JSON must have {key}");
        }
        assert_eq!(json["nPh"], serde_json::json!(info.n_ph));
        assert_eq!(
            json["pharynxBranches"]["base"],
            serde_json::json!(info.pharynx_branches.base)
        );
        assert_eq!(
            json["oralBranches"]["n"],
            serde_json::json!(info.oral_branches.n)
        );
    }

    #[test]
    fn a_body_may_be_named() {
        let body: BodyMix = serde_json::from_str("\"female\"").expect("a named body");
        assert_eq!(body, BodyMix::FEMALE);
        let mixed: BodyMix = serde_json::from_str("{\"female\":0.5,\"child\":0.0}").expect("a mixed body");
        assert_eq!(mixed.female, 0.5);
    }

    #[test]
    fn the_frame_serialises_with_camel_case_keys() {
        let mut state = GeometryState::new();
        let info = state.create(BodyMix::FEMALE, FS).expect("a model");
        let frame = state.frame(info.model, NEUTRAL).expect("a frame");
        let json = serde_json::to_value(&frame).expect("the frame as JSON");

        for key in [
            "outer",
            "inner",
            "tongue",
            "velum",
            "upperLip",
            "lowerLip",
            "upperTeeth",
            "lowerTeeth",
            "jawBone",
            "epiglottis",
            "nasalCavity",
            "glottis",
            "grid",
            "length",
            "pharynxLength",
            "teethS",
            "lipS",
            "velumPort",
            "lipArea",
            "tongueCenter",
            "tongueRadius",
            "tip",
            "splitIndex",
        ] {
            assert!(json.get(key).is_some(), "the frame must have {key}");
        }
        assert!(json["length"].as_f64().unwrap_or(0.0) > 0.0, "a frame has a length");
    }

    #[test]
    fn the_areas_are_finite_and_not_negative() {
        let mut state = GeometryState::new();
        let info = state.create(BodyMix::FEMALE, FS).expect("a model");
        let areas = state.areas(info.model, NEUTRAL).expect("the areas");

        assert_eq!(areas.ph_areas.len(), info.n_ph, "one area per pharynx node");
        assert_eq!(areas.or_areas.len(), info.n_or, "one area per oral node");
        for (label, xs) in [("pharyngeal", &areas.ph_areas), ("oral", &areas.or_areas)] {
            for x in xs.iter() {
                assert!(x.is_finite(), "a {label} area must be finite, got {x}");
                assert!(*x >= 0.0, "a {label} area must not be negative, got {x}");
            }
        }
        assert!(areas.ph_len > 0.0, "the pharynx has a length");
        assert!(areas.or_len > 0.0, "the oral tube has a length");
    }

    #[test]
    fn the_areas_are_camel_case() {
        let mut state = GeometryState::new();
        let info = state.create(BodyMix::FEMALE, FS).expect("a model");
        let areas = state.areas(info.model, NEUTRAL).expect("the areas");
        let json = serde_json::to_value(&areas).expect("the areas as JSON");

        for key in ["phAreas", "orAreas", "phLen", "orLen"] {
            assert!(json.get(key).is_some(), "the JSON must have {key}");
        }
    }

    #[test]
    fn the_transfer_function_is_360_frequencies_with_formants_for_a_vowel() {
        let mut state = GeometryState::new();
        let info = state.create(BodyMix::FEMALE, FS).expect("a model");
        let tf = state
            .transfer(info.model, vowel_artic("female", "i"))
            .expect("the transfer function");

        assert_eq!(tf.freqs.len(), TRANSFER_POINTS);
        assert_eq!(tf.db.len(), TRANSFER_POINTS);
        assert!((tf.freqs[0] - TRANSFER_MIN_HZ).abs() < 1e-9);
        assert!(
            (tf.freqs[TRANSFER_POINTS - 1] - TRANSFER_MAX_HZ).abs() < 1e-6,
            "the last frequency is {}",
            tf.freqs[TRANSFER_POINTS - 1]
        );
        for f in tf.freqs.iter() {
            assert!(f.is_finite() && *f > 0.0, "a frequency must be positive: {f}");
        }
        for d in tf.db.iter() {
            assert!(d.is_finite(), "a response must be finite: {d}");
        }
        assert!(
            !tf.formants.is_empty(),
            "a vowel must have at least one formant peak"
        );
        for f in tf.formants.iter() {
            assert!(
                f.is_finite() && *f >= FORMANT_MIN_HZ,
                "a formant is a frequency above {FORMANT_MIN_HZ} Hz, got {f}"
            );
        }
        assert!(tf.formants.len() <= 5, "at most five formants are reported");
    }

    #[test]
    fn the_transfer_function_is_camel_case() {
        let mut state = GeometryState::new();
        let info = state.create(BodyMix::FEMALE, FS).expect("a model");
        let tf = state.transfer(info.model, NEUTRAL).expect("the transfer function");
        let json = serde_json::to_value(&tf).expect("the transfer function as JSON");

        for key in ["freqs", "db", "formants"] {
            assert!(json.get(key).is_some(), "the JSON must have {key}");
        }
    }

    #[test]
    fn an_unknown_model_id_is_an_error_not_a_panic() {
        let mut state = GeometryState::new();
        assert!(state.frame(9999, NEUTRAL).is_err(), "a frame needs a model");
        assert!(state.areas(9999, NEUTRAL).is_err(), "areas need a model");
        assert!(
            state.transfer(9999, NEUTRAL).is_err(),
            "a transfer function needs a model"
        );
        assert!(state.release(9999).is_err(), "there is no model to drop");
    }

    #[test]
    fn a_dropped_model_is_gone() {
        let mut state = GeometryState::new();
        let info = state.create(BodyMix::FEMALE, FS).expect("a model");
        state.release(info.model).expect("the model drops");
        assert!(
            state.frame(info.model, NEUTRAL).is_err(),
            "a dropped model's id is invalid"
        );
        assert!(state.release(info.model).is_err(), "it cannot be dropped twice");
    }

    #[test]
    fn the_same_body_and_rate_give_the_same_model() {
        let mut state = GeometryState::new();
        let first = state.create(BodyMix::FEMALE, FS).expect("a model");
        let second = state.create(BodyMix::FEMALE, FS).expect("the same model");
        assert_eq!(first.model, second.model, "the model is reused");

        let other = state.create(BodyMix::CHILD, FS).expect("another model");
        assert_ne!(first.model, other.model, "a different body is a new model");
    }

    #[test]
    fn a_bad_sample_rate_is_an_error_not_a_panic() {
        let mut state = GeometryState::new();
        assert!(state.create(BodyMix::FEMALE, 0.0).is_err());
        assert!(state.create(BodyMix::FEMALE, f64::NAN).is_err());
        assert!(state.create(BodyMix::FEMALE, -48_000.0).is_err());
        assert!(state.create(BodyMix::FEMALE, 1_000_000.0).is_err());
    }

    #[test]
    fn the_artic_keys_are_the_ones_the_frontend_sends() {
        // the calibrated vowels key their coordinates the way the frontend's type does
        let artic = vowel_artic("female", "i");
        assert!(ArticKey::from_name("tbX").is_some());
        assert_ne!(artic, NEUTRAL, "the vowel moved the articulators");
    }
}
