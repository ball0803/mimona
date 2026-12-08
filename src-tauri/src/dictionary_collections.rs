//! The practice queue: six collections, each one a query over the corpus.
//!
//! EVERY COLLECTION IS A QUERY: the practice queue is not a second copy of the words — it is six
//! different questions asked of the one corpus
//! ([[lat.md/architecture/platform-target]] → *Layer 5*). A word that qualifies is in the
//! collection and in the list at the same time, because they are the same rows.
//!
//! THE THRESHOLDS ARE NAMED: the numbers the collections turn on are constants at the top of this
//! module, so the rule is stated once and cannot hide inside a string of SQL.

use rusqlite::types::Value;
use rusqlite::Connection;

/// The correctness below which a phone is a failing phone.
const CORRECTNESS_FLOOR: f64 = 0.6;

/// The overall below which a word is a consistently low word.
const OVERALL_FLOOR: f64 = 0.6;

/// How much the latest attempt must beat the first for the word to have improved.
const IMPROVEMENT_MARGIN: f64 = 0.15;

/// The overall below which an improved word still needs reinforcing.
const REINFORCE_CEILING: f64 = 0.8;

/// The collections the practice queue is made of.
///
/// Each one is a query over the corpus, and each one has a fixed id: the ids are the contract
/// the app filters on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collection {
    /// the words whose latest attempt has a failing phone
    Problematic,
    /// the words whose attempts average low
    LowScore,
    /// the words containing a given phone
    Phone,
    /// the words that improved but are not yet clean
    Improved,
    /// the words whose review is due
    Due,
    /// the words the learner bookmarked
    Bookmarked,
}

impl Collection {
    /// The collection's id, as the app names it.
    pub fn id(self) -> &'static str {
        match self {
            Collection::Problematic => "problematic",
            Collection::LowScore => "low_score",
            Collection::Phone => "phone",
            Collection::Improved => "improved",
            Collection::Due => "due",
            Collection::Bookmarked => "bookmarked",
        }
    }

    /// The name shown to the learner.
    pub fn label(self) -> &'static str {
        match self {
            Collection::Problematic => "Frequently mispronounced",
            Collection::LowScore => "Consistently low",
            Collection::Phone => "Contains a problematic phoneme",
            Collection::Improved => "Improved, needs reinforcement",
            Collection::Due => "Not practiced recently",
            Collection::Bookmarked => "Bookmarked by hand",
        }
    }

    /// Every collection, in the order the app shows them.
    pub fn all() -> [Collection; 6] {
        [
            Collection::Problematic,
            Collection::LowScore,
            Collection::Phone,
            Collection::Improved,
            Collection::Due,
            Collection::Bookmarked,
        ]
    }

    /// The collection an id names.
    pub fn parse(id: &str) -> Option<Collection> {
        match id {
            "problematic" => Some(Collection::Problematic),
            "low_score" => Some(Collection::LowScore),
            "phone" => Some(Collection::Phone),
            "improved" => Some(Collection::Improved),
            "due" => Some(Collection::Due),
            "bookmarked" => Some(Collection::Bookmarked),
            _ => None,
        }
    }
}

/// The filter of one collection, with the values its placeholders bind.
///
/// The collection's own threshold is bound here, so the number in the constant is the number the
/// query turns on.
pub(crate) fn collection_filter(
    collection: Collection,
    phone_id: Option<&str>,
    now: i64,
) -> (String, Vec<Value>) {
    match collection {
        Collection::Problematic => (
            String::from(
                "w.id IN (SELECT wa.word_id FROM word_attempts wa
                             JOIN attempts a ON a.id = wa.attempt_id
                             JOIN phone_assessments pa ON pa.attempt_id = a.id
                            WHERE pa.correctness < ?
                              AND a.id = (SELECT a2.id FROM word_attempts wa2
                                           JOIN attempts a2 ON a2.id = wa2.attempt_id
                                          WHERE wa2.word_id = wa.word_id
                                          ORDER BY a2.created_at_ms DESC, a2.id DESC LIMIT 1))",
            ),
            vec![Value::Real(CORRECTNESS_FLOOR)],
        ),
        Collection::LowScore => (
            String::from(
                "w.id IN (SELECT wa.word_id FROM word_attempts wa
                             JOIN attempts a ON a.id = wa.attempt_id
                            GROUP BY wa.word_id
                           HAVING COUNT(a.id) >= 2 AND AVG(a.overall) < ?)",
            ),
            vec![Value::Real(OVERALL_FLOOR)],
        ),
        Collection::Phone => (
            String::from(
                "w.id IN (SELECT v.word_id FROM word_variants v
                             JOIN word_phones wp ON wp.variant_id = v.id
                            WHERE wp.phone_id = ?)",
            ),
            vec![Value::Text(phone_id.unwrap_or_default().to_string())],
        ),
        Collection::Improved => (
            String::from(
                "w.id IN (SELECT word_id FROM word_progress
                            WHERE overall IS NOT NULL AND first_overall IS NOT NULL
                              AND overall >= first_overall + ?
                              AND overall < ?)",
            ),
            vec![
                Value::Real(IMPROVEMENT_MARGIN),
                Value::Real(REINFORCE_CEILING),
            ],
        ),
        Collection::Due => (
            String::from("w.id IN (SELECT word_id FROM word_schedule WHERE due_at_ms <= ?)"),
            vec![Value::Integer(now)],
        ),
        Collection::Bookmarked => (String::from("w.bookmarked = 1"), Vec::new()),
    }
}

/// How many words a collection holds.
pub(crate) fn collection_count(
    connection: &Connection,
    collection: Collection,
    phone_id: Option<&str>,
    now: i64,
) -> Result<u32, String> {
    let count: i64 = match (collection, phone_id) {
        // Without a phone the collection counts the distinct phones the saved words contain, and
        // the app asks for the per-phone count from the recurring detector.
        (Collection::Phone, None) => connection
            .query_row(
                "SELECT COUNT(DISTINCT wp.phone_id) FROM word_phones wp
                   JOIN word_variants v ON v.id = wp.variant_id
                   JOIN phonemes ph ON ph.phone_id = wp.phone_id
                                    AND ph.language = (SELECT w2.language FROM words w2
                                                        WHERE w2.id = v.word_id)",
                [],
                |row| row.get(0),
            )
            .map_err(|e| format!("the collection's count could not be read: {e}"))?,
        _ => {
            let (filter, binds) = collection_filter(collection, phone_id, now);
            let sql = format!("SELECT COUNT(*) FROM words w WHERE {filter}");
            connection
                .query_row(&sql, rusqlite::params_from_iter(binds.iter()), |row| {
                    row.get(0)
                })
                .map_err(|e| format!("the collection's count could not be read: {e}"))?
        }
    };
    Ok(count as u32)
}

/// The correctness below which a phone is a failing phone.
pub(crate) fn correctness_floor() -> f64 {
    CORRECTNESS_FLOOR
}
