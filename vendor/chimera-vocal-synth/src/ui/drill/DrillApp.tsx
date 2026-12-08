import { useEffect, type JSX } from "react";
import { useStore } from "../store.ts";
import { AttemptPanel } from "./AttemptPanel.tsx";
import { ItemPicker } from "./ItemPicker.tsx";
import { MeasurementPanel } from "./MeasurementPanel.tsx";
import { RecordPanel } from "./RecordPanel.tsx";
import { ScorecardPanel } from "./ScorecardPanel.tsx";
import { TargetScreen } from "./TargetScreen.tsx";
import "./drill.css";

/**
 * The drill: the app's one screen.
 *
 * A wall of screens, in the design system's layout (docs/ui-redesign.md → Layout): the tall
 * target screen on the left, the instrument column on the right — the measurement, the record
 * panel and the scorecard — and the attempt under both, where it has the whole drill's width for
 * the target's IPA and the learner's own waveform. On a narrow window they stack, and what the
 * learner touches comes before what they only watch, so the record panel comes first and the
 * screens that only show follow it.
 *
 * The drill grows past the viewport rather than squeezing its panels into it: a squeezed panel is
 * a panel the learner cannot read.
 *
 * The drill owns the catalogue and the plan: `init()` loads the catalogue and plans the first
 * item, once, on mount.
 *
 * @param word the word to practise, when the app has chosen one for the learner
 */
export default function DrillApp({ word }: { word?: string }): JSX.Element {
  const init = useStore((s) => s.init);
  const setWord = useStore((s) => s.setWord);
  useEffect(() => {
    void init();
  }, [init]);
  useEffect(() => {
    // THE WORD THE APP CHOSE IS THE WORD THE DRILL WORKS ON: it is set the way the item picker
    // sets it, so a learner who practises a word from the dictionary hears that word's target.
    if (!word) return;
    void setWord(word);
  }, [setWord, word]);
  return (
    <div className="drill">
      <ItemPicker />
      <div className="drill-wall">
        <RecordPanel />
        <ScorecardPanel />
        <MeasurementPanel />
        <TargetScreen />
        <AttemptPanel />
      </div>
    </div>
  );
}
