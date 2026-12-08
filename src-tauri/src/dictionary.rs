//! The learner's word corpus: the dictionary's own tables, and the commands over them.
//!
//! WHY THE CORPUS LIVES BESIDE THE STORE: the store keeps what the learner tried; the corpus
//! keeps what the learner is learning — the words, their pronunciations, the attempts made
//! against them, and the review schedule that follows
//! ([[lat.md/architecture/platform-target]] → *Layer 5*). They are one SQLite file, so a word and
//! the evidence about it cannot drift apart.
//!
//! THE PHONE ID IS NOT THE IPA: two dictionaries write the same sound differently, so the
//! identity of a phone is a stable key the language pack owns and the IPA is only how that phone
//! is shown ([[lat.md/product/decisions]] → *D13*). The key is minted from the engine's own
//! canonical symbol, so it is the same phone in every dictionary and it survives a change of
//! transcription.
//!
//! THE RULE IS STATED TO THE LEARNER: a word's next review is not only a date. The rule that
//! chose it is written next to the interval, in one table, so the two can never drift apart
//! ([[lat.md/product/learning-path]] → *R-6 — Spacing, not repetition*).
//!
//! A WORD IS NEVER DELETED BY AN ASSESSMENT: a word the learner saved by hand stays, because the
//! learner knew it was hard before any model said so
//! ([[lat.md/product/vision]] → *The personal pronunciation dictionary*). Only an import may be
//! undone, and only for the words that import added.
//!
//! NO SCORE IS INVENTED HERE: the corpus stores what was measured and points at it. A score
//! without a reference distribution is not a score
//! ([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*), so a null
//! score stays null and the record says why.

// @lat: [[lat.md/architecture/platform-target]]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::store::Store;

#[cfg(test)]
mod tests;

/// What the app hands the store to save a word.
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveWordInput {
    /// the word as written
    pub text: String,
    /// the language the word is in
    pub language: String,
    /// why the word is being saved: assessment | lesson | manual | import
    pub reason: String,
    /// the accent, when the word's pronunciation is accent-specific
    #[serde(default)]
    pub accent: Option<String>,
    /// the reading, when the caller already has one
    #[serde(default)]
    pub ipa: Option<String>,
    /// the syllable breakdown, when the caller has one
    #[serde(default)]
    pub syllables: Option<String>,
    /// the import that added this word, when it came from one
    #[serde(default)]
    pub source_import: Option<String>,
}

/// What the app asks for when it lists words.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListWordsInput {
    /// the language to list, when the app asks for one
    #[serde(default)]
    pub language: Option<String>,
    /// the collection to list, when the app asks for one
    #[serde(default)]
    pub collection: Option<String>,
    /// the phone to list, when the app asks for one
    #[serde(default)]
    pub phone_id: Option<String>,
    /// the text to look for, when the app searches
    #[serde(default)]
    pub query: Option<String>,
    /// how many words to return, when the app says
    #[serde(default)]
    pub limit: Option<u32>,
}

/// A word, as it is stored.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WordRow {
    /// the word's id
    pub id: String,
    /// the word as written
    pub text: String,
    /// the language the word is in
    pub language: String,
    /// why the word was saved: assessment | lesson | manual | import
    pub reason: String,
    /// the import that added the word, when it came from one
    pub source_import: Option<String>,
    /// whether the learner bookmarked the word
    pub bookmarked: bool,
    /// when the word was saved, in milliseconds since the epoch
    pub created_at_ms: i64,
}

/// A word, as the list shows it.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WordSummary {
    /// the word's id
    pub id: String,
    /// the word as written
    pub text: String,
    /// the language the word is in
    pub language: String,
    /// the accent of the primary pronunciation
    pub accent: Option<String>,
    /// the IPA of the primary pronunciation
    pub ipa: Option<String>,
    /// the syllable breakdown of the primary pronunciation
    pub syllables: Option<String>,
    /// the latest attempt's overall, when the word has one
    pub overall: Option<f64>,
    /// the overall at the first attempt, when the word has one
    pub first_overall: Option<f64>,
    /// latest minus first
    pub trend: Option<f64>,
    /// how many attempts the word has
    pub attempts: u32,
    /// whether the learner bookmarked the word
    pub bookmarked: bool,
    /// when the word was last attempted
    pub last_seen_ms: Option<i64>,
    /// when the word is next due
    pub due_at_ms: Option<i64>,
    /// the failing phones of the latest attempt, by their stable id
    pub problem_phones: Vec<String>,
}

/// One pronunciation of a word.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WordVariantRow {
    /// the variant's id
    pub id: String,
    /// the accent the reading is for
    pub accent: String,
    /// the reading, as IPA
    pub ipa: String,
    /// the syllable breakdown, as written
    pub syllables: Option<String>,
    /// whether this is the word's primary reading
    pub primary_variant: bool,
    /// the ordered phones, each with its stable id and its IPA
    pub phones: Vec<WordPhoneRow>,
}

/// One phone of a word's pronunciation.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WordPhoneRow {
    /// the phone's place in the reading
    pub position: u32,
    /// the pack's stable key — never the IPA
    pub phone_id: String,
    /// the IPA representation
    pub ipa: String,
    /// the phone's manner, when the inventory names one
    pub kind: Option<String>,
}

/// One attempt of a word, as the record shows it.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WordAttemptRow {
    /// the attempt's id
    pub attempt_id: String,
    /// when the attempt was made, in milliseconds since the epoch
    pub created_at_ms: i64,
    /// conversation | reading | lesson | manual
    pub context_kind: String,
    /// the passage position, the lesson id, the exercise id
    pub context_ref: Option<String>,
    /// the attempt's overall, when it was scored
    pub overall: Option<f64>,
    /// whether the attempt has a recording
    pub has_recording: bool,
    /// the scorecard's confidence, when the provider reported one
    pub confidence: Option<f64>,
    /// what could not be judged
    pub limitations: Vec<String>,
    /// whether the attempt was understood at all
    pub intelligibility: Option<IntelligibilityRow>,
}

/// Whether the attempt was understood at all.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IntelligibilityRow {
    /// whether the attempt was understood
    pub understood: bool,
    /// where the flag came from
    pub source: String,
}

/// One phone's assessment inside one attempt.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PhoneAssessmentRow {
    /// the phone's place in the attempt
    pub position: u32,
    /// the pack's stable key for the phone
    pub phone_id: String,
    /// the phone's IPA
    pub ipa: String,
    /// the phone's manner, when the inventory names one
    pub kind: Option<String>,
    /// whether the target phone was produced
    pub correctness: Option<f64>,
    /// how close the formants are to the native band
    pub accuracy: Option<f64>,
    /// how the duration compares to the native distribution
    pub fluency: Option<f64>,
    /// which phones were actually produced
    pub completeness: Option<f64>,
    /// the F0 contour, the stress peak and the intonation
    pub prosody: Option<f64>,
    /// why each null score is null
    pub reasons: BTreeMap<String, String>,
}

/// A whole word's record.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WordRecord {
    /// the word itself
    pub word: WordSummary,
    /// its pronunciations
    pub variants: Vec<WordVariantRow>,
    /// its attempts, oldest first
    pub attempts: Vec<WordAttemptRow>,
    /// the per-phone assessment of the latest attempt
    pub phones: Vec<PhoneAssessmentRow>,
    /// what to work on, derived from the failing phones
    pub recommendations: Vec<String>,
}

/// One collection of the practice queue.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CollectionSummary {
    /// the collection's id
    pub id: String,
    /// the name shown to the learner
    pub label: String,
    /// how many words are in it
    pub count: u32,
}

/// The mastery of one phone, across the words that contain it.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PhoneMasteryRow {
    /// the language the phone belongs to
    pub language: String,
    /// the pack's stable key for the phone
    pub phone_id: String,
    /// the phone's IPA
    pub ipa: String,
    /// how many assessments the phone has
    pub attempts: u32,
    /// how many of those assessed it
    pub scored: u32,
    /// the mean of the scores
    pub mean: Option<f64>,
    /// the most recent score
    pub last: Option<f64>,
    /// how many saved words contain this phone — the recurring-problem signal
    pub words: u32,
}

/// When a word is next due.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleRow {
    /// the word's id
    pub word_id: String,
    /// when the word is next due, in milliseconds since the epoch
    pub due_at_ms: i64,
    /// how many days until then
    pub interval_days: u32,
    /// the rule that scheduled it, stated to the learner
    pub rule: String,
    /// when the word was last practised
    pub last_practiced_ms: Option<i64>,
}

/// A word that is due.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledWordRow {
    /// the word's id
    pub word_id: String,
    /// the word as written
    pub text: String,
    /// the language the word is in
    pub language: String,
    /// when the word is next due, in milliseconds since the epoch
    pub due_at_ms: i64,
    /// how many days until then
    pub interval_days: u32,
    /// the rule that scheduled it, stated to the learner
    pub rule: String,
}

/// What deleting an import did.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DeleteImportReport {
    /// how many words were removed
    pub removed: u32,
    /// how many words were kept, because they carry attempts
    pub kept: u32,
}

/// A pronunciation entry to write into the dictionary.
///
/// THIS IS THE CORPUS'S OWN SHAPE: it is what the store writes, not what any dictionary says.
/// The importer maps a foreign entry into this shape, and the importer does not dictate the
/// internal data model.
#[derive(Clone, Debug)]
pub struct DictionaryEntry {
    /// the word as written
    pub word: String,
    /// the language the word is in
    pub language: String,
    /// the accent, when the entry is accent-specific
    pub accent: Option<String>,
    /// the reading, as IPA
    pub ipa: String,
    /// the ordered phones: the stable id and the IPA of each
    pub phones: Vec<(String, String)>,
    /// the syllable breakdown, when there is one
    pub syllables: Option<String>,
}

/// Save a word in the corpus, with its pronunciation.
#[tauri::command]
pub fn save_word(store: tauri::State<'_, Store>, input: SaveWordInput) -> Result<WordRow, String> {
    store.save_word(input)
}

/// The words, newest first, filtered as the app asks.
#[tauri::command]
pub fn list_words(
    store: tauri::State<'_, Store>,
    input: ListWordsInput,
) -> Result<Vec<WordSummary>, String> {
    store.list_words(input)
}

/// A whole word's record: its pronunciations, its attempts and what to work on.
#[tauri::command]
pub fn word_record(store: tauri::State<'_, Store>, word_id: String) -> Result<WordRecord, String> {
    store.word_record(&word_id)
}

/// The six collections of the practice queue, each with its count.
#[tauri::command]
pub fn practice_collections(
    store: tauri::State<'_, Store>,
) -> Result<Vec<CollectionSummary>, String> {
    store.practice_collections()
}

/// The phones that repeat across the saved words.
#[tauri::command]
pub fn recurring_phones(
    store: tauri::State<'_, Store>,
    limit: Option<u32>,
) -> Result<Vec<PhoneMasteryRow>, String> {
    store.recurring_phones(limit)
}

/// Schedule the word's next review, and say which rule scheduled it.
#[tauri::command]
pub fn schedule_word(
    store: tauri::State<'_, Store>,
    word_id: String,
) -> Result<ScheduleRow, String> {
    store.schedule_word(&word_id)
}

/// The words whose review is due.
#[tauri::command]
pub fn due_words(
    store: tauri::State<'_, Store>,
    limit: Option<u32>,
) -> Result<Vec<ScheduledWordRow>, String> {
    store.due_words(limit)
}

/// Link an attempt to the word it was about, and the context it was made in.
#[tauri::command]
pub fn link_attempt(
    store: tauri::State<'_, Store>,
    attempt_id: String,
    word_id: String,
    context_kind: String,
    context_ref: Option<String>,
) -> Result<WordAttemptRow, String> {
    store.link_attempt(&attempt_id, &word_id, &context_kind, context_ref.as_deref())
}

/// Delete an import, and every word it added that carries no attempt.
#[tauri::command]
pub fn delete_import(
    store: tauri::State<'_, Store>,
    import_id: String,
) -> Result<DeleteImportReport, String> {
    store.delete_import(&import_id)
}
