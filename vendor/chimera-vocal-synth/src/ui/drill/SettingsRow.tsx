import { Chip } from "../components/Screen.tsx";
import { Slider } from "../components/Controls.tsx";
import { BodyPad } from "../components/BodyPad.tsx";
import { useStore } from "../store.ts";
import { PRESETS, sameBody, type BodyName } from "../body.ts";
import "./drill.css";

/**
 * The settings: the voice, the readings on the mouth, and the playback.
 *
 * THE VOICE: the body the target is rendered with. The engine has three calibrated bodies, and a
 * woman's target is not a man's target played higher — the tract is a different size, so the mouth
 * that makes it is a different mouth. The three chips are those bodies; the triangle beside them
 * is every body between them, so the voice can be moved and not only chosen.
 *
 * THE READINGS: the sound pressure in the tube, the air moving through it, the calipers that mark
 * where the constriction is, and the airway's own cross-sections. Each is the engine's own
 * measurement for the sound being made.
 *
 * THE PLAYBACK: how loud, and how fast. The speed is a speed the word is *rendered* at, not a
 * speed the samples are played at — so a slow word keeps the pitch it has, instead of being
 * resampled down an octave.
 *
 * The choices are chips and the numbers are sliders, because that is the design system's own
 * vocabulary (docs/ui-redesign.md → Controls): a chip is a framed label that lights when it is on,
 * and a dial belongs to a synthesiser, not to a learner. The triangle is not a dial — it is a point
 * in the triangle of the three bodies — and it is framed like a chip, so it reads as one of the
 * controls rather than as a picture of one.
 */
export function SettingsRow() {
  const body = useStore((s) => s.body);
  const setBody = useStore((s) => s.setBody);
  const view = useStore((s) => s.view);
  const setView = useStore((s) => s.setView);
  const volume = useStore((s) => s.volume);
  const setVolume = useStore((s) => s.setVolume);
  const speed = useStore((s) => s.speed);
  const setSpeed = useStore((s) => s.setSpeed);
  const rendering = useStore((s) => s.rendering);

  const bodies: { value: BodyName; label: string }[] = [
    { value: "male", label: "Male" },
    { value: "female", label: "Female" },
    { value: "child", label: "Child" },
  ];

  return (
    <div className="drill-settings">
      <div className="drill-settings-line">
        <span className="drill-settings-label">Voice</span>
        <div className="drill-settings-voice">
          <div className="drill-settings-chips" role="radiogroup" aria-label="The voice the target is rendered with">
            {bodies.map((b) => (
              <Chip
                key={b.value}
                toggle={false}
                role="radio"
                aria-checked={sameBody(body, PRESETS[b.value])}
                on={sameBody(body, PRESETS[b.value])}
                onClick={() => void setBody(PRESETS[b.value])}
              >
                {b.label}
              </Chip>
            ))}
          </div>
          <div className="drill-settings-pad">
            <BodyPad />
          </div>
        </div>
        <span className="drill-settings-label">Overlays</span>
        <div className="drill-settings-chips" role="group" aria-label="The readings drawn on the mouth">
          <Chip on={view.pressure} onClick={() => setView({ pressure: !view.pressure })}>
            Sound pressure
          </Chip>
          <Chip on={view.airflow} onClick={() => setView({ airflow: !view.airflow })}>
            Airflow
          </Chip>
          <Chip on={view.measurements} onClick={() => setView({ measurements: !view.measurements })}>
            Measurements
          </Chip>
          <Chip on={view.grid} onClick={() => setView({ grid: !view.grid })}>
            Grid
          </Chip>
        </div>
      </div>
      <div className="drill-settings-line">
        <span className="drill-settings-label">Output</span>
        <div className="drill-settings-sliders">
          <Slider label="Volume" value={volume} min={0} max={1} step={0.05} onChange={setVolume} format={(v) => `${Math.round(v * 100)}%`} />
          <Slider label="Speed" value={speed} min={0.5} max={1.5} step={0.05} onChange={setSpeed} format={(v) => `${v.toFixed(2)}×`} />
        </div>
      </div>
      <p className={`drill-settings-note${rendering ? " is-busy" : ""}`}>
        {rendering ? "Rendering the word at that speed…" : "A slower word is rendered slow, so it keeps its own pitch."}
      </p>
    </div>
  );
}
