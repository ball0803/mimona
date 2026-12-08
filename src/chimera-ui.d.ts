/**
 * The drill's boundary.
 *
 * WHY A DECLARATION AND NOT AN IMPORT: the app's TypeScript program covers `src/` only, with
 * stricter settings than the vendored tree's own program. Compiling the drill inside the app's
 * program would report hundreds of errors that have nothing to do with the app — the vendored
 * sources have their own typecheck (`npm run typecheck:frontend`), and the drill's own contract
 * (`vendor/chimera-vocal-synth/src/ui/contract.ts`) is where the shapes are declared.
 *
 * So the app names the drill through one module specifier: the shape is declared here, and Vite
 * resolves it to the vendored file (`resolve.alias` in `vite.config.ts`).
 */
declare module "@chimera/drill" {
  import type { ReactElement } from "react";
  /**
   * The drill.
   *
   * @param word the word to practise, when the app has chosen one for the learner
   */
  export default function DrillApp(props: { word?: string | undefined }): ReactElement;
}

/**
 * The drill's own panels and chips.
 *
 * The same reasoning as `@chimera/drill`, and the same reason the screen uses them: the design
 * system is the vendored tree's, so the screen's frames, titles and buttons are the drill's own
 * components rather than a second set of rules that would drift from them.
 */
declare module "@chimera/ui" {
  import type { ButtonHTMLAttributes, ReactElement, ReactNode } from "react";

  /** One screen on the wall: a black panel with a thin frame and a single-stroke title. */
  export function Screen(props: {
    title?: string;
    sub?: string;
    lead?: ReactNode;
    focus?: boolean;
    watch?: boolean;
    className?: string;
    tools?: ReactNode;
    children: ReactNode;
    label?: string;
  }): ReactElement;

  /** A framed caps button; `on` lights it and sets aria-pressed (a toggle) unless it's a plain action. */
  export function Chip(
    props: ButtonHTMLAttributes<HTMLButtonElement> & {
      on?: boolean;
      toggle?: boolean;
      tone?: "slot0" | "slot1" | "slot2" | "slot3" | "amber";
    },
  ): ReactElement;
}

/**
 * The playback transport: the audio and the playhead.
 *
 * WHY THE SCREEN PLAYS THROUGH IT: the transport holds the one `AudioContext` and the one master
 * gain of the whole app. A second context would mean a second master volume and a second thing
 * to wake up, and the drill's own sound would not be the sound the learner hears. So the screen
 * asks the transport to play the engine's samples — it never makes an `AudioContext` of its own.
 *
 * The transport reads two things off a track: its samples and their sample rate. That is all this
 * declaration says, because that is all it uses.
 */
declare module "@chimera/transport" {
  /** A track the transport can play: the audio, and the rate it is at. */
  export interface TransportTrack {
    /** the audio, mono */
    samples: number[];
    /** the audio's sample rate (Hz) */
    sampleRate: number;
  }

  /** Wake the audio context up: a context may only start inside a gesture. */
  export function wake(): void;

  /** Play a track. */
  export function play(
    track: TransportTrack,
    opts?: { from?: number; volume?: number },
  ): Promise<void>;

  /** Stop the audio and put the playhead back at the start. */
  export function stop(): void;

  /** Whether the audio is playing now. */
  export function isPlaying(): boolean;
}
