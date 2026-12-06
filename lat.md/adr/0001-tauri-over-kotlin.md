# ADR-0001 — Tauri (React + Rust) over Kotlin for Linux and Android

**Status:** Accepted

**Context.**
Phoneme Coach must ship on **Linux** and **Android** from one codebase. The user offered two
shapes: Tauri (React + Rust) or Kotlin, and left the choice to us.

Three facts decide it. First, Chimera's entire UI is already React 19 + TypeScript + Vite and
already MIT: `src/ui/components/` holds the spectrogram, the spectrum view, the F1/F2 vowel chart
(`VowelMap.tsx`), the 3D anatomy view (`AnatomyView3D.tsx`) and the articulator pad
(`BodyPad.tsx`), and `src/ui/analysis.ts` already exposes per-vowel F1/F2 targets as
`VowelPoint`. The user asked us to reuse that UI and only tweak it.

Second, Chimera's core is Rust: the vocal-tract model, the planner, and the analysis code
(`crates/chimera/src/analysis/{lpc,fft,pitch}.rs`) are all Rust, and the local toolchain already
carries `rustc 1.99.1` with the `wasm32-unknown-unknown` target.

Third, the brief is to keep **only the Speak and Play tabs** and adapt them for education — a
small, focused surface, not a new product.

Kotlin would mean Jetpack Compose for Android and a second stack for Linux desktop, so two
codebases and two UIs. Every one of Chimera's components would have to be rewritten before the
first feature could exist.

**Decision.**
We will build Phoneme Coach as a **Tauri v2 application**: a Rust core wrapping Chimera's
crates, with Chimera's own React + TypeScript UI as the frontend, shipping to **Linux** and
**Android** from one codebase.

- **Reuse, do not rewrite.** Chimera's React components are vendored and trimmed, not
  reimplemented. See [[lat.md/architecture/tauri-client]].
- **Rust core, natively.** Chimera's `chimera` crate is used as a Rust dependency and driven
  through Tauri commands, replacing the WASM + AudioWorklet path with a native call on both
  platforms.
- **The tab surface is Speak + Play only.** Sing, Beatbox and Bestiary are removed. See
  [[lat.md/architecture/drill-surface]].
- **Kotlin is rejected** for v1. A native Android client may be added later only if the Tauri
  WebView proves unable to capture microphone audio reliably on Android.

**Consequences.**
- (+) The education UI is a *trim* of an existing MIT UI, not a rewrite. Spectrogram, vowel chart
  and 3D anatomy come for free.
- (+) One codebase and one language for the core; no Rust↔Kotlin FFI layer.
- (+) Native Rust means the 48 kHz synthesis runs without the WASM copy cost that the browser
  path pays — material on a phone.
- (−) Tauri v2's Android ecosystem is younger than Kotlin's. Microphone capture goes through the
  Android WebView's `getUserMedia`, which requires explicit permission handling; this is a known
  risk and is verified early, in [[lat.md/plans/work-plan]] task T1.3.
- (−) Rust for the core means the analysis stack is written twice for two audiences: Rust for the
  app, and Python for the offline corpus tooling (MFA, Whisper). That split is deliberate — see
  [[lat.md/architecture/scoring-service]].
- (−) Vendoring Chimera's UI means carrying its `package.json` dependency set (react 19.3.1,
  three 0.186.1, zustand 5.0.16) and taking responsibility for its upkeep.
- Inherited constraint: the Tauri app must not fork behaviour by platform. One Rust core, one
  React UI, two packaging targets.
