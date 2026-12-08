/**
 * The engine itself: the tests' ground truth.
 *
 * WHY THE ENGINE AND NOT A DUMP: the tests check the frontend's pure scrubber and emphasis logic
 * against real engine data, and that data used to be dumped to `fixtures/` by a Rust test and read
 * back from disk. The browser preview now runs the drill's own core compiled to WebAssembly, so
 * the tests ask that same engine — the ground truth and the preview are then the same numbers by
 * construction, and there is nothing to keep in step.
 *
 * THE BOUNDARY IS THE C ABI THE BROWSER USES: allocate a buffer in the module's memory, write the
 * JSON request into it, call, then read the JSON answer out of the module's result buffer. See
 * `src/dev/wasmEngine.ts` and `scripts/verify-wasm-engine.mjs`.
 *
 * THE DICTIONARY GOES IN FIRST: the engine spells words through the CMU dictionary, and the held
 * phone cannot be asked for at all without one — so it is installed once per process, before
 * anything else is asked.
 */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { gunzipSync } from "node:zlib";
import { fileURLToPath } from "node:url";

import type { SustainedPhone, Trajectory } from "../vendor/chimera-vocal-synth/src/ui/contract.ts";

/** The project's root: the engine and the dictionary live under it. */
const ROOT = dirname(dirname(fileURLToPath(import.meta.url)));

/** The built engine: the drill's core, compiled to WebAssembly. */
const WASM_PATH = join(ROOT, "crates/target/wasm32-unknown-unknown/release/drill_wasm.wasm");

/** The dictionary the engine spells words with, gzipped. */
const DICTIONARY_PATH = join(ROOT, "vendor/chimera-vocal-synth/public/data/cmudict.txt.gz");

/** The build of the engine, as `npm run build:wasm` runs it. */
const BUILD_COMMAND = [
  "cargo",
  "build",
  "--manifest-path",
  "crates/Cargo.toml",
  "-p",
  "drill-wasm",
  "--target",
  "wasm32-unknown-unknown",
  "--release",
];

/** The body the words are spoken in: the male preset. */
const BODY = { female: 0, child: 0 };

/** How long a held phone is held: the length the dump held them at. */
const HOLD_SECONDS = 1.2;

/** The wasm module's exports: the C ABI the adapter speaks. */
interface DrillExports {
  memory: WebAssembly.Memory;
  drill_alloc(size: number): number;
  drill_free(ptr: number, size: number): void;
  drill_call(ptr: number, len: number): number;
  drill_result_ptr(): number;
  drill_result_len(): number;
}

/**
 * The engine, opened and given its dictionary — once per process.
 *
 * THE PROMISE IS KEPT, NOT THE RESULT: the dictionary is 3.3 MB of text and the engine is opened
 * once, so the tests that ask it for a word's data share one engine and one dictionary.
 */
let opened: Promise<DrillExports> | null = null;

/** A word's track, once it has been asked for. */
const tracks = new Map<string, Promise<Trajectory>>();

/** A word's holds, once they have been asked for. */
const heldPhones = new Map<string, Promise<Map<number, SustainedPhone>>>();

/** The engine, ready to be asked. */
function engine(): Promise<DrillExports> {
  opened ??= open();
  return opened;
}

/** Open the engine and install the dictionary it speaks with. */
async function open(): Promise<DrillExports> {
  const exports = await instantiate();
  ask(exports, {
    fn: "dictionary_load",
    text: gunzipSync(readFileSync(DICTIONARY_PATH)).toString("utf8"),
  });
  return exports;
}

/** Load the built engine, building it first if it is not there. */
async function instantiate(): Promise<DrillExports> {
  if (!existsSync(WASM_PATH)) build();
  const { instance } = await WebAssembly.instantiate(readFileSync(WASM_PATH), {});
  return instance.exports as unknown as DrillExports;
}

/**
 * Build the engine, because it is not there.
 *
 * THE COMMAND IS THE ONE THE PROJECT ALREADY HAS: `npm run build:wasm` runs exactly this, so a
 * test that needs the engine never depends on a build artefact the project does not build.
 */
function build(): void {
  try {
    execFileSync(BUILD_COMMAND[0], BUILD_COMMAND.slice(1), {
      cwd: ROOT,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
    });
  } catch (error) {
    const stderr = (error as { stderr?: string }).stderr ?? "";
    throw new Error(
      `the engine is not built and could not be built: ${stderr.trim()}\n` +
        "build it with: npm run build:wasm " +
        `(${BUILD_COMMAND.join(" ")})`,
    );
  }
}

/**
 * Ask the engine something, and read its answer.
 *
 * THE MEMORY IS RE-CREATED EVERY CALL: growing the module's memory detaches every typed array that
 * was looking at it, so the answer is read only after the call has returned.
 */
function ask(exports: DrillExports, request: unknown): unknown {
  const bytes = new TextEncoder().encode(JSON.stringify(request));
  const ptr = exports.drill_alloc(bytes.length);
  new Uint8Array(exports.memory.buffer, ptr, bytes.length).set(bytes);
  const code = exports.drill_call(ptr, bytes.length);
  exports.drill_free(ptr, bytes.length);

  const length = exports.drill_result_len();
  const text = length
    ? new TextDecoder().decode(
        new Uint8Array(exports.memory.buffer, exports.drill_result_ptr(), length),
      )
    : "";
  const value: unknown = text ? JSON.parse(text) : undefined;
  if (code !== 0) {
    const message =
      value && typeof value === "object" && "error" in value
        ? String((value as { error: unknown }).error)
        : text;
    throw new Error(message);
  }
  return value;
}

/**
 * How long a test may take.
 *
 * THE ENGINE IS SLOW, AND THESE TESTS ASK IT FOR REAL RENDERS: a word is a trajectory plus one
 * held phone per phone, and a held phone is a second of voice through a simulated airway — about
 * a second of work in the browser's WebAssembly. A test that checks a whole word therefore spends
 * several seconds inside the engine, and Bun's five-second default is shorter than the work.
 */
export const TEST_TIMEOUT_MS = 60_000;

/**
 * A word's track: the plan, the audio and the mouth's frames, as the engine rendered them.
 *
 * IT IS THE ENGINE'S OWN ANSWER: the plan and the frames come out of the same render, so they
 * cannot disagree about what was said.
 */
export function track(word: string): Promise<Trajectory> {
  const cached = tracks.get(word);
  if (cached) return cached;
  const asked = engine().then(
    (exports) =>
      ask(exports, { fn: "word_trajectory", word, body: BODY, rate: 1 }) as Trajectory,
  );
  tracks.set(word, asked);
  return asked;
}

/**
 * A word's holds: every phone of the word, held open, keyed by the phone's index.
 *
 * THE NUMBER OF PHONES COMES FROM THE PLAN: the track says how many phones the word has, and the
 * held phone is asked for one index at a time — the way the dump enumerated them.
 */
export function holds(word: string): Promise<Map<number, SustainedPhone>> {
  const cached = heldPhones.get(word);
  if (cached) return cached;
  const asked = (async (): Promise<Map<number, SustainedPhone>> => {
    const exports = await engine();
    const { spec } = await track(word);
    const map = new Map<number, SustainedPhone>();
    for (let index = 0; index < spec.phonemes.length; index++) {
      map.set(
        index,
        ask(exports, {
          fn: "word_sustain",
          word,
          body: BODY,
          phoneIndex: index,
          seconds: HOLD_SECONDS,
        }) as SustainedPhone,
      );
    }
    return map;
  })();
  heldPhones.set(word, asked);
  return asked;
}
