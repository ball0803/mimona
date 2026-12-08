import type { CSSProperties } from "react";
import { useStore } from "../store.ts";
import { Screen } from "../components/Screen.tsx";
import { usePhosphor } from "../usePhosphor.ts";
import { ipaGlyph, seg } from "../render/vector.ts";
import { V } from "../colors.ts";
import { tokenizeIpa, type IpaToken } from "./attemptIpa.ts";
import type { AttemptMeasurement, ExtraSound, PhoneMeasure } from "../contract.ts";
import "./drill.css";

/**
 * The attempt panel: what the engine measured of the learner's own voice.
 *
 * WHAT IS IN IT: the target's IPA and the IPA the engine aligned the learner against, one column
 * per phone, so the two rows can be read against each other; the learner's own waveform with each
 * sound's place in it; and the phone table, which says in words what is off — never said, nearer
 * another vowel, too short, too long, the stress not heard.
 *
 * WHAT IS NOT IN IT: a score. The engine measures; the scoring service scores, against the
 * native-speaker norms, and it is not built yet ([[lat.md/specs/scoring-spec]]). The numbers here
 * are measurements, and the panel says against what each one is measured.
 */
export function AttemptPanel() {
  const attempt = useStore((s) => s.attempt);
  const measurement = attempt?.measurement ?? null;
  const reason = attempt?.reason ?? null;
  const sub = !attempt ? "Pending" : reason ? "Not measured" : "Measured";

  return (
    <Screen
      title="Attempt"
      sub={sub}
      className="drill-attempt"
      watch
      label="What the engine measured of the attempt"
    >
      <div className="drill-attempt-body">
        {!attempt && (
          <p className="drill-pending">
            no attempt yet — record the word, and the engine measures it against the plan
          </p>
        )}
        {reason && <p className="drill-pending">{reason}</p>}
        {measurement && !reason && (
          <>
            <AttemptIpa measurement={measurement} />
            <div className="drill-attempt-wave" style={{ height: CANVAS_H }}>
              <AttemptWave />
            </div>
            <div className="drill-attempt-legend">
              <span className="is-plan">planned length</span>
              <span className="is-hold">your hold</span>
              <span className="is-off">a sound you added</span>
            </div>
            <PhoneTable measurement={measurement} />
            <p className="drill-attempt-foot">
              Reference: the target the engine rendered for this body — not a native speaker.
            </p>
            <p className="drill-attempt-foot">
              The heard IPA is the engine’s alignment of your voice against that target, not a
              transcript.
            </p>
          </>
        )}
      </div>
    </Screen>
  );
}

/* ------------------------------------------------------------------ the two IPA rows */

/**
 * The target's IPA and the IPA the engine heard, one column per phone.
 *
 * THE COLUMNS ARE THE PLAN'S: the two rows share a column per phone, so the target's symbol and
 * the one the engine heard sit one above the other and can be read against each other. A sound the
 * learner added has no column of its own — it is shown in the column of the phone it fell before.
 */
function AttemptIpa(props: { measurement: AttemptMeasurement }) {
  const { measurement } = props;
  const target = tokenizeIpa(measurement.targetIpa, measurement.phones, "target");
  const heard = tokenizeIpa(measurement.heardIpa, measurement.phones, "heard");
  const columns = measurement.phones.length;

  return (
    <div className="drill-attempt-ipa" style={{ "--cols": columns } as CSSProperties}>
      <div className="drill-attempt-ipa-row is-target">
        <span className="drill-attempt-ipa-name">Target</span>
        <div className="drill-attempt-ipa-grid">
          {target ? (
            target.map((token, i) => (
              <span className="drill-attempt-ipa-col" key={i}>
                <IpaCell token={token} />
              </span>
            ))
          ) : (
            <span className="drill-attempt-ipa-raw">{measurement.targetIpa}</span>
          )}
        </div>
      </div>
      <div className="drill-attempt-ipa-row is-heard">
        <span className="drill-attempt-ipa-name">Heard</span>
        <div className="drill-attempt-ipa-grid">
          {heard ? (
            heardRows(heard).map((cell, i) => (
              <span className="drill-attempt-ipa-col" key={i}>
                {cell.map((token, j) => (
                  <IpaCell key={j} token={token} />
                ))}
              </span>
            ))
          ) : (
            <span className="drill-attempt-ipa-raw">{measurement.heardIpa}</span>
          )}
        </div>
      </div>
    </div>
  );
}

/** One symbol: the plan's own, the one the engine heard, or the mark for a sound not made. */
function IpaCell(props: { token: IpaToken }) {
  const { token } = props;
  const state = token.extra || token.missing ? " is-off" : "";
  return (
    <span className={`drill-attempt-ipa-cell${state}`}>
      {token.extra && <span className="drill-attempt-ipa-bracket">(</span>}
      {token.stress && <span className="drill-attempt-ipa-stress">ˈ</span>}
      <span className="drill-attempt-ipa-symbol">{token.ipa}</span>
      {token.extra && <span className="drill-attempt-ipa-bracket">)</span>}
    </span>
  );
}

/**
 * The heard tokens grouped into the plan's columns: a phone's own symbol, and the sounds the
 * learner added that fell before it.
 */
function heardRows(tokens: IpaToken[]): IpaToken[][] {
  const rows: IpaToken[][] = [];
  let pending: IpaToken[] = [];
  for (const token of tokens) {
    if (token.extra) {
      pending.push(token);
      continue;
    }
    rows.push([...pending, token]);
    pending = [];
  }
  // AN EXTRA AFTER THE LAST PHONE: it has no phone of its own to sit in, so it stays in the last
  // column rather than being dropped.
  if (pending.length) {
    if (rows.length) rows[rows.length - 1]!.push(...pending);
    else rows.push(pending);
  }
  return rows;
}

/* ------------------------------------------------------------------ the waveform */

const PAD_L = 12;
const PAD_R = 12;
const WAVE_TOP = 8;
const WAVE_H = 44;
const WAVE_MID = 29;
const TARGET_ROW = 56;
const LEARN_ROW = 62;
const GLYPH_Y = 80;
const STRESS_Y = 84;
const CANVAS_H = 94;

/**
 * The learner's own waveform, with each of the target's sounds and its length.
 *
 * THE TIMELINE IS THE LEARNER'S OWN: the envelope is their capture, and the two bars under it
 * are the plan's planned length and the length they actually held, both on the learner's own
 * seconds, so the two can be compared directly.
 */
function AttemptWave() {
  const ref = usePhosphor(({ ctx, w }) => {
    const current = useStore.getState().attempt?.measurement;
    if (!current) return;
    const total = current.durationS;
    if (!(total > 0)) return;
    const span = w - PAD_L - PAD_R;
    const x = (t: number) => PAD_L + (t / total) * span;

    const peaks = current.peaks;
    if (peaks.length) {
      const loudest = Math.max(...peaks, 1e-6);
      for (let i = 0; i < peaks.length; i++) {
        const px = PAD_L + ((i + 0.5) / peaks.length) * span;
        const amp = (peaks[i]! / loudest) * (WAVE_H / 2);
        seg(ctx, px, WAVE_MID - amp, px, WAVE_MID + amp, V.amber, 1, { alpha: 0.9 });
      }
    }

    const stressed = new Set<number>();
    const target = tokenizeIpa(current.targetIpa, current.phones, "target");
    if (target) {
      for (const token of target) if (token.stress) stressed.add(token.phoneIndex);
    }

    for (const phone of current.phones) {
      if (phone.t0 === null || phone.t1 === null) continue;
      const x0 = x(phone.t0);
      if (phone.targetDurationS !== null) {
        seg(ctx, x0, TARGET_ROW, x0 + (phone.targetDurationS / total) * span, TARGET_ROW, V.blueDim, 2, { alpha: 0.9 });
      }
      seg(ctx, x0, LEARN_ROW, x(phone.t1), LEARN_ROW, V.amber, 2, { alpha: 0.95 });
      const mid = x((phone.t0 + phone.t1) / 2);
      ipaGlyph(ctx, mid, GLYPH_Y, phone.ipa, 15, phone.off ? V.yellow : V.amber);
      if (stressed.has(phone.index)) {
        seg(ctx, mid - 6, STRESS_Y, mid + 6, STRESS_Y, V.amber, 1.4, { alpha: 0.95 });
      }
    }

    for (const extra of current.extras) {
      const px = x(extra.t0);
      seg(ctx, px, WAVE_TOP + 2, px, WAVE_TOP + WAVE_H - 2, V.yellow, 1.4, { alpha: 0.95 });
    }
  });

  return (
    <canvas
      ref={ref}
      className="drill-attempt-canvas"
      role="img"
      aria-label="The learner's own voice, with each of the target's sounds and its length"
    />
  );
}

/* ------------------------------------------------------------------ the phone table */

/** The phones, what each one matched, and what is off about it. */
function PhoneTable(props: { measurement: AttemptMeasurement }) {
  const { measurement } = props;
  const heard = tokenizeIpa(measurement.heardIpa, measurement.phones, "heard");
  const missing = new Set<number>();
  if (heard) {
    for (const token of heard) if (token.missing && token.phoneIndex >= 0) missing.add(token.phoneIndex);
  } else {
    for (const index of measurement.missing) missing.add(index);
  }

  return (
    <table className="drill-attempt-table">
      <thead>
        <tr>
          <th scope="col">Sound</th>
          <th scope="col">Match</th>
          <th scope="col">What is off</th>
        </tr>
      </thead>
      <tbody>
        {measurement.phones.map((phone) => (
          <PhoneRow key={phone.index} phone={phone} missing={missing.has(phone.index)} />
        ))}
        {measurement.extras.map((extra, i) => (
          <ExtraRow key={`extra-${i}`} extra={extra} />
        ))}
      </tbody>
    </table>
  );
}

/** One phone of the plan, and what the engine measured of it. */
function PhoneRow(props: { phone: PhoneMeasure; missing: boolean }) {
  const { phone, missing } = props;
  const notes: string[] = [];
  if (missing) notes.push("not said");
  if (phone.off && phone.closestOther) notes.push(`nearer ${phone.closestOther}`);
  if (phone.durationOff) notes.push((phone.durationRatio ?? 1) < 1 ? "too short" : "too long");
  if (phone.stressOff) notes.push("stress not heard");

  return (
    <tr className={notes.length ? "is-off" : ""}>
      <th scope="row">{phone.ipa}</th>
      <td>{matchOf(phone, missing)}</td>
      <td>{notes.length ? notes.join(" · ") : "—"}</td>
    </tr>
  );
}

/**
 * How close the phone came.
 *
 * A vowel is measured in the vowel space, so it has a match against the model's own targets. A
 * consonant has no formants to measure — the engine reads how long the gap around it was — so
 * what it has is its length against the plan's.
 */
function matchOf(phone: PhoneMeasure, missing: boolean): string {
  if (missing) return "—";
  if (phone.kind === "vowel") {
    return phone.matchPercent === null ? "not measured" : `${phone.matchPercent}% of the model`;
  }
  if (phone.durationRatio === null) return "not measured";
  return `${Math.round(phone.durationRatio * 100)}% of the planned length`;
}

/** A sound the learner made that the target does not have. */
function ExtraRow(props: { extra: ExtraSound }) {
  const { extra } = props;
  const vowel = extra.kind === "vowel";
  return (
    <tr className="is-off is-extra">
      <th scope="row">{extra.nearest ?? "—"}</th>
      <td>—</td>
      <td>{vowel ? `added ${extra.nearest ?? "a vowel"}` : "extra consonant"}</td>
    </tr>
  );
}
