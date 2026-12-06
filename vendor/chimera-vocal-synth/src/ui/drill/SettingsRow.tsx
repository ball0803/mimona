import { Segmented, Slider, Toggle } from "../components/Controls.tsx";
import { useStore } from "../store.ts";
import type { BodyName } from "../body.ts";
import "./drill.css";

/**
 * The settings: the voice, the readings on the mouth, and the playback — in three panels.
 *
 * THE VOICE: the body the target is rendered with. The engine has three calibrated bodies, and a
 * woman's target is not a man's target played higher — the tract is a different size, so the mouth
 * that makes it is a different mouth.
 *
 * THE READINGS: the sound pressure in the tube, the air moving through it, the calipers that mark
 * where the constriction is, and the airway's own cross-sections. Each is the engine's own
 * measurement for the sound being made.
 *
 * THE PLAYBACK: how loud, and how fast. The speed is a speed the word is *rendered* at, not a
 * speed the samples are played at — so a slow word keeps the pitch it has, instead of being
 * resampled down an octave.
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

  return (
    <div className="drill-settings">
      <section className="drill-panel">
        <h3 className="drill-panel-title">Voice</h3>
        <div className="drill-panel-body">
          <Segmented<BodyName>
            label="Body"
            value={body}
            onChange={(b) => void setBody(b)}
            options={[
              { value: "male", label: "Male" },
              { value: "female", label: "Female" },
              { value: "child", label: "Child" },
            ]}
          />
        </div>
      </section>
      <section className="drill-panel">
        <h3 className="drill-panel-title">Overlays</h3>
        <div className="drill-panel-body drill-panel-toggles">
          <Toggle label="Sound pressure" checked={view.pressure} onChange={(v) => setView({ pressure: v })} />
          <Toggle label="Airflow" checked={view.airflow} onChange={(v) => setView({ airflow: v })} />
          <Toggle label="Measurements" checked={view.measurements} onChange={(v) => setView({ measurements: v })} />
          <Toggle label="Grid" checked={view.grid} onChange={(v) => setView({ grid: v })} />
        </div>
      </section>
      <section className="drill-panel">
        <h3 className="drill-panel-title">Output</h3>
        <div className="drill-panel-body drill-panel-sliders">
          <Slider label="Volume" value={volume} min={0} max={1} step={0.05} onChange={setVolume} format={(v) => `${Math.round(v * 100)}%`} />
          <Slider label="Speed" value={speed} min={0.5} max={1.5} step={0.05} onChange={setSpeed} format={(v) => `${v.toFixed(2)}×`} />
        </div>
        <p className={`drill-panel-note${rendering ? " is-busy" : ""}`}>
          {rendering
            ? "Rendering the word at that speed…"
            : "A slower word is rendered slow, so it keeps its own pitch."}
        </p>
      </section>
    </div>
  );
}
