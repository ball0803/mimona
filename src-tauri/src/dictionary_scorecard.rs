//! The scorecard the store already holds, read for the record.
//!
//! THE SCORECARD IS THE SERVICE'S OWN CONTRACT: it is snake_case and it is read here rather than
//! re-declared, so what is stored can be compared with the spec line by line
//! ([[lat.md/specs/scoring-spec]]).
//!
//! WHAT IS READ IS ONLY WHAT THE RECORD SHOWS: the provider's confidence, what could not be
//! judged, and the coarse flag that says whether the attempt was understood. The confidence is
//! never the correctness of the pronunciation and the flag is never a score
//! ([[lat.md/agents/agent-rules]] → *Never grade pronunciation on ASR text*).

use crate::dictionary::IntelligibilityRow;

/// The parts of a stored scorecard the corpus reads.
#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct StoredCard {
    /// how much the provider trusts its own answer
    #[serde(default)]
    pub(crate) confidence: Option<StoredConfidence>,
    /// what could not be judged
    #[serde(default)]
    pub(crate) limitations: Vec<String>,
    /// whether the attempt was understood at all
    #[serde(default)]
    pub(crate) intelligibility: Option<StoredIntelligibility>,
}

/// The confidence a provider reported.
///
/// The spec's JSON writes the number itself; the Rust shape wraps it in a value of its own. Both
/// are read, so a scorecard either way reaches the record.
#[derive(serde::Deserialize)]
#[serde(untagged)]
pub(crate) enum StoredConfidence {
    /// the number itself
    Number(f64),
    /// the number inside its own object
    Wrapped { value: f64 },
}

impl StoredConfidence {
    /// The number, whichever shape it arrived in.
    pub(crate) fn value(self) -> f64 {
        match self {
            StoredConfidence::Number(value) => value,
            StoredConfidence::Wrapped { value } => value,
        }
    }
}

/// The coarse flag that says whether the attempt was understood.
#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct StoredIntelligibility {
    /// whether the attempt was understood
    pub(crate) understood: bool,
    /// where the flag came from
    pub(crate) source: String,
}

/// What a stored scorecard says about the attempt.
///
/// A scorecard the corpus cannot read is not half-read: the attempt keeps its measurement and
/// says nothing about a confidence it does not have.
pub(crate) fn card_parts(card: &str) -> (Option<f64>, Vec<String>, Option<IntelligibilityRow>) {
    match serde_json::from_str::<StoredCard>(card) {
        Ok(card) => (
            card.confidence.map(|confidence| confidence.value()),
            card.limitations,
            card.intelligibility
                .map(|intelligibility| IntelligibilityRow {
                    understood: intelligibility.understood,
                    source: intelligibility.source,
                }),
        ),
        Err(_) => (None, Vec::new(), None),
    }
}
