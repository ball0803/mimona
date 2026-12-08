# Target spec

The contract for everything the app knows about the thing the learner is being asked to say: its audio, its exact phoneme timings, and the physical parameters to score against.

> A target is audio, a phoneme timeline, and the model's own parameters for those phonemes. All three come from the same `Plan`, so they cannot disagree.

## Version

`version: 1`. Bumped only for a breaking change; additive fields do not bump it.

## Shape

The JSON shape of a target: audio, phoneme timings, and the model's parameters for them.

```json
{
  "version": 1,
  "word": "buttercup",
  "body": { "female": 1, "child": 0 },
  "focus": "ə",
  "audio": {
    "sample_rate": 48000,
    "encoding": "pcm_s16le",
    "samples": [ /* interleaved mono */ ],
    "duration_s": 1.42
  },
  "phonemes": [
    {
      "ipa": "s",
      "t0": 0.05,
      "t1": 0.16,
      "stress": null,
      "kind": "consonant",
      "targets": {
        "dominant": ["ttX", "ttY", "jaw"],
        "areaCm2": 0.085,
        "formantsHz": [],
        "artic": { "ttX": 6.6, "ttY": 8.8, "jaw": 0.3 }
      },
      "durationTargetS": 0.12
    },
    {
      "ipa": "ʌ",
      "t0": 0.16,
      "t1": 0.29,
      "stress": 1,
      "kind": "vowel",
      "targets": {
        "dominant": [],
        "areaCm2": null,
        "formantsHz": [660.0, 1720.0, 2410.0],
        "artic": { "jaw": 0.78, "tbX": 6.1, "tbY": 6.3 }
      },
      "durationTargetS": 0.14
    }
  ],
  "totalDurationS": 0.42
}
```

The JSON Schema for this contract lives at `schemas/target-spec.schema.json` in the repository
root, and the Rust core's types are checked against it by hand.

## Field provenance

Every field comes from one upstream source, so nothing is hand-computed.

| Field | Source | API |
| --- | --- | --- |
| `phonemes[].ipa`, `t0`, `t1`, `stress`, `kind` | the `Plan`'s segments | `plan_phrases`, `PlanOptions.english_speech = true` |
| `phonemes[].targets.dominant` | the phoneme's dominant articulators | `PhonemeDef` in the inventory |
| `phonemes[].targets.areaCm2` | target constriction area — **fricatives only**, `null` elsewhere | `PhonemeDef.area` |
| `phonemes[].targets.artic` | articulator coordinates in cm | `PhonemeDef.targets` (`ArticPatch`) |
| `phonemes[].targets.formantsHz` | F1, F2, F3 | `vowel_table().formants` |
| `phonemes[].durationTargetS` | target duration | `PhonemeDef.dur` |
| `samples` | the rendered buffer | `HumanVoice` + `schedule(plan.gestures)` |
| `body` | the body's mix | `BodyMix` (female and child shares) |

Field names are **camelCase** on the wire: the Rust types serialise with
`#[serde(rename_all = "camelCase")]`, and the JSON Schema at
`schemas/target-spec.schema.json` is the authority.

The plan's segments are the source of the IPA, and the planner **expands** some symbols before
rendering — `ɚ` becomes `ɝ`, the r-coloured vowel the model actually renders. The IPA the
learner sees must therefore come from the plan, never from the lexicon's G2P string.

## The body

`body` is the body the target was rendered with, carried as the engine's own **mix**: the female
share and the child share, each between 0 and 1.

The three calibrated bodies are its corners — `{0, 0}` is the adult male, `{1, 0}` the adult
female, `{0, 1}` the child — and the engine blends them continuously, so the drill does too
([[lat.md/architecture/drill-surface]]).

A body is a body, not a name, because every part of the target follows from it: the anatomy the
mouth is drawn on (`BodyMix::body()`), the pitch the voice is rendered at (the presets' pitches
blended geometrically, because a pitch blends geometrically), and the vowel's own articulation
and formants (`vowel_artic` and the vowel table, blended by the body's weights). A target that
names a body instead of carrying it could only ever be one of three.

The IPC commands take the same mix, and they also accept the three preset names, so a caller that
knows only "female" still works. An unknown name is an error, not a silent fall back to the male
body.

## Articulator keys

The 17 articulator keys, in the order the model uses them.

`artic` is a sparse map over the 17 `ArticKey`s, in the order of `ArticKey::ALL`: `jaw`,
`tbX`, `tbY`, `ttX`, `ttY`, `ttCurl`, `root`, `lipAp`, `lipProt`, `lipWidth`, `labiodental`,
`velum`, `larynx`, `epilarynx`, `ventricular`, `lateral`, `dorsum`. All values are **centimetres**.

Only the keys that matter for that phoneme are present — `dominant` says which ones the learner
is actually being asked to move, and the sparse map carries their coordinates.

## Focus phoneme

`focus` names the phoneme the drill is about. It must be present in `phonemes`, and the client
highlights it in the timeline. The focus is fixed per item and the learner cannot change it
([[lat.md/product/curriculum]]).

## The word path

How a word becomes IPA, and which G2P is authoritative.

Text goes through Chimera's own CMUdict G2P, not eSpeak: the local eSpeak output is not
inventory-safe (see [[lat.md/research/environment]]). Where a word is out of vocabulary, the
client falls back to the eSpeak path with a documented normalisation and marks the item as
`g2p_source: "espeak"` so a bad transcription is visible rather than silent.

## Isolation mode

A drill item may request an **isolated** target phoneme: the word rendered with the focus phoneme
carried by a minimal pair, so the learner hears the sound on its own. It uses the same
`Plan`-shaped contract; only the `phonemes` array differs.

## The trajectory

A target's **trajectory** is the target plus the mouth that made it: the articulators at every
moment, the vocal-tract geometry those articulators produced, and the voice's own telemetry. The
`word_trajectory` command returns it.

It is not a new contract — it carries the same `spec`, the same audio — but it is what the client
draws, so it is specified here.

```json
{
  "spec": { /* the target, as above */ },
  "samples": [ /* the rendered audio */ ],
  "sampleRate": 48000,
  "rate": 30,
  "frames": [
    {
      "t": 0.033,
      "artic": [ /* the 17 articulators, in the engine's order */ ],
      "frame": { /* the vocal-tract geometry, as the renderer draws it */ },
      "tele": { /* the voice's telemetry at this moment */ }
    }
  ]
}
```

| Field | Source | API |
| --- | --- | --- |
| `frames[].artic` | the articulator bank's own state during the render | `HumanVoice.artic.x` |
| `frames[].frame` | the tract's geometry for that articulation | `HumanVocalTract::compute_new` |
| `frames[].tele` | the voice's snapshot | `HumanVoice::telemetry` |
| `rate` | the track's cadence | 30 frames a second |

**The frames come from the same render that makes the audio.** A frame is the geometry of the
articulation that was sounding at that moment, not a pose chosen to look right — so the picture
and the sound cannot disagree.

**The frames are not blended.** Each articulation's outline has its own number of points, so two
frames cannot be interpolated into one. The client shows the nearest frame.

**Why the whole track at once.** A geometry request per animation frame would put sixty requests
a second on the bridge, which is what [[lat.md/adr/0006-tauri-engine-adapter-over-wasm]] rules out. The track is fetched once,
before the sound plays, and the client looks up the frame for the playhead.

### The speaking rate

`word_trajectory` takes an optional `rate`: the speed the word is **planned** at, `1` being the
speed the engine plans it and the default. It is a time scale, not a playback rate.

The engine's planner divides every segment's duration by the rate and leaves the pitch alone
(`plan_timed`, in `crates/chimera/src/phonetics/planner.rs`), so a word planned at `0.5` is the
same voice at the same pitch, held longer: the same articulators, the same vowel shapes, the same
formants, the same f0 targets. The planner's own ramp scaling only applies above rate 1
(`shorten_timing`), so a slower plan stretches the phones without touching the pitch.

This matters because the alternative is resampling. A browser playing the same samples at
`playbackRate 0.5` halves every frequency — an octave down — so the learner hears a different
voice, and a learner told to imitate the model would be imitating the wrong one. The client never
resamples: it asks the engine for the word it wants at the speed it wants.

| `rate` | the word |
| --- | --- |
| `1` (the default) | as the engine plans it |
| `0.5` | the same word at half speed, at the same pitch |

A rate changes the target's own timings — a slow plan's phones are longer — so the client scrubs
and times the track it is given. The drill's own measurement does not depend on them: it compares
the learner's vowels with the model's calibrated vowel targets, which are the same at every rate
([[lat.md/architecture/drill-surface]]).

### The held phone

`word_sustain(word, body, phone_index, seconds)` holds one phone of the word open. The engine
plans that phone alone, with its own length stretched and the phrase left open
(`PlanOptions.open_end`). What comes back is the phone's constant sound.

**The hold is not a slice of the word.** Playing a slice again articulates the phone over and
over, and a learner asked to imitate that hears a stutter, not a sound. So the phone is planned
alone, at its own IPA, and held.

**A diphthong's halves are held separately.** The planner expands a diphthong into two phones,
and each half is planned on its own, so what is held at a position is that position's own sound
and not the nucleus it belongs to.

**A stop has no steady sound of its own.** It is a closure and a release, and a closure is
silence. So a stop is not looped, and it is not a carrier: the hold's steady part of a stop is
the closure, and the release follows it at the end.

**The voice never dies while the hand is on the word.** The phones that have a steady sound — the
**carriers** — are what the scrub is built from. A stop's own time in the word is the
**crossfade window** between the carriers on either side of it, so a hand crossing a stop moves
the voice from the sound before the stop into the sound after it, and the stop is heard as what
it is: a closure with a release. A stop with no carrier on one side is held on the other side's
carrier.

**A stop's release is an event, not a carrier.** It is played once, where the hand arrives at
the stop, and it is not repeated while the hand stays there. A hand that reaches the same stop
again hears the release again.

The drill's focus phones are vowels and fricatives ([[lat.md/product/curriculum]]), and those
hold properly.

The hold carries its own loop region: where the steady part starts and ends, and where the sound
begins. The client loops that region for the carriers, and crosses from one carrier's hold to
the next over the window between them, so what is heard at a position is that position's own
sound, on a loop, at the voice's own pitch — and, at a stop, the voice crossing it.

## What the target is not

The boundaries of the target contract, stated as things it does not carry.

- It is not a score, and it carries no judgement of the learner.
- It is not a natural-speech recording. It is the model's rendering, used for ground truth.
- It does not carry the reference norms — those belong to the scoring service
  ([[lat.md/specs/scoring-spec]]).
