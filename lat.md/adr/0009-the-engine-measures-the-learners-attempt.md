# ADR-0009 — The engine measures the learner's own attempt, and the IPA reading is aligned to the target

**Status:** Accepted

**Context.**

The drill asks the learner to say a word and then shows them what they said. Until now that answer
was worked out in the browser: the capture was cut into stretches of voice, each stretch was
measured for its first two formants by an FFT peak pick, and the stretches were paired with the
plan's vowels by length — the longest stretch took the first vowel, the next longest the second.
The reference was the engine's own target for that vowel, for that body, and the panel said so
plainly: a measurement against the model, never a score.

That answer was thin in three ways, and each of them is a thing a learner can hear.

- **The capture was never cut.** The recording kept the silence before the word, the silence after
  it and every long pause inside it. The learner pressed stop and heard a long empty room with a
  word somewhere in it.
- **The measurement was a peak pick.** An FFT peak pick is the honest label for what the live vowel
  chart shows, and it was honest there. But it is not the measurement the scoring contract asks
  for — LPC at order 12 — and the difference shows up as a vowel that is called wrong when the
  learner was close, or called right when they were not.
- **The playback did not move.** The learner's own clip was played through the transport without
  the transport's playhead moving, so the mouth stood still while the learner heard themselves. The
  target's playback animated the mouth from the track's frames; the learner's playback animated
  nothing, because there was no playhead to animate from.

There was a fourth question, the one the learner would ask first: **what did the system hear?**
The honest answer is that the project cannot recognise free speech. There is no recogniser in it,
there is no phoneme recognition, and the graph says so in three places at once: the rules forbid
grading on ASR text, the vision says transcription is "a flag or a provider, never the product",
and the scoring service that would have carried a forced aligner is not built.

**Decision.**

The engine measures the learner's own attempt, and what it reports is **aligned**, not recognised.

- **The engine measures it.** `crates/drill-core/src/measure.rs` measures the capture: the level,
  the pitch by YIN, the formants by LPC at order 12 — the measurements the vendored engine already
  carries, used rather than re-implemented. The browser's own measurement is removed, so there is
  one measurement and not two that can disagree.
- **The engine trims it.** The silence before the word, the silence after it and every pause
  longer than half a second inside it are cut, and the clip the learner hears back is the audio
  that was measured. The trim is reported, so the drill can say how much was taken off.
- **The IPA reading is an ALIGNMENT.** The target's phone sequence is known before the learner
  speaks, so the capture is lined up against it — a monotonic alignment of the learner's voiced
  stretches to the plan's vowels — and the reading is what the alignment says the learner
  produced: the target's own IPA, with a substituted vowel shown as the vowel they made, a phone
  they did not make shown as `∅`, and a sound they added shown in parentheses. It is not a free
  transcription and it is never presented as one. A phone the alignment cannot place acoustically
  is reported as the target's own, not guessed at.
- **The learner hears themselves with the mouth moving.** The transport's playhead moves while the
  learner's clip plays, and a time map carries the learner's time onto the target's, so the mouth
  shows the articulation of the phone the learner was on while their own voice is heard.

**Consequences.**

- **(+) The learner's own voice comes back trimmed and alive.** The dead air is gone and the mouth
  moves with the sound, which is the difference between hearing a recording and hearing yourself.
- **(+) The measurement is the one the contract asks for.** LPC at order 12 and YIN for pitch are
  what `lat.md/specs/scoring-spec` names, so the numbers the drill shows are the numbers the
  scoring service will read, not a second opinion.
- **(+) The learner's span of every phone is known.** `t0`/`t1` per phone — the learner's own
  timing — is what the scorecard's `learner` block needs, so the service's shape is now fed by the
  engine instead of waiting for an aligner.
- **(+) One measurement, not two.** The browser's peak pick and a longest-stretch pairing are gone.
  A measurement that could disagree with the engine's could not be checked against it.
- **(−) The IPA reading is only as good as the alignment.** It is right when the learner said the
  word, and it says "∅" or "(symbol)" when they did not — but it is not a hearing. The drill says
  so on the panel, in the same register as the scorecard's "not scored yet".
- **(−) The reference is the model, not a native speaker.** The comparison is against the target
  the engine rendered for the body the learner chose. There is no native-speaker reference
  distribution in the app, so nothing here is a score and nothing here claims anything about a
  native speaker.
- **(−) The measurement runs in the engine, so the browser preview carries the audio over its
  boundary.** The capture crosses as base64 of f32 samples — about 250 kB for a second of speech.
  It is a development-only cost and it is paid once, after the recording stops.

**Related.**

- [[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]] — identity is measured
  acoustically; a model reading is a cross-check, never the verdict.
- [[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]] — the preview runs the drill's own
  core, so the attempt is measured by the same code in the browser as in the app.
- [[lat.md/specs/scoring-spec]] — the scorecard this measurement feeds.
- [[lat.md/architecture/drill-surface]] — where the attempt is shown.
