# The exercise runtime

The three templates the application implements, the session they share, and the perception template that is built: hear it, choose it, scored as a choice.

> The runtime is the mechanism; the pack supplies the content and the parameters. This section describes the mechanism as it is built today: the session model, the perception template, and the rules that keep a perception exercise out of the scorecard.

## The three templates

The platform's three templates, and which one exists. This is [[lat.md/architecture/platform-target]] §Layer 4, brought down to what the code holds.

| Template | What it does | State |
| --- | --- | --- |
| `perception` | plays a stimulus and asks the learner to choose the option that names it | **built** — the core runtime and the surface, both below |
| `production` | asks the learner to produce something and scores the attempt | half-exists: the drill is a production exercise with one hardcoded target and one hardcoded comparison (`lat.md/architecture/drill-surface`) |
| `application` | puts the learner in a speaking situation and scores it | not built |

**The template is data.** A template's behaviour comes from its parameters, so a new exercise is created by changing content, never by editing a template's source. The shipped content is a JSON file in the core (`crates/drill-core/content/perception.en.json`), embedded by the core with `include_str!` and parsed into the contract below, then served to the frontend over IPC.

Two commands carry the content and the play: `perception_exercises` answers the shipped exercises, and `stimulus_trajectory` renders one stimulus — of either kind — as the same track the drill's `word_trajectory` returns, so the client has one call for "play this" and one shape for what comes back.

## The contract

The shapes the core and the frontend agree on. The core owns them (`crates/drill-core/src/exercise.rs`), and the Tauri crate's `src-tauri/src/exercise.rs` is only the command wrapper over that; the frontend mirrors them (`src/exercise/contract.ts`).

| Shape | Holds |
| --- | --- |
| `PerceptionExercise` | the id, the kind, the instruction, the scoring rule, the items |
| `PerceptionItem` | the id, the prompt, the stimuli, the options, the option each stimulus names, the contrast, the explanation |
| `Stimulus` | how it is written (`text` or `ipa`), the value, the body it is rendered with |
| `Choice` | the id, the label the learner reads, the IPA of what the option names |
| `Scoring` | the kind (`choice_accuracy`) and whether it writes to the scorecard — which for a perception exercise it must not |
| `PerceptionAnswer` | the item, **which stimulus was played**, and the option the learner chose |
| `PerceptionRun` | the results per item, how many were right, the accuracy, the timestamp |
| `ExerciseSession` | the template, the parameters, the result, the timestamp — what is stored |

## The three kinds of perception exercise

What the template varies, and why there are three.

| Kind | The learner hears | The learner picks | What it trains |
| --- | --- | --- | --- |
| `minimal_pair` | one member of a pair, one phone apart | which of the two words they heard | telling two sounds apart |
| `pronunciation_choice` | one word | which reading of it is right | hearing what a word actually is |
| `prosody_choice` | one word, said with a particular stress or syllable count | which reading they heard | hearing stress, tone and syllable boundaries |

The third kind exists because the platform is for any language: English carries stress and vowel
length, and a language pack may carry tone or morae. The kind names the difference being tested,
and the difference is carried by the **IPA of the option**, so the same mechanism serves all three.

## The answer is the stimulus that was played

The one rule that makes the template work, and the reason the option list and the stimulus list
are kept apart.

An item holds two or more stimuli and two or more options, and a mapping `stimulusOptions`: for
each stimulus, the option that names it. The answer to an item is therefore
`stimulusOptions[play]` — the option that names the stimulus the runtime actually played.

**`play` is chosen at run time, not declared in the content.** For a minimal pair the runtime plays
one member of the pair, and which member it is must not be predictable: a learner who always hears
the first word learns the position, not the sound. The frontend shuffles the options on screen and
picks the member to play, and reports the index it played.

The consequence for scoring: the answer is computed from what was played, so a run is scored by the
core against the parameters it was given, and the frontend never computes the score itself.

## The surface

The screen the learner sees, and where it lives.

The perception surface is `src/exercise/PerceptionExercise.tsx`, with the core's shapes mirrored for
it in `src/exercise/contract.ts` and its own rules in `src/exercise/hear.css`. The app shell
(`src/App.tsx`) puts it beside the drill and switches between the two templates the app ships:
**Hear it**, which is this one, and **Say it**, the production drill
([[lat.md/architecture/drill-surface]]).

| What the learner does | What the surface does |
| --- | --- |
| picks an exercise | lists the exercises the core serves — one chip each, named by its kind — and starts the one that was picked |
| hears a stimulus | asks the core for the member it picked (`stimulus_trajectory`) and plays it through the app's one transport |
| picks what they heard | shows the item's options, shuffled, and records the index in the item's own order |
| reads the verdict | names what was played, what was chosen, and what the plan says |
| reads the run | hands the run to the core and shows the core's own score |

Three rules the surface keeps.

- **It never scores.** The verdict it shows is the content's own answer key; the run's score and
  its accuracy come from the core, and a run the core refuses is reported as refused rather than
  as saved.
- **The IPA in the button is the option's own, and only where the labels cannot tell the options
  apart.** A minimal pair is "light" or "right"; a pronunciation choice is "read" as /ɹˈɛd/ or
  "read" as /ɹˈid/, and there the option's IPA is the only thing that tells them apart, so it
  sits in the button.
- **The sound plays through the app's one transport.** The transport holds the one `AudioContext`
  and the one master gain of the whole app ([[lat.md/architecture/tauri-client]]); the surface
  asks it to play the engine's samples and never makes a context of its own. It is woken inside
  the play gesture, because a context may only start inside one.

In the browser the same four commands are answered by the drill's own core, compiled to
WebAssembly and spoken over a raw C ABI (`crates/drill-wasm`), so the browser applies the core's
scoring rule rather than a second one
([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]).

## Scored as a choice, never as a scorecard

The five sub-scores describe the learner's own **production**
([[lat.md/specs/scoring-spec]]). A discrimination exercise measures whether the learner **heard**
the difference. They are different quantities, and reporting one as the other would be a lie.

So the rule is enforced in the core, not left to the content:

- a perception exercise declares `scoring.intoScorecard: false`, and the core **refuses** an
  exercise that declares otherwise;
- `PerceptionRun` carries no scorecard, and a perception session is stored in its own table,
  leaving `attempts`, `phone_assessments` and `recordings` untouched;
- the measurement is named and so is the reference: the measurement is the choice the learner
  made, and the reference is the answer key. **This is why the template needs no corpus
  reference distribution at all** — a discrimination task is not scored against native norms.

## The session

A session is the template, the parameters, the result, and the timestamp — and it survives a
restart. The sessions live in their own table in the learner store (`src-tauri/src/store.rs`),
append-only like the attempts.

Two commands, and no more: `record_exercise_session` scores a run and stores it; `list_exercise_sessions`
reads the sessions back. The parameters are stored verbatim, so what was asked is readable later
without re-deriving it from the content.

**THE CLIENT SENDS THE EXERCISE AND THE ANSWERS.** The core scores the run against the answer key
it owns, stores the exercise as the session's parameters and the run as its result, and answers
with the run. A client that scored the run itself would keep a second copy of the answer key, and
the two would drift.

## The explicit-IPA path

A stimulus is either text or explicit IPA, and the IPA path is not a convenience.

The engine's text path applies unstressed-vowel reduction, so `ship` and `sheep` are planned as the
same `ʃˈɪp` — the contrast is destroyed before it can be taught
([[lat.md/product/learning-path]] §2 C-5). Every length contrast has to be authored as explicit
IPA, and the engine already has an IPA front end: `tokenize_ipa` and `plan_utterance`, the same
two functions the vendored CLI's `render speech` uses.

So the core has two render paths — text through CMUdict, IPA through the engine's own tokeniser —
and the perception template picks between them per stimulus. The rule about where the displayed IPA
comes from still holds: **the IPA the learner sees comes from the rendered plan, never from a
spelling-to-sound guess** ([[lat.md/architecture/drill-surface]]).

**THE CONTENT IS CHECKED AGAINST THE ENGINE WHERE IT IS READ.** Every stimulus in the content file
carries the IPA of the option that names it, and the core plans the stimulus the way it plays it
and refuses the content if the plan says something else. A lesson that showed the learner one IPA
and played another would teach the wrong thing, and the check is what stops it.

**THE STRESS MARK SITS ON THE NUCLEUS.** The plan carries the stress on the vowel, so the IPA the
app writes is `lˈaɪv` and not `ˈlaɪv`: the mark goes immediately before the stressed vowel, after
the onset it belongs to. That is the engine's own notation — the CLI prints `bˈʌɾɝkʌp` — and the
content is written in it, so the IPA a lesson author reads in the file is the IPA the engine says.

## What is not built yet

The honest boundary of this section.

- The **production** and **application** templates are not built. The drill is a production
  exercise with a hardcoded target, and the parameters of the exercise session are not yet the
  source of the drill's target.
- There is **no lesson package** yet: the content is one JSON file in the core, not a
  distributable package with a manifest, a licence and a validator
  ([[lat.md/plans/platform-roadmap]] P4.2).
- **No review scheduling and no recommendation.** The sessions are recorded, not yet used to decide
  what comes back (P4.4, P4.5).
- The perception template has **no lesson progression**: the learner picks an exercise, and the
  app does not yet decide which exercise they should do next.
