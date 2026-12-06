import { Screen } from "../components/Screen.tsx";
import { SpectrumView } from "../components/SpectrumView.tsx";
import { Spectrogram } from "../components/Spectrogram.tsx";
import { VowelMap } from "../components/VowelMap.tsx";
import { useStore } from "../store.ts";
import "./drill.css";

/**
 * The measurement screen: where the learner's voice is, against the target's.
 *
 * A vowel is measured in the vowel space (the chart the catalogue's reference vowels make) and a
 * consonant in the spectrum (the target's transfer function with the learner's own spectrum over
 * it). Under both, the learner's live spectrogram.
 *
 * Nothing here is a score. The marker and the curve are the live reading of the microphone, and
 * the panel says so: the scoring service is not built, so there is nothing to compare them with
 * yet ([[lat.md/specs/scoring-spec]]).
 */
export function MeasurementPanel() {
  const focusPhone = useStore((s) => s.focusPhone);
  const kind = focusPhone?.kind ?? null;
  const vowel = kind === "vowel";
  const sub = focusPhone ? `${focusPhone.ipa} ${vowel ? "Vowel chart" : "Spectrum"}` : "Spectrum";
  return (
    <Screen title="Measurement" sub={sub} className="drill-measure" watch label="The learner's live voice against the target's">
      <div className="drill-measure-main">{vowel ? <VowelMap /> : <SpectrumView />}</div>
      <div className="drill-measure-water">
        <Spectrogram />
      </div>
      <p className="drill-measure-note">Live reading — not a score</p>
    </Screen>
  );
}
