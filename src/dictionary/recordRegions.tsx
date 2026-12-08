import { contextLabel, intelligibilityText, moment, referenceText } from "./format";
import { SUB_SCORES, type SubScore } from "./subScores";
import type { PhoneReference, RenderedTarget, WordRecord } from "./contract";

/**
 * The record's five regions: the pronunciations, the reference audio, the sound-level breakdown,
 * the practice history and the recommended practice.
 *
 * THE BREAKDOWN IS WHERE THE HONESTY LIVES: a score is shown with the measurement it is and the
 * distribution it was made against, a sound with no reference says that it has none, and a missing
 * score shows the reason the corpus gave — never a zero, and never a dash that reads as a zero
 * ([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*).
 */
export function RecordRegions(props: {
  /** the word's own record */
  readonly record: WordRecord;
  /** the engine's rendering of the word, when it has one */
  readonly audio: RenderedTarget | null;
  /** why the reference could not be rendered */
  readonly audioError: string | null;
  /** whether the reference is still being rendered */
  readonly rendering: boolean;
  /** play the reference audio through the app's one transport */
  readonly playReference: () => void;
  /**
   * The plan's own IPA, with the primary stress marked.
   *
   * IT IS NULL WHEN THE ENGINE HAS NO READING: a word the engine could not render has no plan,
   * and a dash would read as though it were one.
   */
  readonly planIpa: string | null;
  /** what to work on, derived from the failing phones */
  readonly recommendations: readonly string[];
}) {
  const {
    record,
    audio,
    audioError,
    rendering,
    playReference,
    planIpa,
    recommendations,
  } = props;
  return (
    <>
      <section className="dict-region" aria-label="The pronunciations">
        <h4 className="dict-region-title">Pronunciations</h4>
        {record.variants.length === 0 && (
          <p className="dict-note">
            No pronunciation is stored for this word yet, so there is nothing to read.
          </p>
        )}
        {record.variants.map((variant) => (
          <div className="dict-variant" key={variant.id}>
            <div className="dict-variant-head">
              <span className="dict-variant-accent">
                {variant.accent}
                {variant.primaryVariant ? " · primary" : ""}
              </span>
              <span className="dict-variant-ipa">{variant.ipa}</span>
              {variant.syllables && (
                <span className="dict-variant-syllables">{variant.syllables}</span>
              )}
            </div>
            <ul className="dict-phones">
              {variant.phones.map((phone) => (
                <li className="dict-phone-cell" key={phone.position}>
                  <span className="dict-phone-ipa-cell">{phone.ipa}</span>
                  <span className="dict-phone-id">{phone.phoneId}</span>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </section>

      <section className="dict-region" aria-label="The reference audio">
        <h4 className="dict-region-title">Reference audio</h4>
        <div className="dict-audio">
          <div className="dict-audio-row">
            <button
              type="button"
              className="act-primary"
              onClick={playReference}
              disabled={audio === null || rendering}
            >
              <span className="act-icon play" aria-hidden="true" />
              {rendering ? "Rendering…" : "Play the reference"}
            </button>
            {audioError && (
              <p className="act-error dict-error">
                The reference could not be rendered: {audioError}
              </p>
            )}
          </div>
          <p className="dict-audio-plan">
            {planIpa === null ? (
              "The engine has no reading for this word, so there is no plan and no reference to play."
            ) : (
              <>
                The engine's own plan for this word: <span className="dict-ipa">{planIpa}</span>
                , in the engine's adult-male voice. The planner expands the symbols before it
                renders them, so this is what the engine produced — not a spelling-to-sound
                guess.
              </>
            )}
          </p>
        </div>
      </section>

      <section className="dict-region" aria-label="The sound-level breakdown">
        <h4 className="dict-region-title">Sound-level breakdown</h4>
        {record.phones.length === 0 && (
          <p className="dict-note">
            There is no per-sound assessment for this word yet: it has never been
            measured against the target's phone sequence.
          </p>
        )}
        {record.phones.some((phone) => (phone.reference ?? null) === null) && (
          <p className="dict-note">
            <b>Reference</b>
            No reference is named for these sounds, so their numbers are measurements
            against the engine's target — not scores against native speakers. A score
            appears here only when it names the distribution it was made against.
          </p>
        )}
        <ul className="dict-breakdown">
          {record.phones.map((phone) => (
            <li
              className="dict-breakdown-phone"
              key={`${phone.phoneId}-${phone.position}`}
            >
              <div className="dict-breakdown-head">
                <span className="dict-breakdown-ipa">{phone.ipa}</span>
                <span className="dict-breakdown-kind">{phone.kind ?? "phone"}</span>
                <span className="dict-breakdown-id">{phone.phoneId}</span>
              </div>
              <div className="dict-subscores">
                {SUB_SCORES.map((score) => (
                  <SubScoreRow
                    key={score.key}
                    score={score}
                    value={phone[score.key]}
                    why={phone.reasons[score.key] ?? null}
                    reference={phone.reference ?? null}
                  />
                ))}
              </div>
            </li>
          ))}
        </ul>
      </section>

      <section className="dict-region" aria-label="The practice history">
        <h4 className="dict-region-title">Practice history</h4>
        {record.attempts.length === 0 && (
          <p className="dict-note">
            This word has never been attempted. Nothing has been replaced, because nothing
            was written.
          </p>
        )}
        <ul className="dict-history">
          {record.attempts.map((attempt) => (
            <li className="dict-attempt" key={attempt.attemptId}>
              <div className="dict-attempt-head">
                <span className="dict-attempt-when">{moment(attempt.createdAtMs)}</span>
                <span className="dict-attempt-context">
                  {contextLabel(attempt.contextKind)}
                  {attempt.contextRef ? ` · ${attempt.contextRef}` : ""}
                </span>
                <span className="dict-attempt-overall">
                  {attempt.overall === null
                    ? "no score"
                    : `overall ${attempt.overall.toFixed(2)}`}
                </span>
              </div>
              <p className="dict-attempt-note">
                <b>Confidence</b>
                {attempt.confidence === null
                  ? "no confidence was reported"
                  : `${attempt.confidence.toFixed(2)} — how much the provider trusts its own answer, not a mark on the pronunciation`}
              </p>
              {attempt.limitations.length > 0 && (
                <p className="dict-attempt-note">
                  <b>Limits</b>
                  {attempt.limitations.join("; ")}
                </p>
              )}
              {attempt.intelligibility !== null && (
                <p className="dict-attempt-note">
                  <b>Understood</b>
                  {intelligibilityText(attempt.intelligibility)}
                </p>
              )}
              {!attempt.hasRecording && (
                <p className="dict-attempt-note">
                  <b>Recording</b>no recording was kept for this attempt
                </p>
              )}
            </li>
          ))}
        </ul>
      </section>

      <section className="dict-region" aria-label="The recommended practice">
        <h4 className="dict-region-title">Recommended practice</h4>
        {recommendations.length === 0 ? (
          <p className="dict-note">
            Nothing is recommended: no sound of this word failed, so there is nothing to
            drill.
          </p>
        ) : (
          <ul className="dict-recommend">
            {recommendations.map((line, at) => (
              <li key={`${at}-${line}`}>{line}</li>
            ))}
          </ul>
        )}
      </section>
    </>
  );
}

/**
 * One sub-score: its name, its value, what it measures and what it is compared against.
 *
 * THE VALUE IS NEVER A BARE NUMBER: it is shown with the measurement it is and the distribution it
 * was compared against, and a missing one is shown with the reason the corpus gave — never a
 * zero, and never a dash that reads as a zero.
 */
function SubScoreRow(props: {
  readonly score: SubScore;
  readonly value: number | null;
  readonly why: string | null;
  readonly reference: PhoneReference | null;
}) {
  const { score, value, why, reference } = props;
  return (
    <div className="dict-subscore">
      <span className="dict-subscore-name">{score.label}</span>
      <span className={`dict-subscore-value${value === null ? " is-missing" : ""}`}>
        {value === null ? "not scored" : value.toFixed(2)}
      </span>
      <p className="dict-subscore-text">
        <b>Measured</b>
        {score.measurement}
      </p>
      <p className="dict-subscore-text">
        <b>Against</b>
        {reference === null
          ? `${score.reference} — no reference is named for this sound yet`
          : `${score.reference} (${referenceText(reference)})`}
      </p>
      {value === null && why !== null && <p className="dict-reason">{why}</p>}
    </div>
  );
}
