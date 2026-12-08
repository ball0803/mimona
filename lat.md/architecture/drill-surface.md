# The drill surface

Say It: Chimera's Speak and Play modes, trimmed and re-shaped into a pronunciation drill — one of the two exercise templates the app ships.

> Chimera ships five modes — Play, Speak, Sing, Beatbox, Bestiary. We keep two and turn them into one drill loop, and that loop is the production template.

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
| `BodyPad.tsx` | The **voice control**: the body as a point in the triangle between male, female and child, dragged to any body in between |
| `Stroboscope` | Reused in the target playback to show the airflow and voicing of the target phone |
| `ScoreView.tsx` | Reworked into the **scorecard** panel for the five ELSA-style sub-scores |

### The two templates

Say It is one of the two exercise templates the app ships, and the shell switches between them.

| Template | The learner | What it measures | Where it is described |
| --- | --- | --- | --- |
| **Say It** — production | says a word, and the app measures it against native speakers | the learner's own production | this document |
| **Hear It** — perception | listens, and says which one they heard | whether they heard a difference | [[lat.md/architecture/exercise-runtime]] |

The two are different quantities, so they are separate surfaces and separate session tables: a
perception run never touches the scorecard, and an attempt never becomes a perception run. The
switch is the app shell's own (`src/App.tsx`), a radiogroup over the two templates, so the
keyboard reaches both. The group carries a third chip as well — the learner's own dictionary,
which is not an exercise template but shares the switch, and hands the drill a word to practise
([[lat.md/architecture/store]] → *The word corpus*).

## The drill loop

The two kept modes become one loop, in this order:

1. **Play the target.** The model renders the word; the learner hears it, watching the target
   articulator and the target spectrogram. The focus phoneme is highlighted in the timeline.
2. **Record.** The learner repeats the word. The app shows a level meter and a noise-floor check.
3. **Measure.** The engine takes the capture, trims the silence off it, lines it up with the
   plan's phones and answers with what it measured ([[lat.md/adr/0009-the-engine-measures-the-learners-attempt]]).
   The attempt is then **written to the learner store** — the word the learner practised, the
   attempt itself, and the link between them — so the record of what was said outlives the screen
   ([[lat.md/architecture/store]] → *The word corpus*).
4. **Review.** The attempt panel shows the target's IPA against the IPA the engine heard, the
   learner's own waveform, and every phone with what is off about it. The scorecard appears when
   the scoring service is built.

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
| the **learner's own line** over it, once they have spoken the word | the engine's measurement of their capture |
| the **sounds they actually made**, under each column | the engine's own reading of the capture |
| the **lengths they held**, against the model's planned ones | the engine's own measurement, on the model's own scale |

The emphasis is **measured, not drawn**: it is the same render the learner is about to hear, so
the shape on the screen is the shape in the sound. A stressed syllable is the tall part of the
line, a weak schwa is a low hump, and a stop's closure is the line at the floor. The stress is
underlined separately from the height, because a phone can be loud without carrying the word's
weight, and a learner has to be able to tell those apart.

The ribbon is also the control. The hand scrubs on it, and the arrow keys walk the phone
boundaries, so the strip is usable without a mouse.

**The learner's own voice is drawn over the model's, across the whole word.** The two utterances are
different lengths — the learner spoke for their own length — so they cannot share a clock, and a
line pinned to the sounds the engine happened to measure starts wherever the first of them starts,
which is not where the model's line starts. The learner's whole capture is therefore drawn across
the word's own span, one factor for all of it, so both lines start together and end together however
slowly or quickly the word was said ([[lat.md/adr/0009-the-engine-measures-the-learners-attempt]]).
Each line is scaled against **its own** loudest moment, so the two are a comparison of shape —
where the stress went — and not of absolute loudness, which the attempt panel's numbers carry.

Under the model's own sounds, each column says which sound the learner actually made: the sound
the engine aligned them to, the vowel they made when it was nearer to another, and the engine's
own empty-set mark for a sound they did not make. Under that, each sound's length is the length
they actually held — the lengths are **not** rescaled with the line — drawn at the **model's**
seconds-per-pixel against the model's own planned length, so a sound they dragged out is a visibly
longer bar, one they hurried through is a visibly shorter one, and a word said slowly is a longer
set of bars whatever the line above them does. A sound they added is a tick where it fell.

This is the same engine's measurement the attempt panel shows, drawn on the strip the learner is
already reading, so "my stress is on the wrong syllable" is answered where the question is asked.
The ribbon **measures**; it does not score ([[lat.md/specs/scoring-spec]]).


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

### The attempt panel

What the engine measured of the learner's own voice, in the learner's own terms.

The panel is the width of the whole drill and sits under the wall, because it holds two things
side by side that each need the room: the target's IPA and the IPA the engine heard, and the
learner's own waveform.

| What it shows | Where it comes from |
| --- | --- |
| the **target row** — the plan's own IPA, one column per phone | the plan's phones, and the stress mark the plan puts on the phone that carries the word's weight |
| the **heard row** — the IPA the engine aligned the learner against, in the same columns | the engine's own alignment of the capture against the plan |
| a sound the learner **added**, written in parentheses in the column it fell before | the engine's extra sounds, and the nearest calibrated vowel for each |
| the **waveform** — the learner's own envelope, with the plan's planned length under it and the learner's own hold under that | the engine's measurement of the capture: its envelope, its phone spans, and the plan's own durations |
| the **phone table** — `Sound`, `Match`, `What is off` | the engine's measurement of every phone of the plan |

The two IPA rows are read against each other, because that is the question the learner is asking:
the target's symbols above, and what their own voice was aligned to below. A phone the learner
did not make is the engine's own empty-set mark, and a sound they added is in parentheses. Both
are yellow, the colour the rest of the app uses for a sound that was not made.

**The heard IPA is an alignment, not a transcript.** The engine lines the capture up with the
plan's phones and writes what it found in each of them; it does not recognise words. The panel
says so on its face, and the reference it is measured against is the target the engine rendered
for this body — never a native speaker's ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]).

**The panel measures; it does not score.** Every number in it is a measurement, and each one
names what it was measured against: a vowel's match is against the model's own vowel targets, a
consonant's length against the plan's. The scorecard's five sub-scores are the scoring service's
business, and that service is not built yet ([[lat.md/specs/scoring-spec]]).

**A capture with nothing in it says so, and offers nothing that would fail.** A silent capture
is measured as nothing — the engine trims the silence away and finds no voice — so the attempt
panel shows the engine's reason instead of a waveform and a table, and the record panel offers no
playback of the capture, because there is no capture to play. The panel never offers a control
that cannot work: a WAV with no audio in it is a file no browser can decode, and a learner who
clicked "play it back" on one would have been told about a buffer and a codec instead of about
their own voice.

### The settings

The three settings that shape the target live in one strip at the foot of the target screen, so
they are read with the sound they change and they are inside its frame.

| Setting | What it is | What it is drawn as |
| --- | --- | --- |
| **voice** | the body the target is rendered with — any point in the triangle between male, female and child | the triangle pad, with the three calibrated bodies named by chips beside it |
| **overlays** | the four readings drawn over the mouth: sound pressure, airflow, measurements, grid | four chips, each lit when its reading is on |
| **output** | how loud the target plays, and how fast the word is rendered | a bounded pair of sliders |

The chips are the design system's own control for a choice that is on or off
(`vendor/chimera-vocal-synth/docs/ui-redesign.md` → Controls), and the numbers are sliders because
a dial belongs to a synthesiser, not to a learner. The strip is bounded rather than stretched, so
each slider's label sits beside its own value instead of at the far edge of the panel.

**The voice is a continuous body, not a choice of three.** The engine blends its three calibrated
bodies continuously, so the drill does too: the pad is the whole triangle, and the chips name the
three corners of it. Dragging shows the body at once and rebuilds the voice when the hand lets
go, because a woman's target is not a man's target played higher — the tract is a different size,
so the mouth that makes it is a different mouth. The body is carried as the engine's own mix, so
the target's anatomy, its pitch and its vowel targets are all that body's
([[lat.md/specs/target-spec]]).

**The new body shows at once, and the voice follows the render.** Planning a word is arithmetic,
and it costs nothing next to rendering it, so the drill asks for the plan first and adopts it — the
phone timeline, the focus phone's articulation, the formant targets, the mouth's resting shape —
before it renders the track. The body the learner just chose is therefore on screen immediately,
and the voice for it arrives when the render does. The drill does not blank itself either: a body
change is a re-render, not a new target, so what is already on screen stays.

The browser preview shows the same continuum, because it runs the drill's own core compiled to
WebAssembly rather than replaying per-body renders, and it runs that engine in Web Workers, so
the page that draws the drill never waits on the render
([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]).

**A still screen costs nothing.** Every canvas on the drill asks one gate whether a frame drawn now
can show anything new — the last input, the store's last change, whether the sound is playing — and
stops asking for frames at rest; a canvas scrolled out of view is not drawn at all. Measured on the
drill at rest, the main thread went from 413 ms a second (41% of one core) to 73 ms (7%). While the
target plays every loop still draws every frame, and the head, which blinks when nothing else
happens, is slowed to ten frames a second rather than stopped.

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
like they belong to a removed subsystem, and every new file the trim adds outside the vendored
tree. That is more than one file now: the Rust core extraction (`crates/drill-core`), the
WebAssembly adapter for the development-only preview (`crates/drill-wasm`), the browser-side dev
bridge (`src/dev/`) and the test helper that asks the engine for its ground truth
(`tests/engine.ts`)
([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]).
