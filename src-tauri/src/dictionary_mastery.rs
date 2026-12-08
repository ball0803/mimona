//! The mastery of a phone: what the learner's attempts against the words that contain it say.
//!
//! THE MASTERY IS WHAT TURNS A LIST OF WORDS INTO A DETECTOR: a phone's mastery is what the
//! learner has done against every saved word that contains it, so a phone that is weak across
//! several words is the learner's recurring problem
//! ([[lat.md/architecture/platform-target]] → *Layer 5*).

use rusqlite::Connection;

use crate::dictionary_inventory::phone_id_of;

/// Make sure the mastery of a phone exists, because a saved word now contains it.
pub(crate) fn touch_mastery(
    connection: &Connection,
    language: &str,
    phone_id: &str,
) -> Result<(), String> {
    connection
        .execute(
            "INSERT OR IGNORE INTO phone_mastery (language, phone_id, attempts, scored, mean, last)
             VALUES (?1, ?2, 0, 0, NULL, NULL)",
            rusqlite::params![language, phone_id],
        )
        .map_err(|e| format!("the phone's mastery could not be written: {e}"))?;
    Ok(())
}

/// Recompute the mastery of every phone an attempt assessed.
pub(crate) fn recompute_attempt_mastery(
    connection: &Connection,
    language: &str,
    attempt_id: &str,
) -> Result<(), String> {
    let mut statement = connection
        .prepare("SELECT DISTINCT ipa FROM phone_assessments WHERE attempt_id = ?1")
        .map_err(|e| format!("the attempt's phones could not be read: {e}"))?;
    let rows = statement
        .query_map(rusqlite::params![attempt_id], |row| row.get::<_, String>(0))
        .map_err(|e| format!("the attempt's phones could not be read: {e}"))?;
    let mut ipas = Vec::new();
    for row in rows {
        ipas.push(row.map_err(|e| format!("a phone could not be read: {e}"))?);
    }
    for ipa in ipas {
        let phone_id = phone_id_of(connection, language, &ipa);
        if phone_id.is_empty() {
            continue;
        }
        recompute_mastery(connection, language, &phone_id, &ipa)?;
    }
    Ok(())
}

/// Recompute one phone's mastery.
pub(crate) fn recompute_mastery(
    connection: &Connection,
    language: &str,
    phone_id: &str,
    ipa: &str,
) -> Result<(), String> {
    let (attempts, scored, mean, last): (i64, i64, Option<f64>, Option<f64>) = connection
        .query_row(
            "SELECT COUNT(*), COUNT(pa.correctness), AVG(pa.correctness),
                    (SELECT pa2.correctness FROM phone_assessments pa2
                       JOIN word_attempts wa2 ON wa2.attempt_id = pa2.attempt_id
                       JOIN words w2 ON w2.id = wa2.word_id
                       JOIN attempts a2 ON a2.id = pa2.attempt_id
                      WHERE w2.language = ?1 AND pa2.ipa = ?2 AND pa2.correctness IS NOT NULL
                      ORDER BY a2.created_at_ms DESC, a2.id DESC LIMIT 1)
               FROM phone_assessments pa
               JOIN word_attempts wa ON wa.attempt_id = pa.attempt_id
               JOIN words w ON w.id = wa.word_id
              WHERE w.language = ?1 AND pa.ipa = ?2",
            rusqlite::params![language, ipa],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .map_err(|e| format!("the phone's mastery could not be read: {e}"))?;
    connection
        .execute(
            "INSERT OR REPLACE INTO phone_mastery
                 (language, phone_id, attempts, scored, mean, last)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![language, phone_id, attempts, scored, mean, last],
        )
        .map_err(|e| format!("the phone's mastery could not be written: {e}"))?;
    Ok(())
}
