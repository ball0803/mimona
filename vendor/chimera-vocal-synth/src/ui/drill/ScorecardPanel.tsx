import { Screen } from "../components/Screen.tsx";
import { useStore } from "../store.ts";
import { SUB_SCORES, NOT_SCORED_YET } from "../subScores.ts";
import { NOT_SCORED_SHORT, REFERENCE_SOURCE } from "./facts.ts";
import type { PhoneScore, Scorecard, SubScoreKey, Totals } from "../contract.ts";
import "./drill.css";

/**
 * The scorecard: what is measured, against what, and the score — which does not exist yet.
 *
 * The five sub-scores are the panel's spine: each one names its measurement and the distribution
 * it is compared against ([[lat.md/specs/scoring-spec]]), so the learner can check what the
 * number would have meant. The value is the honest pending state until the scoring service is
 * built: no zero, no dash that reads as a zero, just the contract's own words.
 *
 * When a scorecard does arrive, the phones, their measurements, their references and their five
 * scores are shown with the attempt's totals — including the reason for every score that is null
 * and the dimensions left out of the mean.
 */
export function ScorecardPanel() {
  const scorecard = useStore((s) => s.scorecard);
  const totals = scorecard?.totals ?? null;
  return (
    <Screen
      title="Scorecard"
      sub={scorecard ? `Attempt ${scorecard.attempt_id}` : "Pending"}
      className="drill-score"
      watch
      label="The scorecard: the five sub-scores, what they measure and what they are compared against"
    >
      <div className="drill-score-body">
        {!scorecard && <p className="drill-pending">{NOT_SCORED_YET}</p>}
        {SUB_SCORES.map((s) => {
          const value = totals ? totals[s.key] : null;
          return (
            <div className="drill-subscore" key={s.key}>
              <span className="drill-subscore-name">{s.label}</span>
              <span className={`drill-subscore-value${value === null ? "" : " scored"}`}>
                {value === null ? NOT_SCORED_SHORT : value}
              </span>
              <p className="drill-subscore-text">
                <b>Measured </b>
                {s.measurement}
              </p>
              <p className="drill-subscore-text">
                <b>Against </b>
                {s.reference} <span className="drill-subscore-source">{REFERENCE_SOURCE}</span>
              </p>
            </div>
          );
        })}
        {scorecard && <Attempt card={scorecard} />}
      </div>
    </Screen>
  );
}

/** The attempt: its phones, their measurements and references, their scores, and the totals. */
function Attempt(props: { card: Scorecard }) {
  const { card } = props;
  return (
    <div className="drill-attempt">
      <div className="drill-attempt-head">
        <span>Word {card.target.word}</span>
        {card.target.focus && <span>Focus {card.target.focus}</span>}
      </div>
      {card.phones.map((phone, i) => (
        <Phone key={`${phone.ipa}-${i}`} phone={phone} />
      ))}
      <Totals totals={card.totals} />
    </div>
  );
}

/** One phone's measurements, its reference, and the five scores made from them. */
function Phone(props: { phone: PhoneScore }) {
  const { phone } = props;
  const m = phone.measurements;
  const r = phone.reference;
  const reasons = Object.entries(phone.reasons ?? {}) as [SubScoreKey, string][];
  return (
    <div className="drill-phone">
      <div className="drill-phone-head">
        <span>{phone.ipa}</span>
        <span className="drill-phone-kind">{phone.kind}</span>
      </div>
      <div className="drill-facts">
        <Fact label="Target" value={`${phone.target.t0.toFixed(2)}–${phone.target.t1.toFixed(2)} s`} />
        <Fact label="Yours" value={`${phone.learner.t0.toFixed(2)}–${phone.learner.t1.toFixed(2)} s`} />
        {m.formants_hz && (
          <>
            <Fact label="F1" value={`${Math.round(m.formants_hz.F1)} hz`} />
            <Fact label="F2" value={`${Math.round(m.formants_hz.F2)} hz`} />
            <Fact label="F3" value={`${Math.round(m.formants_hz.F3)} hz`} />
          </>
        )}
        {m.duration_s !== null && <Fact label="Duration" value={`${m.duration_s.toFixed(3)} s`} />}
        {m.duration_delta_s !== null && <Fact label="Delta" value={`${m.duration_delta_s > 0 ? "+" : ""}${m.duration_delta_s.toFixed(3)} s`} />}
        {m.f0_hz !== null && <Fact label="F0" value={`${Math.round(m.f0_hz)} hz`} />}
        {m.identity_posterior !== null && <Fact label="Identity" value={m.identity_posterior.toFixed(2)} />}
        {m.identity_runner_up && <Fact label="Runner-up" value={`${m.identity_runner_up.ipa} ${m.identity_runner_up.posterior.toFixed(2)}`} />}
      </div>
      <div className="drill-facts">
        <Fact label="Reference" value={r.source} />
        {r.duration_median_s !== null && <Fact label="Reference duration" value={`${r.duration_median_s.toFixed(3)} s`} />}
        {r.duration_sd_s !== null && <Fact label="Spread" value={`± ${r.duration_sd_s.toFixed(3)} s`} />}
        {r.f1_median_hz !== null && <Fact label="Reference F1" value={`${Math.round(r.f1_median_hz)} hz`} />}
        {r.f1_sd_hz !== null && <Fact label="Spread" value={`± ${Math.round(r.f1_sd_hz)} hz`} />}
        {r.speakers !== null && r.speakers !== undefined && <Fact label="Speakers" value={String(r.speakers)} />}
        {r.version && <Fact label="Norms" value={r.version} />}
      </div>
      <div className="drill-scores">
        {SUB_SCORES.map((s) => {
          const v = phone.scores[s.key];
          return (
            <span className="drill-score-item" key={s.key}>
              <span>{s.label}</span>
              <span className={`drill-score-value${v === null ? " pending" : ""}`}>{v === null ? NOT_SCORED_SHORT : v}</span>
            </span>
          );
        })}
      </div>
      {reasons.map(([key, why]) => (
        <p className="drill-reason" key={key}>
          {SUB_SCORES.find((s) => s.key === key)?.label ?? key}: {why}
        </p>
      ))}
    </div>
  );
}

/** The attempt's totals, and the dimensions left out of the mean. */
function Totals(props: { totals: Totals }) {
  const { totals } = props;
  return (
    <div className="drill-phone">
      <div className="drill-phone-head">Totals</div>
      <div className="drill-totals">
        {SUB_SCORES.map((s) => {
          const v = totals[s.key];
          return (
            <span className="drill-score-item" key={s.key}>
              <span>{s.label}</span>
              <span className={`drill-score-value${v === null ? " pending" : ""}`}>{v === null ? NOT_SCORED_SHORT : v}</span>
            </span>
          );
        })}
        <span className="drill-score-item">
          <span>Overall</span>
          <span className={`drill-score-value${totals.overall === null ? " pending" : ""}`}>
            {totals.overall === null ? NOT_SCORED_SHORT : totals.overall}
          </span>
        </span>
      </div>
      {totals.excluded && (
        <p className="drill-excluded">
          {totals.excluded.length
            ? `Left out of the mean: ${totals.excluded.map((k) => SUB_SCORES.find((s) => s.key === k)?.label ?? k).join(", ")}`
            : "Nothing was left out of the mean."}
        </p>
      )}
    </div>
  );
}

/** one measured fact: its name and its value */
function Fact(props: { label: string; value: string }) {
  return (
    <span className="drill-fact">
      <span className="drill-fact-label">{props.label}</span>
      <span className="drill-fact-value">{props.value}</span>
    </span>
  );
}
