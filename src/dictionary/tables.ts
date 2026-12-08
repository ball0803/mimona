/**
 * The corpus's own tables: the collections in the order the contract lists them, the contexts an
 * attempt can be made in, and the limits the screen asks the corpus with.
 *
 * WHY THEY ARE IN ONE PLACE AND NOT IN THE CALLERS: a limit or an order that is written twice is
 * a limit or an order that will drift, and the screen's honesty depends on the collection order
 * and the context names being the contract's (§5.3 of the dictionary contract).
 */

import type { CollectionId } from "./contract";

/* ------------------------------------------------------------------ the tables */

/** The six collections, in the order the contract lists them. */
export const COLLECTION_ORDER: readonly CollectionId[] = [
  "problematic",
  "low_score",
  "phone",
  "improved",
  "due",
  "bookmarked",
];

/** What each context is called, as the learner reads it. */
export const CONTEXT_LABEL: Readonly<Record<string, string>> = {
  conversation: "Conversation",
  reading: "Reading",
  lesson: "Lesson",
  manual: "Manual",
};

/** How many words the list asks for. */
export const LIST_LIMIT = 200;

/** How many words a lookup asks for, to find the corpus's own word by its text. */
export const LOOKUP_LIMIT = 500;

/**
 * The language the screen saves a looked-up word in.
 *
 * IT IS THE PACK'S LANGUAGE: the English pack is the only one that ships, and the phone's identity
 * is the pack's key ([[lat.md/product/decisions]] → *D13*).
 */
export const LANGUAGE = "en-US";

/** How many recurring sounds the detector shows. */
export const RECURRING_LIMIT = 12;

/** How many words that are due are listed. */
export const DUE_LIMIT = 20;

/**
 * The body the reference audio is rendered in.
 *
 * IT IS THE ENGINE'S ADULT MALE — the body the drill's own default is — and the screen says so
 * beside the audio, because a reference in an unnamed voice is not a reference.
 */
export const REFERENCE_BODY = { female: 0, child: 0 };
