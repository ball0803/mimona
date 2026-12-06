import { usePhosphor } from "../usePhosphor.ts";
import { Screen } from "../components/Screen.tsx";
import { AnatomyView, type InfoFn, type OverlayFn } from "../components/AnatomyView.tsx";
import { PhoneTimeline } from "./PhoneTimeline.tsx";
import { PhoneSlider } from "./PhoneSlider.tsx";
import { SettingsRow } from "./SettingsRow.tsx";
import { mouthIpa } from "./mouthIpa.ts";
import { useStore } from "../store.ts";
import { DRILL_ITEMS } from "../items.ts";
import { V } from "../colors.ts";
import { ipaGlyph, label, labelWidth, seg } from "../render/vector.ts";
import { MOUTH_VIEW } from "../render/anatomy.ts";
import { neutralWithRestingTip } from "../artic.ts";
import { articulatorName, articulatorSlot, articulatorUnit } from "./facts.ts";
import type { PhonemeTarget } from "../contract.ts";
import "./drill.css";

/**
 * The target screen: what the learner is being asked to say.
 *
 * THE MOUTH IS THE CENTREPIECE. The learner can only copy what their own mouth can do, so the
 * screen leads with the head in profile — the tongue's shape, the palate, the lips, the velum —
 * drawn in the articulation the engine planned for the phone being drilled. The airway's
 * cross-sections (the tube) are not here: an area function is not something a person can imitate,
 * and the constriction it shows is already in the numbers below, named.
 *
 * Four things, in the order the learner needs them: the word and its phones (the focus phone in
 * amber), the phoneme timeline the plan gives, the mouth, and the instruction — the articulators
 * to move and where to.
 *
 * Every number here is the engine's: the plan's own timings, the phone's own kind, the vowel
 * table's own formants, the inventory's own articulator coordinates. Nothing is estimated.
 */
export function TargetScreen() {
  const word = useStore((s) => s.word);
  const focus = useStore((s) => s.focus);
  const focusPhone = useStore((s) => s.focusPhone);
  const error = useStore((s) => s.error);
  const spec = useStore((s) => s.spec);
  // the sound the learner asked for: the curriculum's own item for this word names it
  const item = DRILL_ITEMS.find((i) => i.word === word);
  const intended = item?.focus ?? focus;

  const formants = focusPhone?.targets.formantsHz ?? [];
  const span = focusPhone ? Math.round((focusPhone.t1 - focusPhone.t0) * 1000) : null;
  const kind = focusPhone?.kind ?? null;

  return (
    <Screen
      title="Target"
      sub={focusPhone ? `${focusPhone.ipa} ${focusPhone.kind.toUpperCase()}` : undefined}
      className="drill-target"
      label="The target: the word, its phones, the phoneme timeline and the mouth that makes the sound"
    >
      <div className="drill-target-word">
        <WordCanvas />
      </div>
      <div className="drill-target-slider">
        <PhoneSlider />
      </div>
      <div className="drill-target-time">
        <PhoneTimeline />
      </div>
      <div className="drill-target-mouth">
        <AnatomyView info={mouthInfo} showFormants={false} overlay={mouthOverlay} structure="mouth" crop={MOUTH_VIEW} />
      </div>
      <div className="drill-target-read">
        {error && <p className="drill-not-drillable">{error}</p>}
        {!focusPhone && !error && (
          <p className="drill-not-drillable">
            {intended
              ? `The plan for ${spec?.word.toUpperCase() ?? word.toUpperCase()} has no ${intended}: this item cannot be drilled.`
              : `The plan for ${spec?.word.toUpperCase() ?? word.toUpperCase()} has no focus phone: this item cannot be drilled.`}
          </p>
        )}
        {focusPhone && <Instruction phone={focusPhone} />}
        <div className="drill-readout-row">
          {formants.map((f, i) => (
            <span className="drill-readout" key={i}>
              <span className="drill-readout-label">F{i + 1}</span>
              <span className="drill-readout-value">{Math.round(f)}</span>
              <span className="drill-readout-unit">HZ</span>
            </span>
          ))}
          {span !== null && (
            <span className="drill-readout">
              <span className="drill-readout-label">Duration</span>
              <span className="drill-readout-value">{span}</span>
              <span className="drill-readout-unit">MS</span>
            </span>
          )}
          {kind && (
            <span className="drill-readout">
              <span className="drill-readout-label">Kind</span>
              <span className="drill-readout-value">{kind.toUpperCase()}</span>
            </span>
          )}
        </div>
      </div>
      <div className="drill-target-settings">
        <SettingsRow />
      </div>
    </Screen>
  );
}

/**
 * The instruction: which articulators to move, and where to.
 *
 * The engine names the articulators a phone controls strongly (`targets.dominant`) and gives every
 * one of them a coordinate in centimetres. The coordinates are meaningless without a name, so the
 * names come from the drill's own table of them (`facts.ts`), and the ones the engine marks as
 * dominant — the ones the phone really is — are the ones in amber.
 */
function Instruction({ phone }: { phone: PhonemeTarget }) {
  const dominant = new Set(phone.targets.dominant);
  const all = Object.entries(phone.targets.artic);
  // The articulators the engine marks as dominant are the ones the phone really is. A vowel has
  // none, so what it has is the tongue body's position — the vowel's height and frontness.
  const shown = all.filter(([key]) => dominant.has(key) || key === "tbX" || key === "tbY");
  const rows = shown.length ? shown : all;
  if (!rows.length) return null;
  return (
    <div className="drill-instruct">
      <div className="drill-instruct-head">
        <span className="drill-instruct-title">
          {dominant.size ? "Move to" : "The shape of this sound"}
        </span>
        {phone.targets.areaCm2 !== null && (
          <span className="drill-instruct-area">
            <span className="drill-readout-label">Constriction</span>
            <span className="drill-readout-value">{phone.targets.areaCm2.toFixed(2)}</span>
            <span className="drill-readout-unit">CM²</span>
          </span>
        )}
      </div>
      <div className="drill-instruct-grid">
        {rows.map(([key, value]) => (
          <span className={`drill-instruct-row${dominant.has(key) ? " is-dominant" : ""}`} key={key}>
            <span className="drill-instruct-dot" style={{ background: articulatorSlot(key) }} />
            <span className="drill-instruct-name">{articulatorName(key)}</span>
            <span className="drill-instruct-value">{value.toFixed(2)}</span>
            <span className="drill-instruct-unit">{articulatorUnit(key)}</span>
          </span>
        ))}
      </div>
    </div>
  );
}

/**
 * What the face reads out, under the chin.
 *
 * The phone's own facts, in the face's own uppercase: how long the sound lasts, and — for the
 * fricatives, which are the only phones with one — how narrow the constriction is.
 */
const mouthInfo: InfoFn = () => {
  const phone = useStore.getState().focusPhone;
  if (!phone) return [];
  const out = [`${phone.ipa} · ${phone.kind.toUpperCase()}`];
  const span = Math.round((phone.t1 - phone.t0) * 1000);
  out.push(`${span} MS`);
  if (phone.targets.areaCm2 !== null) out.push(`CONSTRICTION ${phone.targets.areaCm2.toFixed(2)} CM²`);
  return out;
}

/**
 * The neutral mouth, behind the target's.
 *
 * The tongue's outline where it rests, dim, under the green tongue of the target: the difference
 * between the two *is* what the learner has to make. The neutral is the catalogue's, with the
 * tongue tip at rest — the mouth the engine starts every articulation from.
 */
const neutralGhost: OverlayFn = (ctx, face, model) => {
  const catalog = useStore.getState().catalog;
  if (!catalog) return;
  const neutral = neutralWithRestingTip(catalog.neutral);
  const tongue = model.frame(neutral).tongue;
  for (let i = 1; i < tongue.length; i++) {
    const a = tongue[i - 1];
    const b = tongue[i];
    if (!a || !b) continue;
    seg(ctx, face.X(a), face.Y(a), face.X(b), face.Y(b), V.blueDim, 1, { alpha: 0.75 });
  }
};

/** What is drawn over the mouth: the neutral behind it, and the sound at the lips in front. */
const mouthOverlay: OverlayFn = (ctx, face, model, f, a, size) => {
  neutralGhost(ctx, face, model, f, a, size);
  mouthIpa(ctx, face, model, f, a, size);
};

/**
 * The word and its phones: the word in Hershey capitals, the phones below it, the one being
 * drilled in amber and the rest in dim blue.
 */
function WordCanvas() {
  const ref = usePhosphor(({ ctx, w, h }) => {
    const st = useStore.getState();
    const spec = st.spec;
    if (!spec) return;
    label(ctx, spec.word.toUpperCase(), w / 2, 40, { size: 34, color: V.blue, align: "center", ls: 0.1, weight: "m" });

    const size = 24;
    const gap = 15;
    const widths = spec.phonemes.map((p) => labelWidth(ctx, p.ipa, { size }));
    const rowW = widths.reduce((a, b) => a + b, 0) + gap * Math.max(0, widths.length - 1);
    let cx = Math.max(6, (w - rowW) / 2);
    spec.phonemes.forEach((p, i) => {
      const gw = widths[i] ?? 0;
      const mid = cx + gw / 2;
      const isFocus = p.ipa === st.focus;
      ipaGlyph(ctx, mid, 92, p.ipa, size, isFocus ? V.amber : V.blueDim);
      if (isFocus) seg(ctx, mid - gw / 2, 99, mid + gw / 2, 99, V.amber, 1.4);
      cx += gw + gap;
    });
  });
  return <canvas ref={ref} className="instrument-canvas" aria-label="The word and its phones" role="img" />;
}
