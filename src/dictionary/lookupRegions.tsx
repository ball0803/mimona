import { overallText, trendText } from "./format";
import { LANGUAGE } from "./tables";
import type { RenderedTarget } from "./contract";

/**
 * The lexical stress of a phone, as the plan names it.
 *
 * THE PLAN'S OWN NUMBERS: 0 unstressed, 1 primary, 2 secondary, and absent when the phone carries
 * none. A phone with no stress is not given one, and no stress is derived from the spelling.
 */
const STRESS_LABEL: Readonly<Record<number, string>> = {
  0: "unstressed",
  1: "primary stress",
  2: "secondary stress",
};

/**
 * A looked-up word: the whole feature set, for a word the corpus does not hold yet.
 *
 * THE FEATURES ARE THE SAME AS A SAVED WORD'S, AND THE HISTORY IS HONESTLY EMPTY: the reading is
 * the engine's own plan, the sounds are the plan's phones with their kind, their stress and their
 * length, and the reference is the engine's rendering. What the corpus would add — attempts,
 * scores, a schedule — is named as absent rather than shown as a zero
 * ([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*).
 */
export function LookupRegions(props: {
  /** the word as typed */
  readonly word: string;
  /** the engine's rendering of the word, when it has one */
  readonly audio: RenderedTarget | null;
  /** why the reference could not be rendered */
  readonly audioError: string | null;
  /** whether the reference is still being rendered */
  readonly rendering: boolean;
  /** play the reference audio through the app's one transport */
  readonly playReference: () => void;
  /** the plan's own IPA, with the primary stress marked, when the engine has one */
  readonly planIpa: string | null;
  /** the learner chose to practise this word; the shell hands it to the drill */
  readonly onPractice: ((word: string) => void) | undefined;
  /** the learner chose to keep this word; the corpus writes it with the engine's reading */
  readonly onSave: ((word: string, ipa: string | null) => void) | undefined;
  /** whether the word is being saved */
  readonly saving: boolean;
}) {
  const { word, audio, audioError, rendering, playReference, planIpa } = props;
  const phones = audio?.spec.phonemes ?? [];
  return (
    <>
      <div className="dict-record-head">
        <h3 className="dict-record-word">{word}</h3>
        <span className="dict-record-ipa">{planIpa ?? "no reading yet"}</span>
      </div>

      <dl className="dict-facts">
        <div className="dict-fact">
          <dt>Language</dt>
          <dd>{LANGUAGE}</dd>
        </div>
        <div className="dict-fact">
          <dt>Attempts</dt>
          <dd>none yet</dd>
        </div>
        <div className="dict-fact">
          <dt>Last seen</dt>
          <dd>never</dd>
        </div>
        <div className="dict-fact">
          <dt>Overall</dt>
          <dd>{overallText(null)}</dd>
        </div>
        <div className="dict-fact">
          <dt>Trend</dt>
          <dd>{trendText(null)}</dd>
        </div>
        <div className="dict-fact">
          <dt>Next review</dt>
          <dd>not scheduled</dd>
        </div>
      </dl>

      <p className="dict-note">
        <b>Nothing measured yet</b>
        no attempt of this word has been recorded, so it has no score, no trend and no review. Save
        it to keep it in the corpus, and its history starts with your first attempt.
      </p>

      <section className="dict-region" aria-label="The reading">
        <h4 className="dict-region-title">Reading</h4>
        <div className="dict-variant">
          <div className="dict-variant-head">
            <span className="dict-variant-accent">the engine's own plan</span>
            <span className="dict-variant-ipa">{planIpa ?? "no reading yet"}</span>
          </div>
          <ul className="dict-phones">
            {phones.map((phone, at) => (
              <li className="dict-phone-cell" key={`${at}-${phone.ipa}`}>
                <span className="dict-phone-ipa-cell">{phone.ipa}</span>
                <span className="dict-phone-id">{phone.kind}</span>
              </li>
            ))}
          </ul>
        </div>
        <p className="dict-note">
          <b>Syllables</b>
          the engine's plan carries no syllable index, so this word's syllable boundaries are not
          shown: the plan does not name them, and they are not guessed from the spelling.
        </p>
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
              "The engine has no reading for this word, so there is no reference to play."
            ) : (
              <>
                The engine's own plan for this word: <span className="dict-ipa">{planIpa}</span>, in
                the engine's adult-male voice. The planner expands the symbols before it renders
                them, so this is what the engine produced — not a spelling-to-sound guess.
              </>
            )}
          </p>
        </div>
      </section>

      <section className="dict-region" aria-label="The sounds">
        <h4 className="dict-region-title">Sounds</h4>
        {phones.length === 0 && (
          <p className="dict-note">
            {rendering
              ? "The engine is planning this word…"
              : "The engine has no reading for this word."}
          </p>
        )}
        <ul className="dict-breakdown">
          {phones.map((phone, at) => (
            <li className="dict-breakdown-phone" key={`${at}-${phone.ipa}`}>
              <div className="dict-breakdown-head">
                <span className="dict-breakdown-ipa">{phone.ipa}</span>
                <span className="dict-breakdown-kind">{phone.kind}</span>
                <span className="dict-breakdown-id">
                  {phone.stress === null
                    ? "no stress"
                    : (STRESS_LABEL[phone.stress] ?? "no stress")}
                </span>
                <span className="dict-breakdown-id">
                  {((phone.durationTargetS ?? phone.t1 - phone.t0) * 1000).toFixed(0)} ms
                </span>
              </div>
              <p className="dict-subscore-text">
                <b>Measured</b>
                the target's own length for this sound, as the engine planned it
              </p>
              <p className="dict-subscore-text">
                <b>Against</b>
                no reference is named for this sound yet, so nothing here is a score
              </p>
            </li>
          ))}
        </ul>
      </section>

      <section className="dict-region" aria-label="The practice history">
        <h4 className="dict-region-title">Practice history</h4>
        <p className="dict-note">
          This word has never been attempted. Nothing has been replaced, because nothing was
          written.
        </p>
      </section>

      <section className="dict-region" aria-label="The recommended practice">
        <h4 className="dict-region-title">Recommended practice</h4>
        <p className="dict-note">
          Nothing is recommended yet: no sound of this word has been measured, so there is nothing
          to drill. Practise it, and the recommendation comes from what fails.
        </p>
      </section>

      <div className="dict-audio-row">
        {props.onSave && (
          <button
            type="button"
            className="chip"
            onClick={() => props.onSave?.(word, planIpa)}
            disabled={props.saving || rendering || (audio === null && audioError === null)}
          >
            {props.saving ? "Saving…" : "Save this word"}
          </button>
        )}
        {props.onPractice && (
          <button type="button" className="chip" onClick={() => props.onPractice?.(word)}>
            Practise this word
          </button>
        )}
      </div>
    </>
  );
}
