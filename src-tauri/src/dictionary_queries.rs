//! The corpus's answers: the words, the word's record, the collections and the recurring phones.
//!
//! THE SCORE IS NEVER INVENTED HERE: the corpus reads what was measured and points at it. A
//! score without a reference distribution is not a score
//! ([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*), so a
//! null score stays null and the record says why.

use rusqlite::types::Value;

use crate::dictionary::{
    CollectionSummary, ListWordsInput, PhoneMasteryRow, ScheduledWordRow, WordRecord, WordSummary,
};
use crate::dictionary_collections::{
    collection_count, collection_filter, correctness_floor, Collection,
};
use crate::dictionary_rows::{
    read_attempts, read_latest_phones, read_one_summary, read_summary, read_variants, SUMMARY_SQL,
};
use crate::store::Store;

/// The words a listing returns when the app does not say.
const DEFAULT_WORDS: u32 = 100;

/// The most words a listing returns.
const MAX_WORDS: u32 = 500;

/// The phones a recurring-problem listing returns when the app does not say.
const DEFAULT_PHONES: u32 = 20;

/// The most phones a recurring-problem listing returns.
const MAX_PHONES: u32 = 200;

/// The words that are due, when the app does not say.
const DEFAULT_DUE: u32 = 50;

/// The most words that are due.
const MAX_DUE: u32 = 500;

/// Now, in milliseconds since the epoch.
pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_millis() as i64)
        .unwrap_or(0)
}

impl Store {
    /// The words, newest first, filtered as the app asks.
    pub fn list_words(&self, input: ListWordsInput) -> Result<Vec<WordSummary>, String> {
        let limit = input.limit.unwrap_or(DEFAULT_WORDS).clamp(1, MAX_WORDS);
        let now = now_ms();
        let mut parts: Vec<String> = Vec::new();
        let mut values: Vec<Value> = Vec::new();

        if let Some(name) = input.collection.as_deref() {
            let collection = Collection::parse(name)
                .ok_or_else(|| format!("there is no collection called {name}"))?;
            let (filter, mut binds) = collection_filter(collection, input.phone_id.as_deref(), now);
            parts.push(filter);
            values.append(&mut binds);
        }
        if let Some(language) = input.language.as_deref() {
            parts.push(String::from("w.language = ?"));
            values.push(Value::Text(language.to_string()));
        }
        if let Some(phone_id) = input.phone_id.as_deref() {
            parts.push(String::from(
                "w.id IN (SELECT v.word_id FROM word_variants v
                             JOIN word_phones wp ON wp.variant_id = v.id
                            WHERE wp.phone_id = ?)",
            ));
            values.push(Value::Text(phone_id.to_string()));
        }
        if let Some(query) = input.query.as_deref() {
            parts.push(String::from("w.text LIKE ?"));
            values.push(Value::Text(format!("%{query}%")));
        }

        let filter = match parts.is_empty() {
            true => String::from("1 = 1"),
            false => parts.join(" AND "),
        };
        let sql = SUMMARY_SQL
            .replace("{filter}", &filter)
            .replace("{tail}", "ORDER BY w.created_at_ms DESC, w.id DESC LIMIT ?");
        values.insert(0, Value::Real(correctness_floor()));
        values.push(Value::Integer(i64::from(limit)));

        self.with_connection(|connection| {
            let mut statement = connection
                .prepare(&sql)
                .map_err(|e| format!("the words could not be read: {e}"))?;
            let rows = statement
                .query_map(rusqlite::params_from_iter(values.iter()), read_summary)
                .map_err(|e| format!("the words could not be read: {e}"))?;
            let mut words = Vec::new();
            for row in rows {
                words.push(row.map_err(|e| format!("a word could not be read: {e}"))?);
            }
            Ok(words)
        })
    }

    /// The six collections, each with how many words it holds.
    pub fn practice_collections(&self) -> Result<Vec<CollectionSummary>, String> {
        let now = now_ms();
        self.with_connection(|connection| {
            let mut summaries = Vec::new();
            for collection in Collection::all() {
                let count = collection_count(connection, collection, None, now)?;
                summaries.push(CollectionSummary {
                    id: collection.id().to_string(),
                    label: collection.label().to_string(),
                    count,
                });
            }
            Ok(summaries)
        })
    }

    /// The phones that repeat across the saved words.
    ///
    /// THE DETECTOR IS A QUERY OVER THE MASTERY: a phone that is in several saved words is the
    /// learner's recurring problem, and the words themselves are found by the `phone` collection
    /// for that phone ([[lat.md/architecture/platform-target]] → *Layer 5*).
    pub fn recurring_phones(&self, limit: Option<u32>) -> Result<Vec<PhoneMasteryRow>, String> {
        let limit = limit.unwrap_or(DEFAULT_PHONES).clamp(1, MAX_PHONES);
        self.with_connection(|connection| {
            let mut statement = connection
                .prepare(
                    "WITH contained AS (
                         SELECT wp.phone_id AS phone_id, COUNT(DISTINCT v.word_id) AS words
                           FROM word_phones wp
                           JOIN word_variants v ON v.id = wp.variant_id
                          GROUP BY wp.phone_id
                     )
                     SELECT pm.language, pm.phone_id, ph.ipa, pm.attempts, pm.scored,
                            pm.mean, pm.last, c.words
                       FROM phone_mastery pm
                       JOIN phonemes ph ON ph.language = pm.language AND ph.phone_id = pm.phone_id
                       JOIN contained c ON c.phone_id = pm.phone_id
                      WHERE c.words >= 2
                      ORDER BY c.words DESC, pm.mean IS NULL, pm.mean ASC, pm.phone_id
                      LIMIT ?1",
                )
                .map_err(|e| format!("the recurring phones could not be read: {e}"))?;
            let rows = statement
                .query_map(rusqlite::params![limit], read_mastery)
                .map_err(|e| format!("the recurring phones could not be read: {e}"))?;
            let mut phones = Vec::new();
            for row in rows {
                phones.push(row.map_err(|e| format!("a phone could not be read: {e}"))?);
            }
            Ok(phones)
        })
    }

    /// The words whose review is due.
    pub fn due_words(&self, limit: Option<u32>) -> Result<Vec<ScheduledWordRow>, String> {
        let limit = limit.unwrap_or(DEFAULT_DUE).clamp(1, MAX_DUE);
        let now = now_ms();
        self.with_connection(|connection| {
            let mut statement = connection
                .prepare(
                    "SELECT s.word_id, w.text, w.language, s.due_at_ms, s.interval_days, s.rule
                       FROM word_schedule s
                       JOIN words w ON w.id = s.word_id
                      WHERE s.due_at_ms <= ?1
                      ORDER BY s.due_at_ms, s.word_id
                      LIMIT ?2",
                )
                .map_err(|e| format!("the words that are due could not be read: {e}"))?;
            let rows = statement
                .query_map(rusqlite::params![now, limit], read_scheduled)
                .map_err(|e| format!("the words that are due could not be read: {e}"))?;
            let mut words = Vec::new();
            for row in rows {
                words.push(row.map_err(|e| format!("a word could not be read: {e}"))?);
            }
            Ok(words)
        })
    }

    /// A whole word's record: its pronunciations, its attempts and what to work on.
    pub fn word_record(&self, word_id: &str) -> Result<WordRecord, String> {
        self.with_connection(|connection| {
            let floor = correctness_floor();
            let summary = read_one_summary(connection, word_id, floor)?;
            let variants = read_variants(connection, word_id)?;
            let attempts = read_attempts(connection, word_id)?;
            let phones = read_latest_phones(connection, word_id)?;
            let recommendations = phones
                .iter()
                .filter(|phone| match phone.correctness {
                    Some(correctness) => correctness < floor,
                    None => false,
                })
                .map(|phone| {
                    format!(
                        "practise /{}/ — it was below {} in the last attempt",
                        phone.ipa, floor
                    )
                })
                .collect();
            Ok(WordRecord {
                word: summary,
                variants,
                attempts,
                phones,
                recommendations,
            })
        })
    }
}

/// Read one mastery row.
pub(crate) fn read_mastery(row: &rusqlite::Row<'_>) -> rusqlite::Result<PhoneMasteryRow> {
    Ok(PhoneMasteryRow {
        language: row.get(0)?,
        phone_id: row.get(1)?,
        ipa: row.get(2)?,
        attempts: row.get::<_, i64>(3)? as u32,
        scored: row.get::<_, i64>(4)? as u32,
        mean: row.get(5)?,
        last: row.get(6)?,
        words: row.get::<_, i64>(7)? as u32,
    })
}

/// Read one scheduled word.
pub(crate) fn read_scheduled(row: &rusqlite::Row<'_>) -> rusqlite::Result<ScheduledWordRow> {
    Ok(ScheduledWordRow {
        word_id: row.get(0)?,
        text: row.get(1)?,
        language: row.get(2)?,
        due_at_ms: row.get(3)?,
        interval_days: row.get::<_, i64>(4)? as u32,
        rule: row.get(5)?,
    })
}
