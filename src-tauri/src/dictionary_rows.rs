//! The projections the corpus reads: a word's summary, its pronunciations and its attempts.
//!
//! A PROJECTION IS A READING, NOT A COPY: every row here is read from the corpus at the moment
//! it is asked for, so a word and the evidence about it cannot drift apart
//! ([[lat.md/architecture/store]] → *The projection is for queries*).

use rusqlite::Connection;

use crate::dictionary::{
    PhoneAssessmentRow, WordAttemptRow, WordPhoneRow, WordSummary, WordVariantRow,
};
use crate::dictionary_inventory::{phone_id_of, phone_kind_of};
use crate::dictionary_scorecard::card_parts;

/// The words, with their progress, their primary pronunciation and their failing phones.
///
/// The failing phones are the ones of the **latest** attempt: a word that has been fixed is not
/// still in the problematic collection because of what it was like before.
pub(crate) const SUMMARY_SQL: &str = "SELECT w.id, w.text, w.language, w.bookmarked,
                    (SELECT v.ipa FROM word_variants v WHERE v.word_id = w.id
                      ORDER BY v.primary_variant DESC, v.id LIMIT 1),
                    (SELECT v.accent FROM word_variants v WHERE v.word_id = w.id
                      ORDER BY v.primary_variant DESC, v.id LIMIT 1),
                    (SELECT v.syllables FROM word_variants v WHERE v.word_id = w.id
                      ORDER BY v.primary_variant DESC, v.id LIMIT 1),
                    wp.overall, wp.first_overall, wp.trend, wp.attempts, wp.last_seen_ms,
                    (SELECT s.due_at_ms FROM word_schedule s WHERE s.word_id = w.id),
                    (SELECT group_concat(DISTINCT ph.phone_id) FROM phone_assessments pa
                       JOIN word_attempts wa ON wa.attempt_id = pa.attempt_id
                       JOIN attempts a ON a.id = pa.attempt_id
                       JOIN phonemes ph ON ph.language = w.language AND ph.ipa = pa.ipa
                      WHERE wa.word_id = w.id AND pa.correctness IS NOT NULL
                        AND pa.correctness < ?1
                        AND a.id = (SELECT a2.id FROM word_attempts wa2
                                     JOIN attempts a2 ON a2.id = wa2.attempt_id
                                    WHERE wa2.word_id = w.id
                                    ORDER BY a2.created_at_ms DESC, a2.id DESC LIMIT 1))
               FROM words w
               LEFT JOIN word_progress wp ON wp.word_id = w.id
              WHERE {filter} {tail}";

/// Read one word's summary.
pub(crate) fn read_one_summary(
    connection: &Connection,
    word_id: &str,
    floor: f64,
) -> Result<WordSummary, String> {
    let sql = SUMMARY_SQL
        .replace("{filter}", "w.id = ?")
        .replace("{tail}", "");
    connection
        .query_row(&sql, rusqlite::params![floor, word_id], read_summary)
        .map_err(|e| format!("the word could not be read: {e}"))
}

/// Read one word's summary row.
pub(crate) fn read_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<WordSummary> {
    let problem_phones: Option<String> = row.get(13)?;
    let problem_phones = match problem_phones {
        Some(joined) => joined.split(',').map(String::from).collect(),
        None => Vec::new(),
    };
    Ok(WordSummary {
        id: row.get(0)?,
        text: row.get(1)?,
        language: row.get(2)?,
        accent: row
            .get::<_, Option<String>>(5)?
            .filter(|accent| !accent.is_empty()),
        ipa: row.get(4)?,
        syllables: row
            .get::<_, Option<String>>(6)?
            .filter(|text| !text.is_empty()),
        overall: row.get(7)?,
        first_overall: row.get(8)?,
        trend: row.get(9)?,
        attempts: row.get::<_, Option<i64>>(10)?.unwrap_or(0) as u32,
        bookmarked: row.get(3)?,
        last_seen_ms: row.get(11)?,
        due_at_ms: row.get(12)?,
        problem_phones,
    })
}

/// Read a word's pronunciations, each with its ordered phones.
pub(crate) fn read_variants(
    connection: &Connection,
    word_id: &str,
) -> Result<Vec<WordVariantRow>, String> {
    let mut statement = connection
        .prepare(
            "SELECT id, accent, ipa, syllables, primary_variant
               FROM word_variants WHERE word_id = ?1
              ORDER BY primary_variant DESC, id",
        )
        .map_err(|e| format!("the word's pronunciations could not be read: {e}"))?;
    let rows = statement
        .query_map(rusqlite::params![word_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, i64>(4)?,
            ))
        })
        .map_err(|e| format!("the word's pronunciations could not be read: {e}"))?;
    let mut variants = Vec::new();
    for row in rows {
        let (id, accent, ipa, syllables, primary) =
            row.map_err(|e| format!("a pronunciation could not be read: {e}"))?;
        variants.push(WordVariantRow {
            id: id.clone(),
            accent,
            ipa,
            syllables,
            primary_variant: primary != 0,
            phones: read_variant_phones(connection, &id)?,
        });
    }
    Ok(variants)
}

/// Read one pronunciation's ordered phones.
fn read_variant_phones(
    connection: &Connection,
    variant_id: &str,
) -> Result<Vec<WordPhoneRow>, String> {
    let mut statement = connection
        .prepare(
            "SELECT wp.position, wp.phone_id, wp.ipa, ph.kind
               FROM word_phones wp
               LEFT JOIN phonemes ph ON ph.phone_id = wp.phone_id
              WHERE wp.variant_id = ?1
              ORDER BY wp.position",
        )
        .map_err(|e| format!("the pronunciation's phones could not be read: {e}"))?;
    let rows = statement
        .query_map(rusqlite::params![variant_id], |row| {
            Ok(WordPhoneRow {
                position: row.get::<_, i64>(0)? as u32,
                phone_id: row.get(1)?,
                ipa: row.get(2)?,
                kind: row.get(3)?,
            })
        })
        .map_err(|e| format!("the pronunciation's phones could not be read: {e}"))?;
    let mut phones = Vec::new();
    for row in rows {
        phones.push(row.map_err(|e| format!("a phone could not be read: {e}"))?);
    }
    Ok(phones)
}

/// Read a word's attempts, oldest first.
pub(crate) fn read_attempts(
    connection: &Connection,
    word_id: &str,
) -> Result<Vec<WordAttemptRow>, String> {
    let mut statement = connection
        .prepare(
            "SELECT wa.attempt_id, a.created_at_ms, wa.context_kind, wa.context_ref, a.overall,
                    EXISTS (SELECT 1 FROM recordings r WHERE r.attempt_id = a.id),
                    a.scorecard_json
               FROM word_attempts wa
               JOIN attempts a ON a.id = wa.attempt_id
              WHERE wa.word_id = ?1
              ORDER BY a.created_at_ms ASC, a.id ASC",
        )
        .map_err(|e| format!("the word's attempts could not be read: {e}"))?;
    let rows = statement
        .query_map(rusqlite::params![word_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<f64>>(4)?,
                row.get::<_, bool>(5)?,
                row.get::<_, Option<String>>(6)?,
            ))
        })
        .map_err(|e| format!("the word's attempts could not be read: {e}"))?;
    let mut attempts = Vec::new();
    for row in rows {
        let (attempt_id, created_at_ms, context_kind, context_ref, overall, has_recording, card) =
            row.map_err(|e| format!("an attempt could not be read: {e}"))?;
        let (confidence, limitations, intelligibility) = match card {
            Some(card) => card_parts(&card),
            None => (None, Vec::new(), None),
        };
        attempts.push(WordAttemptRow {
            attempt_id,
            created_at_ms,
            context_kind,
            context_ref,
            overall,
            has_recording,
            confidence,
            limitations,
            intelligibility,
        });
    }
    Ok(attempts)
}

/// The latest attempt of a word, as the corpus sees it.
pub(crate) fn latest_attempt_id(connection: &Connection, word_id: &str) -> Option<String> {
    connection
        .query_row(
            "SELECT a.id FROM word_attempts wa
               JOIN attempts a ON a.id = wa.attempt_id
              WHERE wa.word_id = ?1
              ORDER BY a.created_at_ms DESC, a.id DESC LIMIT 1",
            rusqlite::params![word_id],
            |row| row.get(0),
        )
        .ok()
}

/// Read the latest attempt's per-phone assessment.
pub(crate) fn read_latest_phones(
    connection: &Connection,
    word_id: &str,
) -> Result<Vec<PhoneAssessmentRow>, String> {
    let attempt_id = match latest_attempt_id(connection, word_id) {
        Some(attempt_id) => attempt_id,
        None => return Ok(Vec::new()),
    };
    let language: String = connection
        .query_row(
            "SELECT language FROM words WHERE id = ?1",
            rusqlite::params![word_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("the word could not be read: {e}"))?;
    let mut statement = connection
        .prepare(
            "SELECT pa.position, pa.ipa, pa.correctness, pa.accuracy, pa.fluency,
                    pa.completeness, pa.prosody
               FROM phone_assessments pa WHERE pa.attempt_id = ?1 ORDER BY pa.position",
        )
        .map_err(|e| format!("the attempt's phones could not be read: {e}"))?;
    let rows = statement
        .query_map(rusqlite::params![attempt_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<f64>>(2)?,
                row.get::<_, Option<f64>>(3)?,
                row.get::<_, Option<f64>>(4)?,
                row.get::<_, Option<f64>>(5)?,
                row.get::<_, Option<f64>>(6)?,
            ))
        })
        .map_err(|e| format!("the attempt's phones could not be read: {e}"))?;
    let mut phones = Vec::new();
    for row in rows {
        let (position, ipa, correctness, accuracy, fluency, completeness, prosody) =
            row.map_err(|e| format!("a phone could not be read: {e}"))?;
        phones.push(PhoneAssessmentRow {
            position: position as u32,
            phone_id: phone_id_of(connection, &language, &ipa),
            kind: phone_kind_of(connection, &language, &ipa),
            ipa,
            correctness,
            accuracy,
            fluency,
            completeness,
            prosody,
            reasons: Default::default(),
        });
    }
    Ok(phones)
}
