/**
 * The corpus's answers: the four reads the dictionary makes, and what they answer with.
 *
 * WHY THE READS LIVE HERE AND NOT IN THE SCREEN: every read is a question asked over Tauri, with
 * a cancellation flag and an error that is a string — four of them, each with its own shape and
 * its own limits. Keeping them here keeps the screen about the learner, and keeps the wiring in
 * one place ([[lat.md/architecture/platform-target]] → *Layer 5*).
 */

import { useEffect, useState, type Dispatch, type SetStateAction } from "react";
import { invoke } from "@tauri-apps/api/core";
import { stop } from "@chimera/transport";
import {
  DICTIONARY_COMMANDS,
  ENGINE_COMMANDS,
  type CollectionId,
  type CollectionSummary,
  type PhoneMasteryRow,
  type PendingChoice,
  type RenderedTarget,
  type ScheduleRow,
  type ScheduledWordRow,
  type WordRecord,
  type WordSummary,
} from "./contract";
import { listInput, mergeLanguages, orderedCollections, reason } from "./format";
import { DUE_LIMIT, RECURRING_LIMIT, REFERENCE_BODY } from "./tables";

/**
 * What the corpus answered, and the error it answered with.
 *
 * EVERY ANSWER IS NULLABLE AND EVERY ERROR IS A STRING: nothing here is invented, and a read that
 * failed says so instead of showing an empty answer as though it were the truth.
 */
export interface CorpusReads {
  /** the six collections, and their counts */
  readonly collections: readonly CollectionSummary[] | null;
  /** why the collections could not be read */
  readonly collectionsError: string | null;
  /** the words the list shows */
  readonly words: readonly WordSummary[] | null;
  /** why the words could not be read */
  readonly wordsError: string | null;
  /** the languages the corpus holds */
  readonly languages: readonly string[];
  /** the recurring sounds, and how many words hold each */
  readonly mastery: readonly PhoneMasteryRow[] | null;
  /** why the recurring sounds could not be read */
  readonly masteryError: string | null;
  /** the words that are due */
  readonly due: readonly ScheduledWordRow[] | null;
  /** why the words that are due could not be read */
  readonly dueError: string | null;
  /** the selected word's record */
  readonly record: WordRecord | null;
  /** why the record could not be read */
  readonly recordError: string | null;
  /** the readings waiting for the learner to choose one */
  readonly choices: readonly PendingChoice[] | null;
  /** why the waiting readings could not be read */
  readonly choicesError: string | null;
  /** when the selected word is next due */
  readonly schedule: ScheduleRow | null;
  /** why the schedule could not be read */
  readonly scheduleError: string | null;
  /** the engine's rendering of the selected word */
  readonly audio: RenderedTarget | null;
  /** why the reference could not be rendered */
  readonly audioError: string | null;
  /** whether the reference is still being rendered */
  readonly rendering: boolean;
  /** the reference's own error, when the transport fails to play it */
  readonly setAudioError: Dispatch<SetStateAction<string | null>>;
}

/**
 * The corpus's answers, for the filters the screen currently holds.
 *
 * THE FILTERS ARE THE SCREEN'S, because the panels change them: the list is asked for again
 * whenever one of them changes, and the word's record and its reference are asked for whenever
 * the chosen word changes.
 */
export function useCorpusReads(filters: {
  /** whether the learner store is under this screen */
  readonly inApp: boolean;
  /** the language the list is filtered by */
  readonly language: string | null;
  /** the collection the list is filtered by */
  readonly collection: CollectionId | null;
  /** the sound the list is filtered by */
  readonly phoneId: string | null;
  /** the text the learner is searching for */
  readonly query: string;
  /** the word whose record is shown — a looked-up word has no id until it is saved */
  readonly selected: { readonly id: string | null; readonly text: string } | null;
  /** how many times the one-off reads are asked for again */
  readonly reload: number;
}): CorpusReads {
  const { inApp, language, collection, phoneId, query, selected, reload } = filters;

  const [collections, setCollections] = useState<readonly CollectionSummary[] | null>(null);
  const [collectionsError, setCollectionsError] = useState<string | null>(null);

  const [words, setWords] = useState<readonly WordSummary[] | null>(null);
  const [wordsError, setWordsError] = useState<string | null>(null);
  const [languages, setLanguages] = useState<readonly string[]>([]);

  const [mastery, setMastery] = useState<readonly PhoneMasteryRow[] | null>(null);
  const [masteryError, setMasteryError] = useState<string | null>(null);

  const [due, setDue] = useState<readonly ScheduledWordRow[] | null>(null);
  const [dueError, setDueError] = useState<string | null>(null);

  const [record, setRecord] = useState<WordRecord | null>(null);
  const [recordError, setRecordError] = useState<string | null>(null);
  const [choices, setChoices] = useState<readonly PendingChoice[] | null>(null);
  const [choicesError, setChoicesError] = useState<string | null>(null);
  const [schedule, setSchedule] = useState<ScheduleRow | null>(null);
  const [scheduleError, setScheduleError] = useState<string | null>(null);

  const [audio, setAudio] = useState<RenderedTarget | null>(null);
  const [audioError, setAudioError] = useState<string | null>(null);
  const [rendering, setRendering] = useState(false);

  /* the collections, the recurring sounds and the words that are due: read once */
  useEffect(() => {
    if (!inApp) return;
    let cancelled = false;
    invoke<CollectionSummary[]>(DICTIONARY_COMMANDS.practiceCollections)
      .then((list) => {
        if (cancelled) return;
        setCollections(orderedCollections(list));
        setCollectionsError(null);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setCollectionsError(reason(error));
      });
    invoke<PhoneMasteryRow[]>(DICTIONARY_COMMANDS.recurringPhones, { limit: RECURRING_LIMIT })
      .then((list) => {
        if (cancelled) return;
        setMastery(list);
        setMasteryError(null);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setMasteryError(reason(error));
      });
    invoke<ScheduledWordRow[]>(DICTIONARY_COMMANDS.dueWords, { limit: DUE_LIMIT })
      .then((list) => {
        if (cancelled) return;
        setDue(list);
        setDueError(null);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setDueError(reason(error));
      });
    invoke<PendingChoice[]>(DICTIONARY_COMMANDS.pendingImportChoices)
      .then((list) => {
        if (cancelled) return;
        setChoices(list);
        setChoicesError(null);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setChoicesError(reason(error));
      });
    return () => {
      cancelled = true;
    };
  }, [inApp, reload]);

  /* the word list: asked for again whenever a filter changes, and again after a word is saved */
  useEffect(() => {
    if (!inApp) return;
    let cancelled = false;
    const input = listInput({ language, collection, phoneId, query });
    invoke<WordSummary[]>(DICTIONARY_COMMANDS.listWords, { input })
      .then((list) => {
        if (cancelled) return;
        setWords(list);
        setWordsError(null);
        setLanguages((previous) => mergeLanguages(previous, list));
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setWords(null);
        setWordsError(reason(error));
      });
    return () => {
      cancelled = true;
    };
  }, [inApp, language, collection, phoneId, query, reload]);

  /* the word's record, and when it is next due — a looked-up word has neither until it is saved */
  useEffect(() => {
    if (!inApp) return;
    if (selected === null || selected.id === null) {
      setRecord(null);
      setRecordError(null);
      setSchedule(null);
      setScheduleError(null);
      return;
    }
    let cancelled = false;
    setRecord(null);
    setRecordError(null);
    setSchedule(null);
    setScheduleError(null);
    invoke<WordRecord>(DICTIONARY_COMMANDS.wordRecord, { wordId: selected.id })
      .then((found) => {
        if (cancelled) return;
        setRecord(found);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setRecordError(reason(error));
      });
    invoke<ScheduleRow>(DICTIONARY_COMMANDS.scheduleWord, { wordId: selected.id })
      .then((found) => {
        if (cancelled) return;
        setSchedule(found);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setScheduleError(reason(error));
      });
    return () => {
      cancelled = true;
    };
  }, [inApp, selected]);

  /* the reference audio: the engine's own plan and its own rendering of the word */
  useEffect(() => {
    if (!inApp || selected === null) return;
    let cancelled = false;
    setAudio(null);
    setAudioError(null);
    setRendering(true);
    invoke<RenderedTarget>(ENGINE_COMMANDS.renderTarget, {
      word: selected.text,
      body: REFERENCE_BODY,
    })
      .then((rendered) => {
        if (cancelled) return;
        setAudio(rendered);
        setRendering(false);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setAudioError(reason(error));
        setRendering(false);
      });
    return () => {
      cancelled = true;
      stop();
    };
  }, [inApp, selected]);

  return {
    collections,
    collectionsError,
    words,
    wordsError,
    languages,
    mastery,
    masteryError,
    due,
    dueError,
    record,
    recordError,
    choices,
    choicesError,
    schedule,
    scheduleError,
    audio,
    audioError,
    rendering,
    setAudioError,
  };
}
