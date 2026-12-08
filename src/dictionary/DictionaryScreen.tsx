import { useId, useRef, useState } from "react";
import { Screen } from "@chimera/ui";
import { invoke } from "@tauri-apps/api/core";
import { play, wake } from "@chimera/transport";
import type { CollectionId, WordRow, WordSummary } from "./contract";
import { DICTIONARY_COMMANDS } from "./contract";
import { CollectionsBar } from "./collectionsBar";
import { ImportChoicePanel } from "./importChoices";
import { WordListPanel } from "./wordListPanel";
import { WordRecordPanel } from "./wordRecordPanel";
import { useCorpusReads } from "./corpusReads";
import { isKnownCollection, reason, storeIsBehind } from "./format";
import { LANGUAGE, LOOKUP_LIMIT } from "./tables";
import "./dictionary.css";

/**
 * The personal pronunciation dictionary — the learner's word corpus, seen.
 *
 * THE SCREEN IS THREE REGIONS. The collections — the six of the practice queue, each a query over
 * the corpus and a filter on the list. The word list — the corpus itself, searched by text and
 * filtered by language and by phone. And the word record — one word's pronunciations, its
 * reference audio, the sound-level breakdown of its latest attempt, every attempt it has, and
 * what to practise next.
 *
 * THERE IS NO SCORE TO SHOW, AND THE SCREEN SAYS SO. The scoring service does not exist and the
 * native-speaker norms do not exist either, so nothing has been compared against a native speaker
 * and every score in the corpus is null. A null score is shown with its reason, never as a zero
 * and never as a bare percentage; what the screen shows instead is the *measurement* — what the
 * learner produced against the target's phone sequence ([[lat.md/agents/agent-rules]] → *Every
 * score names a measurement and a reference*).
 *
 * THE IPA ON SCREEN IS THE PLAN'S. The reference audio is rendered by the engine, and the reading
 * shown with it is the plan the engine planned — the planner expands symbols before it renders
 * them, so a spelling-to-sound guess would show a phone the engine never produced.
 *
 * THE SCREEN READS THE CORPUS, AND WRITES ONE THING: the reading the learner chooses when an
 * import could not map a word to one phone. That choice is the learner's own, not a measurement —
 * saving an attempt is still the drill's job, and this surface writes no score.
 */

/* ------------------------------------------------------------------ the screen */

export default function DictionaryScreen(props: {
  onPractice?: (word: string) => void;
}) {
  const inApp = storeIsBehind();

  const searchId = useId();
  const languageId = useId();

  const [collection, setCollection] = useState<CollectionId | null>(null);
  const [query, setQuery] = useState("");
  const [language, setLanguage] = useState<string | null>(null);
  const [phoneId, setPhoneId] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);

  const [selected, setSelected] = useState<{ readonly id: string | null; readonly text: string } | null>(null);
  const [confirming, setConfirming] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [reload, setReload] = useState(0);
  const [opening, setOpening] = useState<string | null>(null);
  const intent = useRef(0);
  const saveInFlight = useRef(false);

  const {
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
  } = useCorpusReads({ inApp, language, collection, phoneId, query, selected, reload });

  /** Whether an open or a save is in flight: the list waits while one is. */
  const busy = opening !== null || saving;

  /** Choose a collection, or let it go again. */
  const chooseCollection = (id: string): void => {
    if (!isKnownCollection(id)) return;
    if (id === "phone" && phoneId === null) {
      setNote("Choose a recurring sound below first: that collection is a filter on a sound.");
      return;
    }
    setNote(null);
    setCollection(collection === id ? null : id);
  };

  /** Choose a recurring sound: it filters the list, and it is the `phone` collection. */
  const choosePhone = (id: string): void => {
    setNote(null);
    if (phoneId === id) {
      setPhoneId(null);
      setCollection((current) => (current === "phone" ? null : current));
      return;
    }
    setPhoneId(id);
    setCollection("phone");
  };

  /** Play the reference audio through the app's one transport. */
  const playReference = (): void => {
    wake();
    if (!audio) return;
    void play({ samples: audio.samples, sampleRate: audio.sampleRate }).catch((error: unknown) => {
      setAudioError(reason(error));
    });
  };

  /**
   * The learner's answer to a reading: the one they picked is written as the word's.
   *
   * The corpus answers it in one act, so the screen asks again for what is waiting rather than
   * guessing that the choice is gone.
   */
  const confirmChoice = (choiceId: string, index: number): void => {
    setConfirming(choiceId);
    setNote(null);
    void invoke(DICTIONARY_COMMANDS.confirmImportChoice, {
      input: { choiceId, index },
    })
      .then(() => {
        setConfirming(null);
        setReload((count) => count + 1);
      })
      .catch((error: unknown) => {
        setConfirming(null);
        setNote(`The reading could not be stored: ${reason(error)}`);
      });
  };

  /**
   * The corpus's own word for a typed text, if the corpus holds one.
   *
   * THE LIST IS ASKED WITHOUT THE SCREEN'S FILTERS: the language, the collection and the sound
   * can hide a word the corpus holds, so the lookup asks for the word itself — in the pack's
   * language, matched exactly and trimmed. One resolver, so opening and saving agree on what
   * "the same word" means.
   */
  const resolveExactWord = (word: string): Promise<WordSummary | null> => {
    const wanted = word.trim().toLowerCase();
    return invoke<WordSummary[]>(DICTIONARY_COMMANDS.listWords, {
      input: { query: word.trim(), language: LANGUAGE, limit: LOOKUP_LIMIT },
    }).then((found) => {
      const exact = found.find(
        (candidate) =>
          candidate.language === LANGUAGE && candidate.text.trim().toLowerCase() === wanted,
      );
      return exact ?? null;
    });
  };

  /**
   * Open a typed word: the corpus's own word if it holds one, the engine's lookup if it does not.
   *
   * THE LAST ASK WINS: every ask takes a number, and an answer that arrives after a newer ask is
   * dropped, so a slow answer cannot replace a word the learner has since chosen.
   */
  const openLookedUpWord = (word: string): void => {
    const token = intent.current + 1;
    intent.current = token;
    setOpening(word);
    void resolveExactWord(word)
      .then((existing) => {
        if (intent.current !== token) return;
        setSelected(
          existing === null ? { id: null, text: word } : { id: existing.id, text: existing.text },
        );
      })
      .catch((error: unknown) => {
        if (intent.current !== token) return;
        setNote(`The word could not be opened: ${reason(error)}`);
      })
      .finally(() => {
        if (intent.current !== token) return;
        setOpening(null);
      });
  };

  /**
   * Keep a looked-up word: it enters the corpus with the engine's own reading.
   *
   * THE CORPUS'S OWN WORD WINS: the store has no upsert, so a word it already holds is the same
   * word and is selected rather than written a second time. The reading is the engine's own, and
   * a word the engine could not render is saved without one rather than with a dash.
   */
  const saveLookedUpWord = (word: string, ipa: string | null): void => {
    if (saveInFlight.current) return;
    saveInFlight.current = true;
    const token = intent.current + 1;
    intent.current = token;
    setSaving(true);
    setOpening(null);
    setNote(null);
    void resolveExactWord(word)
      .then((existing) => {
        if (intent.current !== token) return undefined;
        if (existing !== null) {
          setSelected({ id: existing.id, text: existing.text });
          setSaving(false);
          return undefined;
        }
        const input: { text: string; language: string; reason: string; ipa?: string } = {
          text: word,
          language: LANGUAGE,
          reason: "manual",
        };
        if (ipa !== null) input.ipa = ipa;
        return invoke<WordRow>(DICTIONARY_COMMANDS.saveWord, { input }).then((saved) => {
          if (intent.current !== token) return undefined;
          setSelected({ id: saved.id, text: saved.text });
          setSaving(false);
          setReload((count) => count + 1);
          return undefined;
        });
      })
      .catch((error: unknown) => {
        if (intent.current !== token) return;
        setSaving(false);
        setNote(`The word could not be saved: ${reason(error)}`);
      })
      .finally(() => {
        saveInFlight.current = false;
      });
  };

  /* the browser preview has no store: the screen says so, and does not pretend to be empty */
  if (!inApp) {
    return (
      <div className="dict">
        <Screen
          title="Dictionary"
          sub="The browser preview"
          className="dict-preview-screen"
          label="The personal pronunciation dictionary"
        >
          <div className="dict-preview">
            <p className="dict-preview-title">The dictionary needs the app</p>
            <p className="dict-preview-text">
              The corpus lives in the learner store, and the browser preview has no store: the app's
              sessions live there, and the preview keeps its own in a thread-local. So there is
              nothing to read here — not an empty dictionary, an unreachable one. Open the desktop
              app to see the words you have saved.
            </p>
          </div>
        </Screen>
      </div>
    );
  }

  return (
    <div className="dict">
      <CollectionsBar
        collections={collections}
        collectionsError={collectionsError}
        collection={collection}
        note={note}
        chooseCollection={chooseCollection}
      />

      <ImportChoicePanel
        choices={choices}
        choicesError={choicesError}
        confirming={confirming}
        onConfirm={confirmChoice}
      />

      <div className="dict-wall">
        <WordListPanel
          words={words}
          wordsError={wordsError}
          languages={languages}
          mastery={mastery}
          masteryError={masteryError}
          due={due}
          dueError={dueError}
          query={query}
          language={language}
          phoneId={phoneId}
          selected={selected}
          opening={opening}
          busy={busy}
          searchId={searchId}
          languageId={languageId}
          setQuery={setQuery}
          setLanguage={setLanguage}
          setSelected={setSelected}
          choosePhone={choosePhone}
          onOpenLookup={openLookedUpWord}
        />

        <WordRecordPanel
          selected={selected}
          record={record}
          recordError={recordError}
          schedule={schedule}
          scheduleError={scheduleError}
          audio={audio}
          audioError={audioError}
          rendering={rendering}
          playReference={playReference}
          onPractice={props.onPractice}
          onSave={saveLookedUpWord}
          saving={saving}
        />
      </div>
    </div>
  );
}
