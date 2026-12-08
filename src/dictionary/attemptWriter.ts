/**
 * Writing the drill's attempt to the learner store.
 *
 * WHY THE HELPER LIVES HERE: the drill is vendored ([[lat.md/architecture/drill-surface]] → *Reuse
 * ledger*), and the vendored tree must not know how the app's store works. So the knowledge of how
 * an attempt is written stays in the app's tree, and the drill asks this helper for it.
 *
 * WHAT IT WRITES, IN ORDER: the word the learner practised — created once, and reused after that —
 * the attempt itself (the word, the focus, the body, the target's version, when it was made, and
 * the learner's own WAV), and the link from that attempt to the word it was about.
 *
 * NO SCORE IS INVENTED: the drill's measurement is against the model's own target and not against
 * a native speaker's norms ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]), and the
 * scoring service is not built ([[lat.md/specs/scoring-spec]]). So the attempt is written with no
 * scorecard: the store keeps the evidence, and the score stays absent.
 *
 * THE BROWSER PREVIEW HAS NO STORE: the preview answers the engine's commands and refuses the rest
 * ([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]), so the write is skipped there
 * and the drill is left exactly as it was.
 *
 * IT IS SELF-CONTAINED ON PURPOSE: the vendored tree imports this file, so it must not reach into
 * the app's other modules — the Rust shapes are mirrored here instead of imported, the way every
 * app-side mirror of a Rust shape is written ([[lat.md/architecture/store]] → *The commands*).
 */
// @lat: [[lat.md/architecture/store]]
import { invoke } from "@tauri-apps/api/core";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: {
      invoke: (cmd: string, args?: Record<string, unknown>, options?: unknown) => Promise<unknown>;
    };
  }
}

/**
 * The language the drill practises in.
 *
 * The corpus is keyed by language, and the phone inventory it resolves a pronunciation against is
 * the English one, so the words the drill writes are English words.
 */
const LANGUAGE = "en-US";

/**
 * Why the word is being saved.
 *
 * The drill is the learner practising a word of their own choosing: it is not a lesson's word and
 * not an import's, so it is saved by hand — the same reason as a word the learner types into the
 * dictionary, and the same context its attempts are linked with.
 */
const WORD_REASON = "manual";

/** The context a drill attempt is made in. */
const DRILL_CONTEXT = "manual";

/** How many words the lookup for an existing word asks for. */
const LOOKUP_LIMIT = 50;

/** How many bytes are turned into characters at a time, when a recording is encoded. */
const CHUNK = 0x8000;

/**
 * What the drill measured, as the helper is handed it.
 *
 * Every field is what the drill already knows: the word, the phone the item was about, the body
 * the target was rendered with, the target contract's version, the engine's own reading of the
 * word, and the learner's own capture.
 */
export interface DrillAttempt {
  /** the word the learner was asked to say */
  readonly word: string;
  /** the phone the item was about, when it was about one */
  readonly focus: string | null;
  /** the body the target was rendered with, named the way the app names bodies */
  readonly body: string;
  /** the target contract's version */
  readonly targetVersion: number;
  /** the engine's own reading of the word, when the attempt has one */
  readonly ipa: string | null;
  /** the learner's own capture, as a WAV file */
  readonly recording: Blob | null;
}

/** What became of the write. */
export interface AttemptWrite {
  /** whether the attempt reached the store */
  readonly written: boolean;
  /** the attempt's id, when it was written */
  readonly attemptId: string | null;
  /** the word the attempt is about, when it was written */
  readonly wordId: string | null;
  /** why the attempt was not written, when it was not */
  readonly reason: string | null;
}

/**
 * What the store takes when it records an attempt.
 *
 * THE MIRROR OF THE STORE'S OWN INPUT, and it is spelled in camelCase because the store's input is
 * (`deny_unknown_fields`, so a field that is not named here is refused by the store).
 */
interface AttemptInput {
  /** the word the learner was asked to say */
  readonly word: string;
  /** the phone the item was about */
  readonly focus: string | null;
  /** the body the target was rendered for */
  readonly body: string;
  /** the target contract's version */
  readonly targetVersion: number;
  /** when the attempt was made, in milliseconds since the epoch */
  readonly createdAtMs: number;
  /** the recording, when the attempt has one */
  readonly recording: { readonly wavBase64: string } | null;
}

/** The attempt, as the store returns it. */
interface AttemptRow {
  /** the attempt's id */
  readonly id: string;
}

/** What the store takes when it saves a word. */
interface SaveWordInput {
  /** the word as written */
  readonly text: string;
  /** the language the word is in */
  readonly language: string;
  /** why the word is being saved */
  readonly reason: string;
  /** the reading, when the caller already has one */
  readonly ipa?: string;
}

/** The word, as the store returns it. */
interface WordRow {
  /** the word's id */
  readonly id: string;
}

/** One word of the corpus, as the store lists it. */
interface WordSummary {
  /** the word's id */
  readonly id: string;
  /** the word as written */
  readonly text: string;
}

/**
 * The words this session has already written, by their text.
 *
 * THE SAME WORD IS ONE WORD: the store's `save_word` always writes a new row, so without this the
 * learner who practises the same word twice would get two rows of it — and the corpus is a
 * dictionary, not a log of drills.
 */
const wordIds = new Map<string, string>();

/**
 * Write the drill's attempt to the store.
 *
 * IT NEVER THROWS: the drill has already done its work by the time this is called, and a store
 * that cannot be reached must not take the drill's screen down with it. So the write reports what
 * happened, and the drill carries on.
 *
 * @param attempt what the drill measured
 * @returns whether the attempt reached the store, and why it did not when it did not
 */
export async function writeDrillAttempt(attempt: DrillAttempt): Promise<AttemptWrite> {
  const word = attempt.word.trim();
  if (!word) return notWritten("the attempt names no word");
  if (!storeIsBehind()) return notWritten("the browser preview has no store");

  try {
    const wordId = await ensureWord(word, attempt.ipa);
    const recording = attempt.recording ? { wavBase64: await wavBase64(attempt.recording) } : null;
    const input: AttemptInput = {
      word,
      focus: attempt.focus,
      body: attempt.body,
      targetVersion: attempt.targetVersion,
      createdAtMs: Date.now(),
      recording,
    };
    const row = await invoke<AttemptRow>("record_attempt", { input });
    await invoke("link_attempt", {
      attemptId: row.id,
      wordId,
      contextKind: DRILL_CONTEXT,
      contextRef: null,
    });
    return { written: true, attemptId: row.id, wordId, reason: null };
  } catch (error) {
    return notWritten(reasonOf(error));
  }
}

/**
 * The word the attempt is about, written once and reused after that.
 *
 * @param text the word as written
 * @param ipa the engine's own reading of the word, when there is one
 * @returns the word's id
 */
async function ensureWord(text: string, ipa: string | null): Promise<string> {
  const cached = wordIds.get(text);
  if (cached) return cached;

  const existing = await findWord(text);
  if (existing) {
    wordIds.set(text, existing);
    return existing;
  }

  const input: SaveWordInput = {
    text,
    language: LANGUAGE,
    reason: WORD_REASON,
    ...(ipa ? { ipa } : {}),
  };
  const row = await invoke<WordRow>("save_word", { input });
  wordIds.set(text, row.id);
  return row.id;
}

/**
 * The corpus's own word with this text, when it holds one.
 *
 * THE STORE HAS NO UPSERT, so the word is looked for before it is written: a word the learner
 * already saved is the same word, and the store's list is asked for it by text.
 *
 * @param text the word as written
 * @returns the word's id, or null when the corpus holds no such word
 */
async function findWord(text: string): Promise<string | null> {
  const words = await invoke<WordSummary[]>("list_words", {
    input: { language: LANGUAGE, query: text, limit: LOOKUP_LIMIT },
  });
  const wanted = text.toLowerCase();
  for (const word of words) {
    if (word.text.trim().toLowerCase() === wanted) return word.id;
  }
  return null;
}

/**
 * The recording, as base64 of the whole WAV file.
 *
 * THE FILE, NOT ITS SAMPLES: the store reads the WAV header for the sample rate and the duration,
 * so what crosses the bridge is the file the learner's voice is in.
 *
 * @param blob the learner's own capture
 * @returns the file's bytes, base64 encoded
 */
async function wavBase64(blob: Blob): Promise<string> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let binary = "";
  for (let at = 0; at < bytes.length; at += CHUNK) {
    const slice = bytes.subarray(at, Math.min(at + CHUNK, bytes.length));
    binary += Array.from(slice, (byte) => String.fromCharCode(byte)).join("");
  }
  return btoa(binary);
}

/**
 * Whether the learner store is behind this screen.
 *
 * THE BRIDGE HAS TWO FACES: the app's bridge is Tauri's and carries the runtime's callback
 * machinery, and the preview's engine bridge is a plain object with one method and no store behind
 * it ([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]). So the name of the internals
 * cannot tell them apart, and the bridge's own face can.
 *
 * THE NAMES ARE READ THROUGH A WIDENED TYPE, and not through a cast: the global declaration of
 * `__TAURI_INTERNALS__` names the one method every bridge has, so the runtime's own machinery is
 * not on it, and the check below has to look at what is actually there.
 */
function storeIsBehind(): boolean {
  const internals: Record<string, unknown> | undefined = window.__TAURI_INTERNALS__;
  if (!internals) return false;
  return "transformCallback" in internals || "convertFileSrc" in internals;
}

/** A write that did not happen, and the reason why. */
function notWritten(reason: string): AttemptWrite {
  return { written: false, attemptId: null, wordId: null, reason };
}

/** What an error says, as a string. */
function reasonOf(error: unknown): string {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return String(error);
}
