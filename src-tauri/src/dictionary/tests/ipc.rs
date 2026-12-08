//! The corpus's commands over Tauri's real IPC boundary.
//!
//! WHY: the unit tests call the Rust functions directly, so they cannot see a mismatch between
//! the argument names the frontend sends (`wordId`, `contextKind`) and the ones the command
//! reads, nor a response key the TypeScript mirror does not declare. A mismatch like that only
//! shows up in the packaged app, where it is hard to debug. These tests drive the very same
//! commands through Tauri's IPC — the way the webview's `invoke` does.

use serde_json::{json, Value};
use tauri::Manager;

use super::choices::draft;
use crate::dictionary;
use crate::dictionary_choices;
use crate::store::Store;

/// The mock app: the corpus's commands registered and a store managed, exactly as `lib.rs`
/// registers and manages them.
fn mock_app(folder: &std::path::Path) -> tauri::App<tauri::test::MockRuntime> {
    tauri::test::mock_builder()
        .manage(Store::new(folder.to_path_buf()))
        .invoke_handler(tauri::generate_handler![
            dictionary::save_word,
            dictionary::list_words,
            dictionary::word_record,
            dictionary::practice_collections,
            dictionary::recurring_phones,
            dictionary::schedule_word,
            dictionary::due_words,
            dictionary::link_attempt,
            dictionary::delete_import,
            dictionary_choices::pending_import_choices,
            dictionary_choices::confirm_import_choice
        ])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .expect("the mock app builds")
}

/// The mock webview the commands are invoked on.
fn mock_webview(
    app: &tauri::App<tauri::test::MockRuntime>,
) -> tauri::WebviewWindow<tauri::test::MockRuntime> {
    tauri::WebviewWindowBuilder::new(app, "main", Default::default())
        .build()
        .expect("the mock webview builds")
}

/// Call a command over IPC, the way the webview's `invoke` does.
fn invoke(
    webview: &tauri::WebviewWindow<tauri::test::MockRuntime>,
    cmd: &str,
    args: Value,
) -> Result<Value, Value> {
    let request = tauri::webview::InvokeRequest {
        cmd: cmd.into(),
        callback: tauri::ipc::CallbackFn(0),
        error: tauri::ipc::CallbackFn(1),
        url: "tauri://localhost".parse().expect("a local URL"),
        body: tauri::ipc::InvokeBody::Json(args),
        headers: Default::default(),
        invoke_key: tauri::test::INVOKE_KEY.to_string(),
    };
    tauri::test::get_ipc_response(webview, request)
        .map(|body| body.deserialize::<Value>().expect("the response is JSON"))
}

/// Given a word saved over IPC, when the words are listed over IPC, then the word is there.
///
/// The frontend sends the envelope in camelCase, and the word comes back in camelCase too.
#[test]
fn a_word_saved_over_ipc_is_listed_over_ipc() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_app(folder.path());
    let webview = mock_webview(&app);

    let saved = invoke(
        &webview,
        "save_word",
        json!({
            "input": {
                "text": "bird",
                "language": "en-US",
                "reason": "manual",
                "ipa": "bɹɪd"
            }
        }),
    )
    .expect("the word is saved");
    assert_eq!(saved["text"], "bird", "the word comes back as it was saved");
    assert_eq!(saved["bookmarked"], false, "the word is not bookmarked");

    let words =
        invoke(&webview, "list_words", json!({ "input": {} })).expect("the words are listed");
    let words = words.as_array().expect("the words are a list");
    assert_eq!(words.len(), 1, "the word is in the list");
    assert_eq!(
        words[0]["text"], "bird",
        "the word is the one that was saved"
    );
    assert_eq!(words[0]["attempts"], 0, "the word has no attempt");
}

/// Given a word saved over IPC, when its record is read over IPC, then the record answers the
/// frontend's shape.
#[test]
fn a_word_record_over_ipc_answers_the_frontend_shape() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_app(folder.path());
    let webview = mock_webview(&app);
    let saved = invoke(
        &webview,
        "save_word",
        json!({
            "input": { "text": "bird", "language": "en-US", "reason": "manual" }
        }),
    )
    .expect("the word is saved");
    let word_id = saved["id"]
        .as_str()
        .expect("the word carries an id")
        .to_string();

    let record =
        invoke(&webview, "word_record", json!({ "wordId": word_id })).expect("the record is read");

    assert_eq!(record["word"]["text"], "bird", "the record holds the word");
    assert!(
        record["variants"].is_array(),
        "the record holds its pronunciations"
    );
    assert!(
        record["attempts"].is_array(),
        "the record holds its attempts"
    );
    assert!(record["phones"].is_array(), "the record holds its phones");
    assert!(
        record["recommendations"].is_array(),
        "the record holds what to work on"
    );
}

/// Given a store with a word in it, when the collections are read over IPC, then the six of them
/// come back with their ids.
#[test]
fn the_collections_over_ipc_answer_the_frontend_shape() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_app(folder.path());
    let webview = mock_webview(&app);
    invoke(
        &webview,
        "save_word",
        json!({
            "input": { "text": "bird", "language": "en-US", "reason": "manual" }
        }),
    )
    .expect("the word is saved");

    let collections =
        invoke(&webview, "practice_collections", json!({})).expect("the collections are read");

    let collections = collections.as_array().expect("the collections are a list");
    assert_eq!(collections.len(), 6, "there are six collections");
    assert_eq!(
        collections[0]["id"], "problematic",
        "the first is the problematic one"
    );
    assert_eq!(
        collections[0]["label"], "Frequently mispronounced",
        "the label is the one the app shows"
    );
}

/// Given a reading waiting for the learner, when it is read and answered over IPC, then the
/// answer is the reading that is stored.
///
/// The frontend sends the choice's id and the alternative it picked in camelCase, and the word
/// comes back in the shape the screen reads.
#[test]
fn a_waiting_reading_is_read_and_answered_over_ipc() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_app(folder.path());
    let webview = mock_webview(&app);
    let store = app.state::<Store>();
    let import_id = store
        .begin_import("test.importer", "test.csv")
        .expect("the import is begun");
    store
        .save_import_choice(&draft(&import_id))
        .expect("the choice is kept");

    let waiting =
        invoke(&webview, "pending_import_choices", json!({})).expect("the choices are read");
    let waiting = waiting.as_array().expect("the choices are a list");
    assert_eq!(waiting.len(), 1, "the choice is waiting");
    assert_eq!(waiting[0]["word"], "beat", "the word is named");
    let alternatives = waiting[0]["alternatives"]
        .as_array()
        .expect("the alternatives are a list");
    assert_eq!(alternatives.len(), 2, "both readings are offered");
    assert_eq!(alternatives[1]["ipa"], "bæt", "the reading is its IPA");
    assert_eq!(
        alternatives[1]["phones"][0]["phoneId"], "en-US.vowel.%C3%A6",
        "the phone is named by its key, not its IPA"
    );
    let choice_id = waiting[0]["id"]
        .as_str()
        .expect("the choice carries an id")
        .to_string();

    let saved = invoke(
        &webview,
        "confirm_import_choice",
        json!({ "input": { "choiceId": choice_id, "index": 1 } }),
    )
    .expect("the choice is answered");

    assert_eq!(saved["text"], "beat", "the word comes back as it was written");
    let words =
        invoke(&webview, "list_words", json!({ "input": {} })).expect("the words are listed");
    assert_eq!(
        words.as_array().expect("the words are a list").len(),
        1,
        "the word is in the corpus"
    );
}
