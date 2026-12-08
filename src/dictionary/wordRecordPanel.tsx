import { Screen } from "@chimera/ui";
import { ipaOfPhone, moment, overallText, stressMarkedIpa, trendText } from "./format";
import { LookupRegions } from "./lookupRegions";
import { RecordRegions } from "./recordRegions";
import type { RenderedTarget, ScheduleRow, WordRecord } from "./contract";

/**
 * The word record: one word's pronunciations, its reference audio, the sound-level breakdown of
 * its latest attempt, every attempt it has, and what to practise next.
 *
 * THERE IS NO SCORE TO SHOW, AND THE RECORD SAYS SO: the scoring service does not exist and the
 * native-speaker norms do not exist either, so nothing has been compared against a native
 * speaker. What the record shows instead is the *measurement* — what the learner produced against
 * the target's phone sequence — and the reference each number was made against
 * ([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*).
 */
export function WordRecordPanel(props: {
  /** the word that is chosen — a looked-up word has no id until it is saved */
  readonly selected: { readonly id: string | null; readonly text: string } | null;
  /** the word's own record, when it has been read */
  readonly record: WordRecord | null;
  /** why the record could not be read */
  readonly recordError: string | null;
  /** when the word is next due */
  readonly schedule: ScheduleRow | null;
  /** why the schedule could not be read */
  readonly scheduleError: string | null;
  /** the engine's rendering of the word, when it has one */
  readonly audio: RenderedTarget | null;
  /** why the reference could not be rendered */
  readonly audioError: string | null;
  /** whether the reference is still being rendered */
  readonly rendering: boolean;
  /** play the reference audio through the app's one transport */
  readonly playReference: () => void;
  /** the learner chose to practise this word; the shell hands it to the drill */
  readonly onPractice: ((word: string) => void) | undefined;
  /** the learner chose to keep a looked-up word; the corpus writes it with the engine's reading */
  readonly onSave: ((word: string, ipa: string | null) => void) | undefined;
  /** whether the word is being saved */
  readonly saving: boolean;
}) {
  const {
    selected,
    record,
    recordError,
    schedule,
    scheduleError,
    audio,
    audioError,
    rendering,
    playReference,
  } = props;
  const engineIpa = audio === null ? null : stressMarkedIpa(audio.spec.phonemes);
  // THE RECORD SHOWN IS THE ONE OF THE WORD CHOSEN: a record that belongs to another word — the
  // one that was open a moment ago — is not shown under this one.
  const shown =
    record !== null && selected !== null && selected.id !== null && record.word.id === selected.id
      ? record
      : null;
  const due =
    schedule !== null && selected !== null && selected.id !== null && schedule.wordId === selected.id
      ? schedule
      : null;
  const recommendations =
    shown === null
      ? []
      : shown.recommendations.length > 0
        ? shown.recommendations
        : shown.word.problemPhones.map((id) => {
            const ipa = ipaOfPhone(shown, id);
            return `Work on ${ipa === null ? id : `/${ipa}/`}: it failed on the last attempt, so it is the sound to drill.`;
          });
  return (
    <Screen
      title="Word"
      sub={selected === null ? "Nothing selected" : (shown?.word.text ?? selected.text)}
      className="dict-record"
      label="The word's record: its pronunciations, its reference audio, the sound-level breakdown, its practice history and what to practise next"
    >
      <div className="dict-record-body">
        {selected === null && (
          <p className="dict-waiting">Choose a word to see its record.</p>
        )}
        {recordError && (
          <p className="act-error dict-error">The record could not be read: {recordError}</p>
        )}

        {selected !== null && selected.id === null && (
          <LookupRegions
            word={selected.text}
            audio={audio}
            audioError={audioError}
            rendering={rendering}
            playReference={playReference}
            planIpa={engineIpa}
            onPractice={props.onPractice}
            onSave={props.onSave}
            saving={props.saving}
          />
        )}

        {shown !== null && (
          <>
            <div className="dict-record-head">
              <h3 className="dict-record-word">{shown.word.text}</h3>
              {shown.word.ipa && <span className="dict-record-ipa">{shown.word.ipa}</span>}
            </div>

            <dl className="dict-facts">
              <div className="dict-fact">
                <dt>Language</dt>
                <dd>{shown.word.language}</dd>
              </div>
              <div className="dict-fact">
                <dt>Attempts</dt>
                <dd>{shown.word.attempts}</dd>
              </div>
              <div className="dict-fact">
                <dt>Last seen</dt>
                <dd>
                  {shown.word.lastSeenMs === null ? "never" : moment(shown.word.lastSeenMs)}
                </dd>
              </div>
              <div className="dict-fact">
                <dt>Overall</dt>
                <dd>{overallText(shown.word.overall)}</dd>
              </div>
              <div className="dict-fact">
                <dt>Trend</dt>
                <dd>{trendText(shown.word.trend)}</dd>
              </div>
              <div className="dict-fact">
                <dt>Next review</dt>
                <dd>{due === null ? "not scheduled" : moment(due.dueAtMs)}</dd>
              </div>
            </dl>

            <p className="dict-note">
              <b>Score</b>
              {shown.word.overall === null
                ? "There is no score, and that is not a zero. The scoring service does not exist and the native-speaker norms do not exist either, so nothing has been compared against a native speaker. What is below is the measurement: what you produced against the target's phone sequence."
                : "The overall is the mean of the five sub-scores over the sounds that were assessed. The reference each of them was made against is named below."}
            </p>
            {scheduleError && (
              <p className="act-error dict-error">The schedule could not be read: {scheduleError}</p>
            )}
            {due !== null && (
              <p className="dict-note">
                <b>Review</b>
                {due.rule} · every {due.intervalDays}{" "}
                {due.intervalDays === 1 ? "day" : "days"}
              </p>
            )}

            <RecordRegions
              record={shown}
              audio={audio}
              audioError={audioError}
              rendering={rendering}
              playReference={playReference}
              planIpa={engineIpa}
              recommendations={recommendations}
            />

            {props.onPractice && (
              <div className="dict-audio-row">
                <button
                  type="button"
                  className="chip"
                  onClick={() => props.onPractice?.(shown.word.text)}
                >
                  Practise this word
                </button>
              </div>
            )}
          </>
        )}
      </div>
    </Screen>
  );
}
