import { Screen } from "../components/Screen.tsx";
import { LevelMeter } from "./LevelMeter.tsx";
import { useStore } from "../store.ts";
import "./drill.css";

/**
 * The record panel: the only thing the learner touches.
 *
 * One action, one button: the recording starts and stops with the same amber button, so there is
 * never a choice between two primaries. Beside it, the target's own audio can be played — as
 * fast as the engine plans it, or slowly — and the word and the focus phone are restated, so the
 * learner always knows what to say.
 *
 * THE SLOW BUTTON IS SLOW IN THE RIGHT WAY: it plays the word the engine planned slowly, so the
 * pitch is the word's own pitch. Playing the same samples slower would drag the voice down an
 * octave with them, and the learner would be learning the wrong sound.
 *
 * The meter is the microphone's own: the level, the room's noise floor, and — when the level sits
 * on the floor — the plain fact that the level means nothing.
 */
export function RecordPanel() {
  const phase = useStore((s) => s.phase);
  const word = useStore((s) => s.word);
  const focus = useStore((s) => s.focus);
  const error = useStore((s) => s.error);
  const trajectory = useStore((s) => s.trajectory);
  const attempt = useStore((s) => s.attempt);
  const level = useStore((s) => s.level);
  const noiseFloor = useStore((s) => s.noiseFloor);
  const rendering = useStore((s) => s.rendering);
  const startRecording = useStore((s) => s.startRecording);
  const stopRecording = useStore((s) => s.stopRecording);
  const playTarget = useStore((s) => s.playTarget);
  const playSlow = useStore((s) => s.playSlow);
  const replayAttempt = useStore((s) => s.replayAttempt);

  const recording = phase === "recording";
  const planning = phase === "loading";
  const atFloor = recording && level <= noiseFloor + 0.01;
  const warning = atFloor ? (noiseFloor > 0.02 ? "The room is too loud" : "No speech detected") : null;
  const state =
    phase === "recording" ? "Measuring" : phase === "played" ? "Playing" : phase === "loading" ? "Planning" : phase === "error" ? "Error" : "Ready";
  const playable = !!trajectory && trajectory.samples.length > 0;
  const hasClip = !!attempt?.clip;

  return (
    <Screen title="Record" sub={state} className="drill-record" focus label="Record the target word">
      <div className="drill-record-body">
        <div className="drill-record-now">
          <span className="drill-record-word">{word.toUpperCase()}</span>
          {focus && <span className="drill-record-focus">{focus}</span>}
        </div>
        <div className="drill-record-actions">
          <button
            type="button"
            className={`act-primary${recording ? " on" : ""}`}
            onClick={() => (recording ? stopRecording() : void startRecording())}
            disabled={planning}
          >
            {recording ? <span className="drill-act-square" aria-hidden="true" /> : <span className="drill-act-dot" aria-hidden="true" />}
            {recording ? "Stop" : "Record"}
          </button>
          <button type="button" className="chip" onClick={() => void playTarget()} disabled={!playable || planning}>
            Play the target
          </button>
          <button type="button" className="chip drill-slow" onClick={() => void playSlow()} disabled={!playable || planning || rendering}>
            {rendering ? "Rendering…" : "Slow play"}
          </button>
          {hasClip && (
            <button type="button" className="chip" onClick={() => void replayAttempt()}>
              Play it back
            </button>
          )}
        </div>
        <div className="drill-record-level">
          <LevelMeter />
        </div>
        {attempt && attempt.measuredCount > 0 && (
          <p className="drill-attempt-line">
            <span className="drill-attempt-count">
              {attempt.madeCount} of {attempt.measuredCount} measured sounds made
            </span>
            <span className="drill-attempt-note">Measured against the model, not native speakers</span>
          </p>
        )}
        {attempt?.reason && <p className="drill-attempt-line">{attempt.reason}</p>}
        {warning && <p className="act-error drill-warn">{warning}</p>}
        {error && <p className="act-error drill-warn">{error}</p>}
      </div>
    </Screen>
  );
}
