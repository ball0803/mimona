# Product intent

Who Phoneme Coach is for and what "native speaking" means here as a goal that can be measured.

> The stated aim is to accomplish native speaking. This section turns that into a measurable target and a scope.

## The goal, made measurable

"Native speaking" is the aim. For it to steer design it has to be decomposed into things the app
can measure, and every one of them must be expressed against a **native-speaker reference**
([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]).

| Native-speaking property | What the app measures | Reference |
| --- | --- | --- |
| Right sounds | the target phone's acoustic signature at its aligned slot | native per-phone distribution |
| Right vowels, right position | LPC F1/F2/F3 of the learner's vowel frames | `vowel_table()` targets + native norm band |
| Native rhythm | phoneme durations against the native per-phone distribution, by word position | TSP alignments |
| Native stress | F0 contour shape and stress-peak position | the target's contour, checked against native norms |
| Native fluency | attempt-level consistency and rate | native speech rate |
| Intelligibility | coarse Whisper WER as a flag, never a score | — |

A learner "reaches native speaking" on a sound when that sound's measurements sit inside the
native distribution for it. That is a definition, not a slogan, and it is the one the scoring
contract implements.

## Who it is for

The learner this is built for: an ESL speaker with one recurring sound problem.

A speaker of English as a second language who has a specific recurring problem — most often the
schwa /ə/, /ɪ/ versus /iː/, dental /θ/ and /ð/, or final consonant reduction — and who has been
told "you don't pronounce that correctly" without being told how.

The app is not a general pronunciation tester and not a speaking assessment. It is a **drill
tool for one sound at a time**.

## What v1 includes

Everything the first version ships, in one list.

- A Tauri app for Linux and Android ([[lat.md/adr/0001-tauri-over-kotlin]]).
- The Speak and Play tab only, reshaped into a drill loop
  ([[lat.md/architecture/drill-surface]]).
- Target word playback, learner recording, post-hoc scoring
  ([[lat.md/adr/0003-post-hoc-feedback]]).
- Five ELSA-style sub-scores: correctness, accuracy, fluency, completeness, prosody.
- The visuals that carry the teaching: spectrogram overlay, phoneme timeline diff, F1/F2 vowel
  chart against the native norm band, 3D articulator view, and a numeric coaching instruction.
- Local attempt history. No accounts, no sync, no leaderboards.

## What v1 explicitly does not include

The features left out, each with the reason and the place it would go.

| Excluded | Why | Where it would go |
| --- | --- | --- |
| Realtime coaching | a weaker teacher for the same work | Phase 6, [[lat.md/plans/work-plan]] |
| Accent-specific norms | no learner corpus exists to derive them from | Phase 5, procurement-dependent |
| British English | CMUdict is US; a separate front end is needed | not planned |
| Native mobile app | the WebView path is unproven for mic capture, but Kotlin would mean a second UI | only if T1.3 fails |
| Accounts, sync, billing | no need for a local v1 | later |
| A general "how good is my English" score | that is an assessment product, not a drill tool | out of scope |
| Neural TTS | Chimera supplies the ground truth; natural audio comes from real recordings | Phase 5 at most |

## The natural-voice question

The learner needs to hear something to imitate, and Chimera's speech is formant-accurate but
robotic — upstream measured about **37 % word error rate** on the synth's own sentences against
**2.7 %** on real recordings.

So the two audios have different jobs:

| Audio | Source | Job |
| --- | --- | --- |
| the **target** | Chimera, from the exact phoneme sequence | the ground truth: exact timing, formant targets, articulator coordinates, and the isolated target phoneme |
| the **model** | real speaker recordings (TSP) | what native speech actually sounds like, for the words the corpus covers |

This is a real tension with "accomplish native speaking": imitating a robotic voice is not the
goal. The resolution is that the *scoring* is against native speakers, the *visuals* are the
native norm band, and the *model audio* is real speech wherever the corpus reaches. Words outside
the corpus fall back to Chimera, with that stated plainly.

## Design consequences

What the goal and the scope force on the rest of the design.

- Every score needs a native reference, which means the reference corpus is on the critical path
  ([[lat.md/adr/0004-tsp-as-reference-corpus]]).
- The curriculum must stay inside the corpus's coverage
  ([[lat.md/product/curriculum]]).
- The scoring service must be fast enough that the learner does not lose momentum waiting for a
  verdict ([[lat.md/architecture/scoring-service]]).
