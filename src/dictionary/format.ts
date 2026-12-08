/**
 * The screen's own formatting: how a moment, a collection, a sound and a score read to the
 * learner.
 *
 * THE HONESTY RULES LIVE HERE AND IN THE TABLES THEY READ. A null score is shown with its reason
 * and never as a zero, intelligibility answers "was it understood?" and is never a score, and a
 * reference is named with the distribution it came from — so every one of these functions says
 * what it is, and what it is not ([[lat.md/agents/agent-rules]]).
 */

import type {
  CollectionId,
  CollectionSummary,
  IntelligibilityRow,
  ListWordsInput,
  PhoneReference,
  WordRecord,
  WordSummary,
} from "./contract";
import { COLLECTION_ORDER, CONTEXT_LABEL, LIST_LIMIT } from "./tables";

/* ------------------------------------------------------------------ the helpers */

/** A number the engine refused to give, in words. */
export function reason(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return String(error);
}

/** The end of an exhaustive switch: a case the cases above did not cover. */
export function assertNever(value: never): never {
  throw new Error(`the dictionary met a case it does not know: ${String(value)}`);
}

/** Whether an id is one of the six the contract names. */
export function isKnownCollection(id: string): id is CollectionId {
  return COLLECTION_ORDER.some((known) => known === id);
}

/**
 * The collections, in the contract's order.
 *
 * THE IDS ARE THE CONTRACT, NOT THE ORDER THEY ARRIVE IN: the corpus answers with all six and
 * their counts, and the screen shows them in the order the contract lists them, so the queue
 * reads the same way every time. A collection the corpus adds that the contract does not name
 * still shows, after the six.
 */
export function orderedCollections(list: readonly CollectionSummary[]): readonly CollectionSummary[] {
  const byId = new Map(list.map((entry) => [entry.id, entry]));
  const ordered: CollectionSummary[] = [];
  for (const id of COLLECTION_ORDER) {
    const found = byId.get(id);
    if (found !== undefined) ordered.push(found);
  }
  for (const entry of list) {
    if (!isKnownCollection(entry.id)) ordered.push(entry);
  }
  return ordered;
}

/** What a collection is, in words: the query the corpus runs, said to the learner. */
export function collectionQuery(id: CollectionId): string {
  switch (id) {
    case "problematic":
      return "the latest attempt had a sound below the correctness floor";
    case "low_score":
      return "the mean overall is below the floor, over two attempts or more";
    case "phone":
      return "the word holds a sound you have a problem with";
    case "improved":
      return "the latest attempt is better than the first, and still below the ceiling";
    case "due":
      return "the word's review is due";
    case "bookmarked":
      return "you bookmarked the word yourself";
    default:
      return assertNever(id);
  }
}

/** A moment, as the learner reads it: the day and the hour, in UTC. */
export function moment(ms: number): string {
  const iso = new Date(ms).toISOString();
  return `${iso.slice(0, 10)} ${iso.slice(11, 16)} UTC`;
}

/** The latest overall, as the list shows it: a measurement with its name, or the absence of one. */
export function overallText(overall: number | null): string {
  if (overall === null) return "no score yet";
  return `overall ${overall.toFixed(2)}`;
}

/** The trend, as the list shows it: the change since the first attempt. */
export function trendText(trend: number | null): string {
  if (trend === null) return "no trend yet";
  const sign = trend > 0 ? "+" : "";
  return `${sign}${trend.toFixed(2)} since the first attempt`;
}

/** The failing sounds of the latest attempt, by their stable id. */
export function failingText(phones: readonly string[]): string {
  if (phones.length === 0) return "no failing sounds";
  return `failing: ${phones.join(", ")}`;
}

/** What the context of an attempt is called. */
export function contextLabel(kind: string): string {
  return CONTEXT_LABEL[kind] ?? kind;
}

/**
 * Whether the attempt was understood.
 *
 * IT IS NOT A SCORE AND THE SCREEN SAYS SO: intelligibility answers "was it understood?" and
 * nothing else, so it is never shown beside a pronunciation score as though the two were the same
 * quantity ([[lat.md/agents/agent-rules]] → *Never grade pronunciation on ASR text*).
 */
export function intelligibilityText(row: IntelligibilityRow): string {
  const heard = row.understood ? "it was understood" : "it was not understood";
  return `${heard} (${row.source}) — this says whether it was understood, not how it was pronounced`;
}

/** The distribution a score was made against, in one line. */
export function referenceText(reference: PhoneReference): string {
  const parts: string[] = [reference.source];
  if (reference.speakers !== null && reference.speakers !== undefined) {
    parts.push(`${reference.speakers} speakers`);
  }
  if (reference.version !== null && reference.version !== undefined) {
    parts.push(`norms ${reference.version}`);
  }
  return parts.join(" · ");
}

/**
 * The plan's own IPA, with the primary stress marked.
 *
 * THE CORE'S OWN RULE, MIRRORED: `target::stress_marked_ipa` marks the stress before a phone that
 * carries the primary stress, and a diphthong is one syllable, so the second half of the diphthong
 * does not get a second mark — "right" reads `ɹˈaɪt`, not `ɹˈaˈɪt`. The learner is shown this
 * string, so the content and the engine have to agree about it.
 */
export function stressMarkedIpa(phonemes: readonly { readonly ipa: string; readonly stress: number | null; readonly kind: string }[]): string {
  let out = "";
  let afterStressedVowel = false;
  for (const phone of phonemes) {
    const stressed = phone.stress === 1;
    if (stressed && !afterStressedVowel) out += "ˈ";
    out += phone.ipa;
    afterStressedVowel = stressed && phone.kind === "vowel";
  }
  return out;
}

/**
 * Whether the learner store is under this screen.
 *
 * THE BRIDGE HAS TWO FACES, and the dictionary needs the one with the store behind it.
 *
 * - The app's bridge is Tauri's: the runtime injects it, and the learner store is behind it.
 * - The preview's bridge is the drill's own Rust core, compiled to WebAssembly and installed over
 *   `window.__TAURI_INTERNALS__` by `src/dev/wasmEngine.ts`. It answers the engine's commands and
 *   refuses every other one — and there is no store behind it: the app's sessions live in the
 *   learner store, and the browser preview has no store.
 *
 * So `Boolean(window.__TAURI_INTERNALS__)` is true in both runtimes, and the screen does not
 * pretend the name can tell them apart. The bridge's own face can: Tauri's carries the runtime's
 * callback machinery, and the preview's engine bridge is a plain object with one method.
 */
export function storeIsBehind(): boolean {
  const internals = window.__TAURI_INTERNALS__;
  if (!internals) return false;
  return "transformCallback" in internals || "convertFileSrc" in internals;
}

/** The corpus's list call, with the filters that are set and nothing else. */
export function listInput(filters: {
  readonly language: string | null;
  readonly collection: CollectionId | null;
  readonly phoneId: string | null;
  readonly query: string;
}): ListWordsInput {
  const input: {
    language?: string;
    collection?: CollectionId;
    phoneId?: string;
    query?: string;
    limit?: number;
  } = {};
  if (filters.language !== null) input.language = filters.language;
  if (filters.collection !== null) input.collection = filters.collection;
  if (filters.phoneId !== null) input.phoneId = filters.phoneId;
  if (filters.query !== "") input.query = filters.query;
  input.limit = LIST_LIMIT;
  return input;
}

/** The languages the corpus holds, as the filters offer them. */
export function mergeLanguages(known: readonly string[], words: readonly WordSummary[]): readonly string[] {
  const all = new Set<string>(known);
  for (const word of words) all.add(word.language);
  return [...all].sort();
}

/**
 * The IPA of a phone, by its stable id, from the word's own pronunciations.
 *
 * THE ID IS NOT THE IPA: the corpus names a phone by a stable key and shows it by its IPA, and a
 * key on its own ("en-US.vowel.ʌ") means nothing to a learner. So the record's own readings are
 * the dictionary that turns one into the other.
 */
export function ipaOfPhone(record: WordRecord, phoneId: string): string | null {
  for (const variant of record.variants) {
    for (const phone of variant.phones) {
      if (phone.phoneId === phoneId) return phone.ipa;
    }
  }
  return null;
}
