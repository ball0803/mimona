//! The word's trajectory, served over Tauri.
//!
//! THE TRACK IS THE CORE'S: `drill-core` renders the audio and the mouth's frames in one pass, so
//! the picture and the sound cannot disagree — in the app and in the browser preview alike. This
//! module is the command surface over it.

pub use drill_core::trajectory::Trajectory;

use drill_core::target::{self, BodyArg};

/// The whole track of one word: the audio, and the mouth that made it.
///
/// THE RATE IS THE SPEAKING RATE: 1 is the word as the engine plans it, 0.5 is the same word at
/// half speed with the same pitch. The audio comes back already rendered at that rate, so the
/// browser plays it as it is and never resamples it.
#[tauri::command]
pub fn word_trajectory(
    word: String,
    body: BodyArg,
    rate: Option<f64>,
) -> Result<Trajectory, String> {
    let rate = match rate {
        None => 1.0,
        Some(r) if !r.is_finite() => 1.0,
        Some(r) => r.clamp(target::RATE_MIN, target::RATE_MAX),
    };
    drill_core::trajectory::trajectory(&word, body.mix(), rate, crate::dictionary()?)
}

/// A stimulus of either kind, rendered as a track: the audio, and the mouth that made it.
///
/// ONE CALL FOR BOTH KINDS: an exercise's stimulus is either a word or an explicit IPA, and the
/// client plays it the same way either way. So the client asks for "this stimulus" and gets back
/// the same track the drill's `word_trajectory` returns — the same shape, the same frames, the
/// same sample rate.
///
/// THE KIND IS NAMED, NOT GUESSED: `text` goes through the dictionary and `ipa` through the
/// engine's own IPA front end, and a lesson that meant one and got the other would hear the
/// wrong word. An unknown kind is an error.
//
// @lat: [[lat.md/architecture/exercise-runtime]]
#[tauri::command]
pub fn stimulus_trajectory(
    kind: String,
    value: String,
    body: BodyArg,
    rate: Option<f64>,
) -> Result<Trajectory, String> {
    let rate = match rate {
        None => 1.0,
        Some(r) if !r.is_finite() => 1.0,
        Some(r) => r.clamp(target::RATE_MIN, target::RATE_MAX),
    };
    match kind.as_str() {
        "text" => drill_core::trajectory::trajectory(&value, body.mix(), rate, crate::dictionary()?),
        "ipa" => drill_core::trajectory::ipa_trajectory(&value, body.mix(), rate),
        other => Err(format!(
            "unknown stimulus kind {other:?}; have text, ipa"
        )),
    }
}

/// One phone of a word, held open: the constant sound of that position.
///
/// THE HOLD IS THE ENGINE'S BREATHE MECHANIC: the phone is planned with its own length stretched
/// and the phrase left open (`PlanOptions.open_end`), so the voice reaches the phone and goes on
/// sounding. It comes back as audio only — the mouth shows the phone of the *word*, which is
/// where the articulation belongs.
#[tauri::command]
pub fn word_sustain(
    word: String,
    body: BodyArg,
    phone_index: usize,
    seconds: Option<f64>,
) -> Result<target::SustainedPhone, String> {
    let seconds = match seconds {
        None => 1.5,
        Some(s) if !s.is_finite() => 1.5,
        Some(s) => s.clamp(0.2, 4.0),
    };
    crate::dictionary()?;
    target::sustain_phone(&word, body.mix(), phone_index, seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stimulus of either kind comes back as the same track, so the client has one call.
    #[test]
    fn a_stimulus_of_either_kind_is_a_track() {
        let text = stimulus_trajectory(
            "text".to_string(),
            "right".to_string(),
            BodyArg::from_name("male").expect("a known body"),
            None,
        )
        .expect("a text stimulus");
        assert_eq!(text.sample_rate, 48_000);
        assert!(!text.frames.is_empty(), "the track carries frames");
        assert!(
            text.samples.iter().any(|s| s.abs() > 0.01),
            "the track carries audio"
        );

        let ipa = stimulus_trajectory(
            "ipa".to_string(),
            "ɹˈaɪt".to_string(),
            BodyArg::from_name("male").expect("a known body"),
            None,
        )
        .expect("an ipa stimulus");
        assert_eq!(ipa.sample_rate, 48_000);
        assert!(!ipa.frames.is_empty(), "the track carries frames");

        let error = stimulus_trajectory(
            "song".to_string(),
            "right".to_string(),
            BodyArg::from_name("male").expect("a known body"),
            None,
        )
        .expect_err("an unknown kind must fail");
        assert!(
            error.contains("unknown stimulus kind"),
            "unhelpful error: {error}"
        );
    }
}
