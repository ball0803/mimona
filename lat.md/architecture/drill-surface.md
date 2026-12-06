# The drill surface

The one surface we keep: Chimera's Speak and Play modes, trimmed and re-shaped into a pronunciation drill. Everything else in Chimera's app is removed.

> Chimera ships five modes — Play, Speak, Sing, Beatbox, Bestiary. We keep two and turn them into one drill loop.

## What we start from

The five modes Chimera ships, and the two the product keeps.

Chimera's app is a segmented mode switch over `Play`, `Speak`, `Sing`, `Beatbox` and
`Bestiary` in `src/ui/App.tsx`, rendering `PlayRight` or `SpeakRight` depending on the mode.
`SpeakRight` lives in `src/ui/components/SpeakPanel.tsx` and already provides most of what an
education surface needs: text and IPA input, the IPA pulmonic consonant chart, the tube view, the
stroboscope, and — crucially — a live readout of the sound being produced plus the jaw
position, lip shape and soft-palate state in centimetres.

## What we remove

The modes, panels and subsystems deleted from the upstream app, and why.

- **Sing**, **Beatbox**, **Bestiary** modes and everything they pull in: `SingPanel.tsx`,
  `BeatboxPanel.tsx`, `BestiaryPanel.tsx`, `PianoRoll.tsx`, the MIDI surface, the song and
  beatbox synthesis in `crates/chimera/src/phonetics/{songs,beatbox,sing}.rs`.
- The **plugin bridge** (`src/audio/pluginBridge.ts`, `crates/chimera-plugin`) — a DAW plugin is
  not a learning app.
- The **rig playground** and the 3D creature visuals (`src/rig/`, `src/ui/creature*`).
- The **frontend voice controls** that let a user reshape the voice arbitrarily
  (`VoiceControls.tsx`, `Controls.tsx` voice sliders). A learner is not tuning a synthesiser.
- The **DAW plugin link**, the **volume slider** (the app controls its own output level), and the
  **engine-load readout**, which is an implementation detail of the WASM path we no longer use.

## What we keep, and how it changes

Each kept piece of Chimera's UI and what it becomes in the drill loop.

| Kept piece | Becomes |
| --- | --- |
| Speak mode's text and IPA input | A **target picker**: the drill word, with its focus phoneme highlighted |
| `SpeakRight`'s live readout (Sound, Jaw, Lips, Soft palate) | The **target readout**: what the model does while it plays, as the reference |
| `TubeView` | The **vocal tract view** for the target articulation |
| `VowelMap.tsx` | The **learner's own vowel position**, plotted against the target and the native norm band |
| `Spectrogram.tsx` | A **two-row overlay**: target spectrogram above, learner spectrogram below, aligned on the target's phoneme boundaries |
| `AnatomyView3D.tsx` | The **target articulator position**, shown as the goal the learner is chasing |
| `BodyPad.tsx` | A read-only articulator readout (the learner cannot drag the target) |
| `Stroboscope` | Reused in the target playback to show the airflow and voicing of the target phone |
| `ScoreView.tsx` | Reworked into the **scorecard** panel for the five ELSA-style sub-scores |

## The drill loop

The two kept modes become one loop, in this order:

1. **Play the target.** The model renders the word; the learner hears it, watching the target
   articulator and the target spectrogram. The focus phoneme is highlighted in the timeline.
2. **Record.** The learner repeats the word. The app shows a level meter and a noise-floor check.
3. **Submit.** The attempt is scored post-hoc ([[lat.md/adr/0003-post-hoc-feedback]]).
4. **Review.** The scorecard appears with the five sub-scores, the spectrogram overlay, the
   phoneme timeline diff, the vowel chart, and the coaching instruction.

Play mode as a standalone "browse what the voice can do" surface is dropped: it was a
demonstration of the synthesiser, and the drill loop already exercises the same renderer.

### Playing the target

What the learner can do with the target's own audio, before recording.

- **Play it**, at the speed the engine planned it.
- **Slow play**: the same word at half speed, at the word's own pitch. It is a *render* at that
  speed, not the same samples played slower — resampling would drop the voice an octave, and the
  learner would be learning the wrong sound ([[lat.md/specs/target-spec]]).
- **Scrub it**: the **word ribbon** is the word's own clock in milliseconds, spanning the word's
  own phones. The sound under the hand is the **carriers' own sound, held open** — the engine's own
  Breathe mechanic, so what is heard at a position is that position's constant sound (a steady
  vowel, a steady hiss) and not the phone being articulated over and over. The hand crossing into
  the next phone crosses to that phone's sound; when the hand lets go the word plays on from there
  to its end. The phone sounding at the hand's place is named below the strip, so the consonant or
  vowel and its place in the word are one thing.

**The ribbon is one strip, and it is also the scrubber.** The slider and the phoneme timeline used
to be two pieces; they are one now, because a learner asking "how long is this sound and how
strong is it" was reading two separate displays and holding them together in their head.

| What the ribbon shows | Where it comes from |
| --- | --- |
| **one line** — the word's emphasis over its own time | the engine's own output level, frame by frame |
| the **dashed lines** — the phone boundaries | the plan's own `t0`/`t1` |
| the width between two dashed lines | how long that phone lasts |
| the height of the line between them | how strong that phone sounds |
| an **underline** under the phone that carries the word's weight | the plan's own lexical stress, 0 / 1 / 2 |
| the **phone names** below | the plan's own IPA |
| the **milliseconds** under it | the plan's own time |

The emphasis is **measured, not drawn**: it is the same render the learner is about to hear, so
the shape on the screen is the shape in the sound. A stressed syllable is the tall part of the
line, a weak schwa is a low hump, and a stop's closure is the line at the floor. The stress is
underlined separately from the height, because a phone can be loud without carrying the word's
weight, and a learner has to be able to tell those apart.

The ribbon is also the control. The hand scrubs on it, and the arrow keys walk the phone
boundaries, so the strip is usable without a mouse.


**The voice never dies while the hand is on the word.** A stop's own steady sound is its closure,
and a closure is silence, so a stop carries no voice of its own. Instead, the time a stop occupies
in the word is the **crossfade window** between the carriers on either side of it: a hand crossing
a stop moves the voice from the sound before the stop into the sound after it. The stop is heard
as what it is — a closure with a release, the release played once where the hand arrives at it.
The mix is equal-power, so the level neither dips at a boundary nor steps at one
([[lat.md/specs/target-spec]]).

Scrubbing does not change the **focus** — the sound being drilled is the curriculum's choice,
made from the picker's chips, and a hand moving along the word is navigating inside it. The mouth
still follows the sound, because the playhead is pinned to the hand while it scrubs.

## What the tab must never become

The boundaries this surface must respect, stated as rules.

- A free-form synthesiser playground. Every input is a drill item.
- A place where the learner changes the target to something easier. The focus phoneme is fixed
  per item.
- A place that grades on ASR text ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]).

## Reuse ledger

Where the list of kept upstream files lives, and the rule for keeping it honest.

Every file kept from upstream is listed with what changed, so the trim stays auditable against
the pinned commit rather than becoming an untracked fork. The ledger lives beside the vendored
frontend at `vendor/chimera-vocal-synth/REUSE-LEDGER.md` and is updated in the same commit as
any change to it.

Two things the ledger has to record, because both are consequences of the engine decision
([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]): the files that survive the trim but look
like they belong to a removed subsystem, and the one new file the trim adds — the Tauri adapter
that replaces the WASM facade.
