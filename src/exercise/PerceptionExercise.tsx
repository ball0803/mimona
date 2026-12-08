import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Chip, Screen } from "@chimera/ui";
import { play, stop, wake } from "@chimera/transport";
import type {
  Choice,
  ExerciseSession,
  PerceptionAnswer,
  PerceptionExercise,
  PerceptionItem,
  PerceptionKind,
  PerceptionRun,
  PlanPhoneme,
  StimulusTrajectory,
} from "./contract";
import "./hear.css";

/**
 * The perception template — "Hear it": the learner listens and says which one they heard.
 *
 * THE SCREEN HAS NO MICROPHONE AND NO SCORECARD. A discrimination exercise measures whether the
 * learner *heard* a difference; the five sub-scores describe the learner's own production. So
 * this surface neither records nor scores: it plays the engine's audio, takes a choice, and
 * hands the run to the core, which scores it and stores it ([[lat.md/architecture/exercise-runtime]]).
 *
 * THE ANSWER FOLLOWS WHAT WAS PLAYED. An item holds its stimuli and its options apart, with a
 * map `stimulusOptions` from each stimulus to the option that names it. The screen plays one
 * member of a pair — WHICH member is chosen at run time, so the position cannot be learned —
 * shuffles the options on screen, and reports the option's index in the item's own order. The
 * core scores the run against that.
 *
 * THE IPA ON SCREEN IS THE PLAN'S. The plan the engine rendered says what it actually produced;
 * a spelling-to-sound guess would show a phone the engine never made. The rule is the core's
 * own `target::stress_marked_ipa`, mirrored here: the phones in order, with the primary stress
 * marked before the phone that carries it.
 */

/** What each kind of perception exercise is called in the picker. */
const KIND_LABEL: Record<PerceptionKind, string> = {
  minimal_pair: "Minimal pairs",
  pronunciation_choice: "Which pronunciation",
  prosody_choice: "Stress and syllables",
};

/** One presentation of an item: the options in the order they are shown, and the stimulus played. */
interface Presentation {
  itemId: string;
  /** the option indices, in the order they appear on screen */
  order: number[];
  /** the index of the stimulus that is played */
  play: number;
}

/** The item's own answer, shown the moment the learner commits. */
interface Verdict {
  /** the option the learner chose, in the item's own order */
  choice: number;
  correct: boolean;
}

/** A number the engine refused to give, in words. */
function reason(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return String(error);
}

/** The options in a new order, every time. */
function shuffledOrder(count: number): number[] {
  const order = Array.from({ length: count }, (_, i) => i);
  for (let i = order.length - 1; i > 0; i -= 1) {
    const j = Math.floor(Math.random() * (i + 1));
    const a = order[i];
    const b = order[j];
    if (a === undefined || b === undefined) continue;
    order[i] = b;
    order[j] = a;
  }
  return order;
}

/**
 * Which member of the item is played.
 *
 * A pair's member is chosen at run time, not declared in the content: a learner who always hears
 * the first word learns the position, not the sound. An item with one stimulus always plays it.
 */
function playedStimulus(item: PerceptionItem): number {
  if (item.stimuli.length <= 1) return 0;
  return Math.floor(Math.random() * item.stimuli.length);
}

/** The presentation of an item: the options in a new order, and a member of the pair to play. */
function present(item: PerceptionItem): Presentation {
  return {
    itemId: item.id,
    order: shuffledOrder(item.options.length),
    play: playedStimulus(item),
  };
}

/**
 * The plan's IPA, with the primary stress marked.
 *
 * THE CORE'S OWN RULE, MIRRORED: `target::stress_marked_ipa` marks the stress before a phone that
 * carries the primary stress, and a diphthong is ONE syllable, so the second half of the diphthong
 * does not get a second mark — "right" reads `ɹˈaɪt`, not `ɹˈaˈɪt`. The two must agree, because
 * the learner is shown this string and the content claims another one.
 */
function stressMarkedIpa(phonemes: readonly PlanPhoneme[]): string {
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
 * The accuracy as a percentage.
 *
 * The core's accuracy is a fraction, the same convention as the scorecard's sub-scores. A value
 * above 1 is taken as a percentage already, so a core that reports 0–100 is not shown as 8500%.
 */
function percent(fraction: number): string {
  const value = fraction > 1 ? fraction : fraction * 100;
  return `${Math.round(value)}%`;
}

export default function PerceptionExercise() {
  const [exercises, setExercises] = useState<PerceptionExercise[] | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  const [exercise, setExercise] = useState<PerceptionExercise | null>(null);
  const [index, setIndex] = useState(0);
  const [presentation, setPresentation] = useState<Presentation | null>(null);

  const [track, setTrack] = useState<StimulusTrajectory | null>(null);
  const [stimulusError, setStimulusError] = useState<string | null>(null);
  const [rendering, setRendering] = useState(false);
  const [heard, setHeard] = useState(false);
  const [attempt, setAttempt] = useState(0);

  const [answers, setAnswers] = useState<PerceptionAnswer[]>([]);
  const [verdict, setVerdict] = useState<Verdict | null>(null);
  const [skipped, setSkipped] = useState<string[]>([]);

  const [run, setRun] = useState<PerceptionRun | null>(null);
  const [runError, setRunError] = useState<string | null>(null);
  const [sessions, setSessions] = useState<ExerciseSession[] | null>(null);
  const [sessionsError, setSessionsError] = useState<string | null>(null);

  /** The item on screen. */
  const item = exercise?.items[index] ?? null;

  /**
   * Whether the item's options can be told apart by their labels alone.
   *
   * A reading choice offers the same word twice — "read" as /ɹˈɛd/ and "read" as /ɹˈid/ — so the
   * option's own IPA is what tells the two apart. Where the labels are distinct on their own,
   * the IPA is left out of the button and appears with the answer.
   */
  const labelsDistinct = ((): boolean => {
    if (!item) return true;
    const labels = item.options.map((option) => option.label);
    return new Set(labels).size === labels.length;
  })();

  /** The index of the option the played stimulus names — the answer the core scores against. */
  const answeredIndex = ((): number | null => {
    if (!item || !presentation) return null;
    return item.stimulusOptions[presentation.play] ?? null;
  })();

  /** The option the played stimulus names. */
  const answered: Choice | null =
    answeredIndex === null ? null : (item?.options[answeredIndex] ?? null);

  useEffect(() => {
    let cancelled = false;
    invoke<PerceptionExercise[]>("perception_exercises")
      .then((list) => {
        if (cancelled) return;
        setExercises(list);
        setLoadError(null);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setLoadError(reason(error));
      });
    return () => {
      cancelled = true;
    };
  }, []);

  /**
   * The stimulus's track: the engine's audio and the plan that made it.
   *
   * The sound is stopped when the item changes, so a stimulus never carries over into the next
   * question. A stimulus the engine refuses is reported, not hidden: the screen says what went
   * wrong and offers to try again or to move on.
   */
  useEffect(() => {
    if (!exercise || !presentation) return;
    const current = exercise.items.find((i) => i.id === presentation.itemId);
    const stimulus = current?.stimuli[presentation.play];
    if (!current || !stimulus) {
      setStimulusError("this item has no stimulus to play");
      setRendering(false);
      return;
    }
    let cancelled = false;
    setTrack(null);
    setStimulusError(null);
    setHeard(false);
    setRendering(true);
    invoke<StimulusTrajectory>("stimulus_trajectory", {
      kind: stimulus.kind,
      value: stimulus.value,
      body: stimulus.body,
    })
      .then((rendered) => {
        if (cancelled) return;
        setTrack(rendered);
        setRendering(false);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setStimulusError(reason(error));
        setRendering(false);
      });
    return () => {
      cancelled = true;
      stop();
    };
  }, [exercise, presentation, attempt]);

  /** Start an exercise from its first item, with a fresh shuffle and a fresh member to play. */
  const start = (chosen: PerceptionExercise): void => {
    const first = chosen.items[0];
    setExercise(chosen);
    setIndex(0);
    setAnswers([]);
    setVerdict(null);
    setSkipped([]);
    setRun(null);
    setRunError(null);
    setSessions(null);
    setSessionsError(null);
    setTrack(null);
    setStimulusError(null);
    setHeard(false);
    setAttempt(0);
    setPresentation(first ? present(first) : null);
  };

  /** Play the stimulus through the app's one transport. */
  const playStimulus = (): void => {
    wake();
    if (!track) return;
    void play({ samples: track.samples, sampleRate: track.sampleRate }).catch((error: unknown) => {
      setStimulusError(reason(error));
    });
    setHeard(true);
  };

  /** Commit an answer: the option's index in the item's own order, and what was played. */
  const choose = (optionIndex: number): void => {
    if (!item || !presentation || verdict) return;
    const answer = item.stimulusOptions[presentation.play];
    setVerdict({ choice: optionIndex, correct: answer === optionIndex });
    setAnswers((previous) => [
      ...previous,
      { itemId: item.id, play: presentation.play, choice: optionIndex },
    ]);
  };

  /**
   * Hand the run to the core.
   *
   * The core scores the run and stores the session; the summary is what it returns. If it
   * refuses the run, the reason is shown — a run that was not recorded is never reported as one
   * that was.
   */
  const finish = async (): Promise<void> => {
    if (!exercise) return;
    setRunError(null);
    // THE RUN COVERS THE ITEMS THAT WERE ANSWERED: an item whose stimulus the engine could not
    // play was never really asked, so it is not in the run — and the screen says how many were
    // left out, so nothing is dropped quietly. The core refuses a run with an unanswered item,
    // and it is right to.
    const answeredItems = exercise.items.filter((item) =>
      answers.some((answer) => answer.itemId === item.id),
    );
    if (answeredItems.length === 0) {
      setRun(null);
      setRunError("no item could be played, so there was nothing to score");
      return;
    }
    const asked: PerceptionExercise = { ...exercise, items: answeredItems };
    try {
      const recorded = await invoke<PerceptionRun>("record_exercise_session", {
        exercise: asked,
        answers,
      });
      setRun(recorded);
    } catch (error: unknown) {
      setRun(null);
      setRunError(reason(error));
      return;
    }
    try {
      const stored = await invoke<ExerciseSession[]>("list_exercise_sessions", { limit: 5 });
      setSessions(stored);
      setSessionsError(null);
    } catch (error: unknown) {
      setSessions(null);
      setSessionsError(reason(error));
    }
  };

  /** The next item, or the run's summary when the last one is answered. */
  const next = (): void => {
    if (!exercise) return;
    const at = index + 1;
    const following = exercise.items[at];
    if (!following) {
      void finish();
      return;
    }
    setIndex(at);
    setVerdict(null);
    setPresentation(present(following));
  };

  /** An item whose stimulus could not be rendered: it is left out of the run, and said so. */
  const skip = (): void => {
    if (!item) return;
    setSkipped((previous) => (previous.includes(item.id) ? previous : [...previous, item.id]));
    next();
  };

  const total = exercise?.items.length ?? 0;
  const saved = sessions?.find((session) => session.exerciseId === run?.exerciseId);

  return (
    <div className="hear">
      <div className="hear-picker">
        <div className="hear-picker-row" role="radiogroup" aria-label="Exercise">
          <span className="hear-picker-label">Exercise</span>
          {exercises?.map((ex) => (
            <Chip
              key={ex.id}
              className="hear-chip"
              toggle={false}
              role="radio"
              aria-checked={exercise?.id === ex.id}
              on={exercise?.id === ex.id}
              title={ex.instruction}
              onClick={() => start(ex)}
            >
              {KIND_LABEL[ex.kind]}
            </Chip>
          ))}
          {exercises === null && !loadError && <span className="hear-picker-note">Loading…</span>}
        </div>
        {loadError && (
          <p className="act-error hear-error">
            The exercises could not be loaded: {loadError}
          </p>
        )}
      </div>

      <div className="hear-wall">
        <Screen
          title="Hear it"
          sub={exercise ? KIND_LABEL[exercise.kind] : "No exercise"}
          className="hear-stage"
          label="The item: the prompt, the sound to play, and the options"
        >
          <div className="hear-stage-body">
            {!exercise && !loadError && (
              <p className="hear-waiting">Choose an exercise to begin.</p>
            )}
            {exercise && item && (
              <>
                <p className="hear-progress">
                  Item {index + 1} of {total}
                </p>
                <p className="hear-prompt">{item.prompt}</p>
                <div className="hear-actions">
                  <button
                    type="button"
                    className="act-primary"
                    onClick={playStimulus}
                    disabled={!track || rendering}
                  >
                    <span className="act-icon play" aria-hidden="true" />
                    {rendering ? "Rendering…" : heard ? "Play again" : "Play"}
                  </button>
                  {stimulusError && (
                    <p className="act-error hear-error">
                      The engine could not play this stimulus: {stimulusError}
                    </p>
                  )}
                </div>
                {stimulusError && (
                  <div className="hear-actions">
                    <button type="button" className="chip" onClick={() => setAttempt((n) => n + 1)}>
                      Try again
                    </button>
                    <button type="button" className="chip" onClick={skip}>
                      Skip this item
                    </button>
                  </div>
                )}
                <div className="hear-options" role="group" aria-label="Options">
                  {presentation?.order.map((optionIndex) => {
                    const option = item.options[optionIndex];
                    if (!option) return null;
                    const isChosen = verdict?.choice === optionIndex;
                    const isCorrect = verdict !== null && answeredIndex === optionIndex;
                    return (
                      <button
                        key={option.id}
                        type="button"
                        className={`chip hear-option${isCorrect ? " is-correct" : ""}${isChosen && !isCorrect ? " is-missed" : ""}`}
                        onClick={() => choose(optionIndex)}
                        disabled={verdict !== null || stimulusError !== null}
                        aria-pressed={verdict !== null ? isChosen : undefined}
                      >
                        <span className="hear-option-label">{option.label}</span>
                        {!labelsDistinct ? (
                          <span className="hear-option-ipa"> {option.ipa}</span>
                        ) : null}
                      </button>
                    );
                  })}
                </div>
                {verdict && (
                  <div className="hear-feedback" role="status">
                    <p className={`hear-verdict${verdict.correct ? " is-right" : " is-wrong"}`}>
                      {verdict.correct ? "Right" : "Not this time"}
                    </p>
                    <dl className="hear-facts">
                      <div className="hear-fact">
                        <dt>You heard</dt>
                        <dd>
                          {answered ? answered.label : "—"}
                          {answered && answered.ipa !== answered.label ? (
                            <span className="hear-ipa"> {answered.ipa}</span>
                          ) : null}
                        </dd>
                      </div>
                      <div className="hear-fact">
                        <dt>You chose</dt>
                        <dd>{item.options[verdict.choice]?.label ?? "—"}</dd>
                      </div>
                      {track && (
                        <div className="hear-fact">
                          <dt>The plan reads</dt>
                          <dd className="hear-ipa">{stressMarkedIpa(track.spec.phonemes)}</dd>
                        </div>
                      )}
                    </dl>
                    {item.contrast && (
                      <p className="hear-note">
                        <b>Contrast</b> {item.contrast}
                      </p>
                    )}
                    {item.explain && (
                      <p className="hear-note">
                        <b>Why</b> {item.explain}
                      </p>
                    )}
                    <button type="button" className="chip hear-next" onClick={next}>
                      {index + 1 >= total ? "See the run" : "Next"}
                    </button>
                  </div>
                )}
              </>
            )}
          </div>
        </Screen>

        <Screen
          title="Run"
          sub={run ? `${run.correct} of ${run.total}` : exercise ? `Item ${index + 1} of ${total}` : "Idle"}
          className="hear-run"
          label="The run: what was asked, and how it went"
        >
          <div className="hear-run-body">
            {runError && (
              <p className="act-error hear-error">
                The core refused the run, so nothing was saved: {runError}
              </p>
            )}
            {!run && !runError && exercise && (
              <>
                <p className="hear-instruction">{exercise.instruction}</p>
                <p className="hear-note hear-note-quiet">
                  A listening exercise measures whether you heard the difference. It is not a
                  pronunciation score, and it does not touch the scorecard.
                </p>
                {skipped.length > 0 && (
                  <p className="hear-note hear-note-quiet">
                    {skipped.length} item{skipped.length === 1 ? "" : "s"} could not be played, so{" "}
                    {skipped.length === 1 ? "it has" : "they have"} no answer.
                  </p>
                )}
              </>
            )}
            {run && (
              <>
                <p className="hear-summary-score">
                  {run.correct} of {run.total} right
                </p>
                <p className="hear-summary-accuracy">Accuracy {percent(run.accuracy)}</p>
                <p className="hear-summary-saved">The run was saved.</p>
                {saved && (
                  <p className="hear-summary-session">
                    Session {saved.id} · {saved.at}
                  </p>
                )}
                {sessionsError && (
                  <p className="act-error hear-error">
                    The saved runs could not be read back: {sessionsError}
                  </p>
                )}
                <ul className="hear-summary-items">
                  {run.items.map((result, at) => (
                    <li key={result.itemId} className={result.correct ? "is-right" : "is-wrong"}>
                      Item {at + 1}: {result.correct ? "right" : "not this time"}
                    </li>
                  ))}
                </ul>
                <button
                  type="button"
                  className="chip hear-next"
                  onClick={() => {
                    if (exercise) start(exercise);
                  }}
                >
                  Run it again
                </button>
              </>
            )}
          </div>
        </Screen>
      </div>
    </div>
  );
}
