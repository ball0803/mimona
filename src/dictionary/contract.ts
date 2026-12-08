/**
 * The dictionary contract: the learner corpus's shapes, mirrored in the app's TypeScript.
 *
 * WHY A MIRROR AND NOT AN IMPORT: the corpus is Rust — `src-tauri/src/dictionary.rs` — and the app
 * cannot import Rust. So the shapes are declared here, field for field, and the two are written
 * against the same document (§5 of the dictionary contract). This file is the **only** place the
 * app's TypeScript knows what a word is: the screen reads these types and nothing else, so a
 * change in the corpus's contract is a change here, in one file, and it cannot drift quietly.
 *
 * THE JSON IS camelCase: serde renames the corpus's fields, and the arguments of the Tauri
 * commands are camelCase on the JavaScript side — Tauri v2 takes the argument names as they are
 * written here, so `invoke("list_words", { input: { collection: "due", limit: 50 } })` is the call.
 *
 * THE COMMAND NAMES ARE HERE AND NOT AT THE CALL SITES: the screen asks the corpus by name, and
 * the names live in one place where a rename is one edit rather than a search.
 *
 * NOTHING HERE INVENTS A SCORE. Every score in these shapes is nullable, and a null carries a
 * reason: the scoring service does not exist and the native-speaker norms do not exist either, so
 * a word's overall is null today and the screen says so rather than showing a zero
 * ([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*).
 */

import type { Plan } from "../exercise/contract";

/* ------------------------------------------------------------------ *
 * The practice queue's collections.
 * ------------------------------------------------------------------ */

/**
 * The six collections of the practice queue.
 *
 * THEY ARE QUERIES, NOT TAGS: each id names a question the corpus asks of itself, and the ids are
 * the contract (§5.3). `phone` is the odd one — it filters on a *phone*, so it only means
 * something once a phone has been chosen.
 */
export type CollectionId =
  | "problematic"
  | "low_score"
  | "phone"
  | "improved"
  | "due"
  | "bookmarked";

/** One collection of the practice queue. */
export interface CollectionSummary {
  /** the collection's id — one of the six */
  readonly id: string;
  /** the name shown to the learner */
  readonly label: string;
  /** how many words are in it */
  readonly count: number;
}

/* ------------------------------------------------------------------ *
 * The word, as the list shows it.
 * ------------------------------------------------------------------ */

/** A word, as the list shows it. */
export interface WordSummary {
  readonly id: string;
  readonly text: string;
  readonly language: string;
  readonly accent: string | null;
  readonly ipa: string | null;
  readonly syllables: string | null;
  /** the latest attempt's overall, when the word has one */
  readonly overall: number | null;
  /** the overall at the first attempt, when the word has one */
  readonly firstOverall: number | null;
  /** latest minus first */
  readonly trend: number | null;
  readonly attempts: number;
  readonly bookmarked: boolean;
  readonly lastSeenMs: number | null;
  /** when the word is next due */
  readonly dueAtMs: number | null;
  /** the failing phones of the latest attempt, by their stable id */
  readonly problemPhones: readonly string[];
}

/**
 * A word, as it is stored.
 *
 * IT IS WHAT `save_word` ANSWERS WITH: the corpus writes the row and hands it back, so the app
 * takes the id and the text from the corpus's own answer rather than assuming them
 * ([[lat.md/specs/dictionary-contract]] → §5).
 */
export interface WordRow {
  readonly id: string;
  readonly text: string;
  readonly language: string;
  /** why the word was saved: assessment | lesson | manual | import */
  readonly reason: string;
  /** the import that added the word, when it came from one */
  readonly sourceImport: string | null;
  /** whether the learner bookmarked the word */
  readonly bookmarked: boolean;
  /** when the word was saved, in milliseconds since the epoch */
  readonly createdAtMs: number;
}

/** One pronunciation of a word. */
export interface WordVariantRow {
  readonly id: string;
  readonly accent: string;
  readonly ipa: string;
  readonly syllables: string | null;
  readonly primaryVariant: boolean;
  /** the ordered phones, each with its stable id and its IPA */
  readonly phones: readonly WordPhoneRow[];
}

/** One phone of a word's pronunciation. */
export interface WordPhoneRow {
  readonly position: number;
  /** the pack's stable key — never the IPA */
  readonly phoneId: string;
  /** the IPA representation */
  readonly ipa: string;
  readonly kind: string | null;
}

/** One attempt of a word, as the record shows it. */
export interface WordAttemptRow {
  readonly attemptId: string;
  readonly createdAtMs: number;
  /** conversation | reading | lesson | manual */
  readonly contextKind: string;
  readonly contextRef: string | null;
  readonly overall: number | null;
  readonly hasRecording: boolean;
  /** the scorecard's confidence, when the provider reported one */
  readonly confidence: number | null;
  /** what could not be judged */
  readonly limitations: readonly string[];
  /** whether the attempt was understood at all */
  readonly intelligibility: IntelligibilityRow | null;
}

/**
 * Whether the attempt was understood at all.
 *
 * IT IS NOT A SCORE: it answers "was it understood?" and nothing else, so the screen never shows
 * it beside a pronunciation score as though the two were the same quantity
 * ([[lat.md/agents/agent-rules]] → *Never grade pronunciation on ASR text*).
 */
export interface IntelligibilityRow {
  readonly understood: boolean;
  readonly source: string;
}

/**
 * The native-speaker distribution one phone's measurements are compared against.
 *
 * IT MAY BE ABSENT AND IT MAY BE NULL: the Rust type is `Option<PhoneReference>`, and the mirror
 * of the scorecard declares the same field non-optional — which is wrong, and a null reference
 * would crash the screen that reads it. So it is declared as it is: optional, and nullable.
 */
export interface PhoneReference {
  /** where the reference comes from — "tsp" for the reference corpus */
  readonly source: string;
  /** the native median duration, in seconds */
  readonly durationMedianS: number | null;
  /** the native duration spread, in seconds */
  readonly durationSdS: number | null;
  /** the native median F1, in Hz */
  readonly f1MedianHz: number | null;
  /** the native F1 spread, in Hz */
  readonly f1SdS: number | null;
  /** how many speakers the distribution is made of */
  readonly speakers?: number | null;
  /** the version of the norms the distribution comes from */
  readonly version?: string | null;
}

/** One phone's assessment inside one attempt. */
export interface PhoneAssessmentRow {
  readonly position: number;
  readonly phoneId: string;
  readonly ipa: string;
  readonly kind: string | null;
  readonly correctness: number | null;
  readonly accuracy: number | null;
  readonly fluency: number | null;
  readonly completeness: number | null;
  readonly prosody: number | null;
  /** why each null score is null */
  readonly reasons: Readonly<Record<string, string>>;
  /**
   * The distribution this phone's scores were made against, when the provider named one.
   *
   * OPTIONAL AND NULLABLE, because the Rust type is an `Option` (§9.8). The contract's §5.2 does
   * not list the field, so today it arrives absent — and an absent reference is shown as an
   * absent reference, never as a zero and never as an invented distribution.
   */
  readonly reference?: PhoneReference | null;
}

/** A whole word's record. */
export interface WordRecord {
  readonly word: WordSummary;
  readonly variants: readonly WordVariantRow[];
  readonly attempts: readonly WordAttemptRow[];
  /** the per-phone assessment of the latest attempt */
  readonly phones: readonly PhoneAssessmentRow[];
  /** what to work on, derived from the failing phones */
  readonly recommendations: readonly string[];
}

/* ------------------------------------------------------------------ *
 * The recurring-problem detector, and the schedule.
 * ------------------------------------------------------------------ */

/** The mastery of one phone, across the words that contain it. */
export interface PhoneMasteryRow {
  readonly language: string;
  readonly phoneId: string;
  readonly ipa: string;
  readonly attempts: number;
  readonly scored: number;
  readonly mean: number | null;
  readonly last: number | null;
  /** how many saved words contain this phone — the recurring-problem signal */
  readonly words: number;
}

/** When a word is next due. */
export interface ScheduleRow {
  readonly wordId: string;
  readonly dueAtMs: number;
  readonly intervalDays: number;
  /** the rule that scheduled it, stated to the learner */
  readonly rule: string;
  readonly lastPracticedMs: number | null;
}

/** A word that is due. */
export interface ScheduledWordRow {
  readonly wordId: string;
  readonly text: string;
  readonly language: string;
  readonly dueAtMs: number;
  readonly intervalDays: number;
  readonly rule: string;
}

/* ------------------------------------------------------------------ *
 * The readings waiting for the learner.
 * ------------------------------------------------------------------ */

/**
 * One reading the learner may confirm.
 *
 * IT IS NOT A MEASUREMENT: it is a reading the platform could not map to one phone, named so the
 * learner can choose it — the stored value is the one they chose
 * ([[lat.md/plans/platform-roadmap]] → *P5.9*).
 */
export interface ChoiceReading {
  /** the reading, as IPA */
  readonly ipa: string;
  /** the ordered phones, each with its stable id and its IPA */
  readonly phones: readonly ChoicePhone[];
}

/** One phone of a candidate reading. */
export interface ChoicePhone {
  /** the pack's stable key — never the IPA */
  readonly phoneId: string;
  /** the IPA representation */
  readonly ipa: string;
}

/** A word whose reading is waiting for the learner. */
export interface PendingChoice {
  readonly id: string;
  /** the import that raised it */
  readonly importId: string;
  readonly word: string;
  readonly language: string;
  readonly accent: string | null;
  readonly syllables: string | null;
  /** the readings it may be read as */
  readonly alternatives: readonly ChoiceReading[];
}

/** What the app hands the store to confirm a reading. */
export interface ConfirmChoiceInput {
  /** the choice the learner is answering */
  readonly choiceId: string;
  /** which of the alternatives they picked */
  readonly index: number;
}

/* ------------------------------------------------------------------ *
 * The commands' arguments (§5.1).
 * ------------------------------------------------------------------ */

/** What the app asks for when it lists words. */
export interface ListWordsInput {
  readonly language?: string;
  /**
   * The collection to filter by — one of the six ids.
   *
   * The corpus takes a plain string here; the app only ever sends one of the six.
   */
  readonly collection?: CollectionId;
  readonly phoneId?: string;
  readonly query?: string;
  readonly limit?: number;
}

/** What the app hands the store to save a word. */
export interface SaveWordInput {
  /** the word as written */
  readonly text: string;
  /** the language the word is in */
  readonly language: string;
  /** why the word is being saved: assessment | lesson | manual | import */
  readonly reason: string;
  /** the accent, when the word's pronunciation is accent-specific */
  readonly accent?: string;
  /** the reading, when the caller already has one */
  readonly ipa?: string;
  /** the syllable breakdown, when the caller has one */
  readonly syllables?: string;
  /** the import that added this word, when it came from one */
  readonly sourceImport?: string;
}

/**
 * The context an attempt was made in.
 *
 * `contextKind` is the corpus's own string, so it is a string here and not a union: the column
 * carries `conversation | reading | lesson | manual`, and a kind the app does not know is shown as
 * the corpus wrote it rather than dropped.
 */
export interface LinkAttemptInput {
  readonly attemptId: string;
  readonly wordId: string;
  readonly contextKind: string;
  readonly contextRef?: string;
}

/* ------------------------------------------------------------------ *
 * The commands.
 * ------------------------------------------------------------------ */

/**
 * The corpus's commands, as the app calls them.
 *
 * THE NAMES ARE THE CONTRACT'S: the Rust functions are `save_word`, `list_words` and so on, and
 * Tauri v2 registers a command under the name it is declared with. The arguments are camelCase
 * because Tauri v2 takes the argument names as they are written here.
 */
export const DICTIONARY_COMMANDS = {
  saveWord: "save_word",
  listWords: "list_words",
  wordRecord: "word_record",
  practiceCollections: "practice_collections",
  recurringPhones: "recurring_phones",
  scheduleWord: "schedule_word",
  dueWords: "due_words",
  linkAttempt: "link_attempt",
  pendingImportChoices: "pending_import_choices",
  confirmImportChoice: "confirm_import_choice",
} as const;

/**
 * The engine's command for the reference audio.
 *
 * IT IS THE ENGINE'S OWN PATH, the one the drill uses: the word is planned and rendered by the
 * core, so the audio the learner hears and the IPA the screen shows come from the same plan. A
 * spelling-to-sound guess would show a phone the engine never produced, so the plan is asked for
 * and its own IPA is shown.
 */
export const ENGINE_COMMANDS = {
  renderTarget: "render_target",
} as const;

/**
 * A planned target with its audio: the engine's `render_target` answer.
 *
 * THE PLAN IS THE ENGINE'S: the planner expands the symbols before it renders them, so the IPA
 * this carries is what the engine actually produced.
 */
export interface RenderedTarget {
  readonly spec: Plan;
  readonly samples: number[];
  readonly sampleRate: number;
}
