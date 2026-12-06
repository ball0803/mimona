import { useEffect, type JSX } from "react";
import { useStore } from "../store.ts";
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
 * target screen on the left, and the instrument column on the right — the measurement, the record
 * panel and the scorecard. On a narrow window they stack, and what the learner touches comes
 * before what they only watch, so the record panel comes first and the screens that only show
 * follow it.
 *
 * The drill owns the catalogue and the plan: `init()` loads the catalogue and plans the first
 * item, once, on mount.
 */
export default function DrillApp(): JSX.Element {
  const init = useStore((s) => s.init);
  useEffect(() => {
    void init();
  }, [init]);
  return (
    <div className="drill">
      <ItemPicker />
      <div className="drill-wall">
        <RecordPanel />
        <ScorecardPanel />
        <MeasurementPanel />
        <TargetScreen />
      </div>
    </div>
  );
}
