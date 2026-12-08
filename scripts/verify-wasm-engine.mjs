/**
 * The gate on the browser engine: does `drill_wasm.wasm` answer the drill's commands, and does the
 * body between two presets really sit between them?
 *
 * WHY A SEPARATE SCRIPT: the browser preview used to replay the engine's dumped renders for the
 * three calibrated bodies, so a body between two of them stepped between three voices instead of
 * blending. The preview now runs the drill's own core, compiled to WebAssembly
 * (`crates/drill-wasm`), and this script is what proves it: it drives the same C ABI the browser
 * drives (`src/dev/wasmEngine.ts`), command for command, and checks the answers.
 *
 * THE CHECK THAT MATTERS: the mix. A body halfway between the male and the female body must give
 * a voice halfway between them — the same word planned at the mixed body has to land strictly
 * between the two presets, not on either of them. That is the whole point of the triangle.
 *
 * USAGE: node scripts/verify-wasm-engine.mjs
 */

import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { fileURLToPath } from "node:url";
import path from "node:path";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const WASM_PATH = path.join(ROOT, "crates/target/wasm32-unknown-unknown/release/drill_wasm.wasm");
const DICTIONARY_PATH = path.join(ROOT, "vendor/chimera-vocal-synth/public/data/cmudict.txt.gz");

const failures = [];
let checks = 0;

/** Check that a thing holds, and say so. */
function check(name, holds, detail = "") {
  checks += 1;
  if (holds) {
    console.log(`  ok    ${name}`);
  } else {
    failures.push(name);
    console.log(`  FAIL  ${name}${detail ? ` — ${detail}` : ""}`);
  }
}

/** The three calibrated bodies, as the frontend sends them. */
const MALE = { female: 0, child: 0 };
const FEMALE = { female: 1, child: 0 };
const CHILD = { female: 0, child: 1 };
/** Halfway along the female axis: the body the triangle's middle is for. */
const MIXED = { female: 0.5, child: 0 };

let instance;
try {
  const bytes = readFileSync(WASM_PATH);
  ({ instance } = await WebAssembly.instantiate(bytes, {}));
} catch (error) {
  console.error(`the engine is not built: ${error.message}`);
  console.error(`build it with: npm run build:wasm`);
  process.exit(1);
}

const exports = instance.exports;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

/**
 * Ask the engine something, exactly as the browser does.
 *
 * THE MEMORY IS RE-CREATED EVERY CALL: growing the module's memory detaches every typed array
 * that was looking at it, so the result is read only after the call has returned.
 */
function call(request) {
  const bytes = encoder.encode(JSON.stringify(request));
  const ptr = exports.drill_alloc(bytes.length);
  new Uint8Array(exports.memory.buffer, ptr, bytes.length).set(bytes);
  const code = exports.drill_call(ptr, bytes.length);
  exports.drill_free(ptr, bytes.length);

  const length = exports.drill_result_len();
  const text = length
    ? decoder.decode(new Uint8Array(exports.memory.buffer, exports.drill_result_ptr(), length))
    : "";
  return { code, text, value: text ? JSON.parse(text) : undefined };
}

/** Call a command that must succeed, and hand back its value. */
function must(request) {
  const answer = call(request);
  if (answer.code !== 0) {
    throw new Error(`${request.fn} failed: ${answer.text}`);
  }
  return answer.value;
}

/** Call a command that must fail, and hand back its error message. */
function mustFail(request) {
  const answer = call(request);
  if (answer.code === 0) {
    throw new Error(`${request.fn} was supposed to fail, and did not`);
  }
  return String(answer.value?.error ?? answer.text);
}

/** The formants of the word's first vowel, at the body asked for. */
function vowelFormants(word, body) {
  const spec = must({ fn: "plan_target", word, body });
  const vowel = spec.phonemes.find((phoneme) => phoneme.kind === "vowel");
  if (!vowel) throw new Error(`${word} has no vowel to compare`);
  return { spec, vowel };
}

console.log(`engine: ${path.relative(ROOT, WASM_PATH)}`);

console.log("\nthe dictionary");
const dictionaryText = gunzipSync(readFileSync(DICTIONARY_PATH)).toString("utf8");
check(
  "the CMU dictionary inflates",
  dictionaryText.includes("\t") && dictionaryText.split("\n").length > 100_000,
  `${dictionaryText.length} bytes`,
);
check("the dictionary loads", call({ fn: "dictionary_load", text: dictionaryText }).code === 0);
check(
  "the same dictionary loads twice",
  call({ fn: "dictionary_load", text: dictionaryText }).code === 0,
  "loading it again must be a no-op, not a refusal",
);

console.log("\nthe catalogue");
const catalog = must({ fn: "catalog" });
check("the catalogue has the neutral articulation", typeof catalog.neutral === "object");
check("the catalogue names the articulators", Array.isArray(catalog.articKeys) && catalog.articKeys.length > 0);
check("the catalogue lists the reference vowels", Array.isArray(catalog.vowels) && catalog.vowels.length > 0);
check(
  "the catalogue holds a vowel table per body",
  typeof catalog.vowelTargets?.female === "object" && typeof catalog.vowelTargets?.male === "object",
);

console.log("\nthe target");
const male = vowelFormants("about", MALE);
const female = vowelFormants("about", FEMALE);
const mixed = vowelFormants("about", MIXED);
check("the target names the word", male.spec.word === "about");
check("the target keeps the body it was planned for", mixed.spec.body.female === 0.5 && mixed.spec.body.child === 0);
check("the target has a sample rate", male.spec.sampleRate > 0);
check("the target has a phoneme timeline", male.spec.phonemes.length > 0);
check("the target's phonemes are in time", male.spec.phonemes.every((p, i, all) => i === 0 || p.t0 >= all[i - 1].t0));

// THE CHECK THAT MATTERS: the mixed body sits strictly between the two presets.
for (const [index, formant] of male.vowel.targets.formantsHz.entries()) {
  const low = Math.min(male.vowel.targets.formantsHz[index], female.vowel.targets.formantsHz[index]);
  const high = Math.max(male.vowel.targets.formantsHz[index], female.vowel.targets.formantsHz[index]);
  const mixedFormant = mixed.vowel.targets.formantsHz[index];
  check(
    `F${index + 1} of the mixed body lies between the presets`,
    mixedFormant > low && mixedFormant < high,
    `male ${male.vowel.targets.formantsHz[index]}, mixed ${mixedFormant}, female ${female.vowel.targets.formantsHz[index]}`,
  );
}
check(
  "the mixed body is not either preset",
  mixed.vowel.targets.formantsHz.some(
    (formant, index) => formant !== male.vowel.targets.formantsHz[index] &&
      formant !== female.vowel.targets.formantsHz[index],
  ),
);

console.log("\nthe rendered target");
const rendered = must({ fn: "render_target", word: "about", body: MIXED });
check("the render carries audio", Array.isArray(rendered.samples) && rendered.samples.length > 0);
check("the render is at the sample rate", rendered.sampleRate === male.spec.sampleRate);

console.log("\nthe track");
const track = must({ fn: "word_trajectory", word: "about", body: MIXED, rate: 1 });
check("the track carries audio", Array.isArray(track.samples) && track.samples.length > 0);
check("the track carries frames", Array.isArray(track.frames) && track.frames.length > 0);
check("the frames are in time order", track.frames.every((frame, i, all) => i === 0 || frame.t >= all[i - 1].t));
check("every frame carries its articulators", track.frames.every((frame) => Array.isArray(frame.artic) && frame.artic.length > 0));
const slow = must({ fn: "word_trajectory", word: "about", body: MIXED, rate: 0.75 });
check("a slower track is longer", slow.samples.length > track.samples.length);

console.log("\nthe held phone");
const held = must({ fn: "word_sustain", word: "about", body: MIXED, phoneIndex: 2, seconds: 1 });
check("the hold has a sound", Array.isArray(held.samples) && held.samples.length > 0);
check("the hold has a pitch", Number.isFinite(held.f0) && held.f0 > 0);
check("the hold lasts as long as it was asked to", Math.abs(held.durationS - 1) < 0.35, `${held.durationS}s`);
const heldMale = must({ fn: "word_sustain", word: "about", body: MALE, phoneIndex: 2, seconds: 1 });
const heldFemale = must({ fn: "word_sustain", word: "about", body: FEMALE, phoneIndex: 2, seconds: 1 });
check(
  "the held phone's pitch lies between the presets",
  held.f0 > Math.min(heldMale.f0, heldFemale.f0) && held.f0 < Math.max(heldMale.f0, heldFemale.f0),
  `male ${heldMale.f0}, mixed ${held.f0}, female ${heldFemale.f0}`,
);

console.log("\nthe stimulus");
const stimulus = must({ fn: "stimulus_trajectory", kind: "ipa", value: "ɪ", body: MIXED, rate: 1 });
check("an IPA stimulus has a track", Array.isArray(stimulus.frames) && stimulus.frames.length > 0);
const wordStimulus = must({ fn: "stimulus_trajectory", kind: "word", value: "ship", body: MIXED, rate: 1 });
check("a word stimulus has a track", Array.isArray(wordStimulus.frames) && wordStimulus.frames.length > 0);

console.log("\nthe perception exercises");
const exercises = must({ fn: "perception_exercises" });
check("there are exercises", Array.isArray(exercises) && exercises.length > 0);
const exercise = exercises[0];
check("an exercise has items", Array.isArray(exercise.items) && exercise.items.length > 0);
// an answer names the item, which stimulus was played, and which option was chosen — by index
const answers = exercise.items.map((item) => ({ itemId: item.id, play: 0, choice: 0 }));
const session = must({ fn: "record_exercise_session", exercise, answers });
check("the session has an id", typeof session.id === "string" && session.id.length > 0);
check("the session keeps the result", session.result !== undefined);
const sessions = must({ fn: "list_exercise_sessions", limit: 5 });
check("the session is remembered", Array.isArray(sessions) && sessions.some((entry) => entry.id === session.id));

console.log("\nthe tract");
const model = must({ fn: "airway_model", body: MIXED, sampleRate: 48000 });
check("the model has an id", typeof model.model === "number");
check("the model has a body", typeof model.body === "object");
const artic = catalog.neutral;
const frame = must({ fn: "airway_frame", modelId: model.model, artic });
check("the tract frame has its outlines", typeof frame === "object" && Object.keys(frame).length > 0);
const areas = must({ fn: "airway_areas", modelId: model.model, artic });
check("the tract has cross-sections", Array.isArray(areas.phAreas) && areas.phAreas.length > 0);
const transfer = must({ fn: "airway_transfer", modelId: model.model, artic });
check("the transfer function has a response", Array.isArray(transfer.db) && transfer.db.length > 0);
check("the transfer function has formants", Array.isArray(transfer.formants));
check("the model is dropped", call({ fn: "drop_airway_model", modelId: model.model }).code === 0);
check(
  "the dropped model is gone",
  call({ fn: "airway_frame", modelId: model.model, artic }).code !== 0,
);

console.log("\nthe refusals");
check("an unknown command is refused", call({ fn: "not_a_command" }).code !== 0);
check("a malformed request is refused", call({ fn: "plan_target", word: 42, body: MALE }).code !== 0);
check(
  "an unknown body is refused",
  call({ fn: "plan_target", word: "about", body: "unicorn" }).code !== 0,
);
check(
  "an out-of-range phone is refused",
  call({ fn: "word_sustain", word: "about", body: MIXED, phoneIndex: 99, seconds: 1 }).code !== 0,
);
check(
  "a missing model is refused",
  call({ fn: "airway_areas", modelId: 9999, artic }).code !== 0,
);

console.log(`\n${checks - failures.length}/${checks} checks passed`);
if (failures.length > 0) {
  console.error(`failed: ${failures.join(", ")}`);
  process.exit(1);
}
