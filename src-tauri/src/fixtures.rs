//! The browser's fixtures: the drill's real data, dumped for the dev mock.
//!
//! WHY: the app's Tauri bridge is not there in a plain browser, so the drill cannot ask the Rust
//! core for anything there. The mock serves the engine's own answers instead — the catalogue, the
//! planned target, the target's audio, the geometry for the target's articulation — so the drill
//! can be looked at in a browser, and looked at honestly: every number on that screen is the
//! engine's own, not a stub.
//!
//! WHERE THE ANSWERS COME FROM: the same functions the Tauri commands call (`catalog`, `target`,
//! `geometry`), so a fixture cannot drift from the command it stands in for.
//!
//! THE WORDS: the curriculum's v1 items ([[lat.md/product/curriculum]]), the same list as
//! `vendor/chimera-vocal-synth/src/ui/items.ts`. The two must agree: the mock serves the word the
//! drill asks for, and the drill asks for the curriculum's.
//!
//! WHERE THEY LAND: in the app's `fixtures/` directory, not in `public/`. `public/` is copied
//! verbatim into the shipped bundle, and the app does not need the fixtures — it asks the Rust
//! core for everything. The dev server serves `fixtures/` instead (see `vite.config.ts`).

use std::fs;
use std::path::Path;

use chimera::anatomy::human::{rest_tip, ArticKey, BodyMix, HumanArtic, HumanFrame, NEUTRAL};
use serde::Serialize;
use serde_json::json;

/// The v1 items: the word to drill and the phone to drill.
const ITEMS: &[(&str, &str)] = &[
    ("about", "ə"),
    ("ship", "ɪ"),
    ("think", "θ"),
    ("then", "ð"),
    ("right", "ɹ"),
    ("road", "ɹ"),
    ("bad", "æ"),
    ("man", "æ"),
];

/// The body the fixtures are rendered with.
const BODY: &str = "male";

/// The engine's sample rate.
const FS: f64 = 48_000.0;

/// The rate the slow rendition is dumped at: the same word, half speed, the same pitch.
const SLOW_RATE: f64 = 0.5;

/// One articulation's geometry: the outlines the tube draws, the constrictions, and the response.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Geometry {
    frame: HumanFrame,
    areas: crate::geometry::AirwayAreas,
    transfer: crate::geometry::TransferFunction,
}

/// A word's trajectory without its audio: the audio is written beside it, as raw floats.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TrackFixture {
    spec: crate::target::TargetSpec,
    rate: f64,
    frames: Vec<crate::trajectory::TrackFrame>,
}

/// The neutral articulation with the tongue tip at rest: what the drill draws when no phone is
/// focused, and what the engine's own articulator bank starts from.
fn resting_neutral() -> HumanArtic {
    let mut a = NEUTRAL;
    let tip = rest_tip(NEUTRAL.jaw, NEUTRAL.tb_x, NEUTRAL.tb_y);
    a.tt_x = tip.x;
    a.tt_y = tip.y;
    a
}

/// The body a name stands for.
fn body(name: &str) -> BodyMix {
    match name {
        "female" => BodyMix::FEMALE,
        "child" => BodyMix::CHILD,
        _ => BodyMix::MALE,
    }
}

/// The cache key of an articulation: the frontend's own key — the articulators in the engine's
/// canonical order, each to three decimals — so the mock can match the geometry it dumped to the
/// articulation it is asked about.
fn artic_key(a: &HumanArtic) -> String {
    ArticKey::NAMES
        .iter()
        .map(|name| {
            let k = ArticKey::from_name(name).expect("an articulator");
            format!("{:.3}", a.get(k))
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// Write a value as JSON, compactly: the fixtures are read by the browser, not read by people.
fn write_json<T: Serialize>(path: &Path, value: &T) {
    fs::write(path, serde_json::to_vec(value).expect("the value as JSON")).expect("the fixture file");
}

/// Dump one articulation's geometry. The key is returned so the caller can index it.
fn write_geometry(
    state: &mut crate::geometry::GeometryState,
    model: u64,
    artic: &HumanArtic,
    dir: &Path,
) -> String {
    let frame = state.frame(model, *artic).expect("the frame");
    let areas = state.areas(model, *artic).expect("the areas");
    let transfer = state.transfer(model, *artic).expect("the transfer function");
    let geometry = Geometry {
        frame,
        areas,
        transfer,
    };
    let key = artic_key(artic);
    let path = dir.join("geometry").join(format!("{key}.json"));
    write_json(&path, &geometry);
    key
}

/// The hold the fixtures are dumped at: long enough to reach the phone's steady state and to
/// give the mock a grain to loop.
const HOLD_SECONDS: f64 = 1.2;

/// One held phone, as the mock needs it: the audio beside it, and what to call it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SustainFixture {
    ipa: String,
    kind: String,
    f0: f64,
    duration_s: f64,
    entry_s: f64,
    loop_start_s: f64,
    loop_end_s: f64,
    sample_rate: u32,
    file: String,
}

/// Write one track: the audio beside the frames, as raw floats and as JSON.
///
/// THE SUFFIX IS THE RATE: a track dumped at another rate is written under another name, so the
/// mock can serve the word at the speed the drill asks for.
fn write_track(dir: &Path, word: &str, suffix: &str, track: &crate::trajectory::Trajectory) {
    let mut bytes = Vec::with_capacity(track.samples.len() * 4);
    for s in track.samples.iter() {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(
        dir.join("audio").join(format!("{word}{suffix}.f32")),
        &bytes,
    )
    .expect("the audio file");

    write_json(
        &dir.join("trajectory").join(format!("{word}{suffix}.json")),
        &TrackFixture {
            spec: track.spec.clone(),
            rate: track.rate,
            frames: track.frames.clone(),
        },
    );
}

/// Write the held phones of a word: every phone of the word, held open by the engine.
///
/// THE MOCK SERVES THESE: the drill's scrubber holds a phone open rather than playing a slice of
/// the word again, and the mock has no engine of its own — so the engine's held phones are dumped
/// beside the word's track.
fn write_sustains(dir: &Path, word: &str, spec: &crate::target::TargetSpec) -> Vec<SustainFixture> {
    let mut held = Vec::new();
    for index in 0..spec.phonemes.len() {
        let phone = crate::target::sustain_phone(word, BODY, index, HOLD_SECONDS)
            .expect("a held phone");
        let file = format!("{word}.sustain.{index}.f32");
        let mut bytes = Vec::with_capacity(phone.samples.len() * 4);
        for s in phone.samples.iter() {
            bytes.extend_from_slice(&s.to_le_bytes());
        }
        fs::write(dir.join("audio").join(&file), &bytes).expect("the held phone's audio");

        held.push(SustainFixture {
            ipa: phone.ipa,
            kind: phone.kind,
            f0: phone.f0,
            duration_s: phone.duration_s,
            entry_s: phone.entry_s,
            loop_start_s: phone.loop_start_s,
            loop_end_s: phone.loop_end_s,
            sample_rate: phone.sample_rate,
            file,
        });
    }
    write_json(
        &dir.join("trajectory").join(format!("{word}.sustain.json")),
        &held,
    );
    held
}

/// Dump the drill's fixtures.
///
/// Run it with: `cargo test --manifest-path src-tauri/Cargo.toml fixtures -- --nocapture`
#[test]
fn dump_the_browser_fixtures() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures");
    fs::create_dir_all(dir.join("geometry")).expect("the fixtures directory");
    fs::create_dir_all(dir.join("audio")).expect("the audio directory");
    fs::create_dir_all(dir.join("trajectory")).expect("the trajectory directory");

    // the catalogue: the neutral articulation, the articulators, the reference vowels, the table
    let catalogue = crate::catalog::catalog().expect("the catalogue");
    write_json(&dir.join("catalog.json"), &catalogue);

    // the airway model: the node counts and the body's dimensions the tube is drawn from
    let mut state = crate::geometry::GeometryState::new();
    let info = state.create(body(BODY), FS).expect("an airway model");
    write_json(&dir.join("model.json"), &info);

    // the neutral, with the tip at rest
    let neutral = resting_neutral();
    let mut keys = vec![write_geometry(&mut state, info.model, &neutral, &dir)];

    // the items
    let mut items = Vec::new();
    for (word, focus) in ITEMS {
        // the trajectory carries the word's audio and the mouth's frames from the same render, so
        // the picture and the sound are one thing
        let track = crate::trajectory::trajectory(word, BODY, 1.0).expect("a trajectory");
        let spec = track.spec.clone();

        write_track(&dir, word, "", &track);

        // the slow rendition: the same word planned at half speed. It is rendered slow, so its
        // pitch is the word's own pitch — the mock needs it for the drill's SLOW PLAY.
        let slow = crate::trajectory::trajectory(word, BODY, SLOW_RATE).expect("a slow trajectory");
        write_track(&dir, word, ".slow", &slow);

        // every phone of the word, held open by the engine: the scrubber's constant sound
        write_sustains(&dir, word, &spec);

        // the focus phone's articulation: the resting neutral with the phone's own coordinates on
        // top of it — exactly what the drill draws
        let mut artic = neutral;
        let mut found = false;
        for phone in spec.phonemes.iter() {
            if phone.ipa == *focus {
                for (name, value) in phone.targets.artic.iter() {
                    let key = ArticKey::from_name(name).expect("an articulator");
                    artic.set(key, *value);
                }
                found = true;
            }
        }
        assert!(found, "the plan of {word} has no {focus}");
        keys.push(write_geometry(&mut state, info.model, &artic, &dir));

        items.push(json!({
            "word": word,
            "focus": focus,
            "body": BODY,
            "spec": spec,
            "sampleRate": track.sample_rate,
            "articKey": artic_key(&artic),
        }));
    }
    write_json(&dir.join("targets.json"), &items);
    write_json(&dir.join("geometry").join("index.json"), &keys);

    eprintln!(
        "the fixtures are in {} — {} items, {} geometry files",
        dir.display(),
        items.len(),
        std::fs::read_dir(dir.join("geometry")).expect("the geometry files").count(),
    );
}
