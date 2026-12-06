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
  export default function DrillApp(): ReactElement;
}
