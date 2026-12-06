# Agent rules for Phoneme Coach

The rules that govern work in this repository. They are part of the graph so a future session can read them without a human re-explaining.

> The hard rules, and the reasons behind them. A rule without a reason gets broken by the next agent that does not have the context.

## Scope before speed

Research first, implementation second. No application code is written until the user explicitly approves, and then only the tasks listed in [[lat.md/plans/work-plan]].

The graph is the source of truth for what is decided and what is built. Read it before designing
anything non-trivial, and update it in the same commit as the behaviour it describes.

**Reason:** the request that started this project was research and a plan, not code. Building
ahead of the approval wastes the work and the trust.

## Ground every decision in the source

The upstream Chimera repository is pinned at
`bd269c5d13e9dd04c099eec5fff769ccc5f52c43`. Read the source for any claim about what it does.
Do not rely on recollection of a repository that changes daily.

**Reason:** the entire value of this project rests on exact upstream behaviour — the `ipa@t0`
marks, the formant targets, the articulator coordinates. A remembered detail that is one
release out of date is a wrong number in a coaching instruction.

## Never grade pronunciation on ASR text

Word error rate is a corpus-level metric. It is used here as a coarse "was it understood?"
flag and never as a pronunciation score. Vowel identity is measured acoustically.

**Reason:** upstream measured Whisper at about 37 % word error rate on the synth's own sentences
against 2.7 % on real recordings, and for a learner with a different accent than the model's
training data, ASR text conflates accent with error. See
[[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]].

## Every score names a measurement and a reference

A sub-score without both is not a score, it is a number. If a reference distribution does not
exist for a phone, the phone is not scored on that dimension and the app says so.

**Reason:** this is the difference between measuring pronunciation and measuring similarity to
another model. See [[lat.md/adr/0002-native-speaker-norms-as-ground-truth]].

## Reuse, do not rebuild

Chimera is MIT. Its React components, its Rust analysis code, its corpus tooling and its
alignments are ours to use. Do not rewrite a spectrogram viewer, a vowel chart or an LPC
implementation that already exist upstream.

**Reason:** the education surface is a trim of an existing UI, not a rewrite. See
[[lat.md/architecture/drill-surface]].

## Keep the heavy tooling offline

Montreal Forced Aligner and Whisper live in their own `uv` environments under `~/.cache`, and
are never in the request path. Runtime alignment uses the wav2vec2 phone CTC model.

**Reason:** MFA install friction on Python 3.13 is real, and putting a 2 GB aligner in the
request path makes the product slow and fragile.

## One codebase, two platforms

Linux and Android ship from one Rust core and one React UI. Behaviour must not fork by
platform, and the Tauri permission path must be verified on a real device before scoring work
starts.

**Reason:** the platform decision is recorded in
[[lat.md/adr/0001-tauri-over-kotlin]], and the Android microphone path is the one thing that
can invalidate it.

## House rules

The conventions that hold for every change, regardless of what is being changed.

- No type-error suppression: no `as any`, no `@ts-ignore`, no `@ts-expect-error`.
- No empty catch blocks; no failing test deleted to make a suite green.
- No commit, push or branch unless the user asks.
- Run `lat check` before finishing any task that touched the graph.
- Keep the graph free of speculative content: proposals and future work stay out unless the
  user asks for them there.

## Where the rest lives

The document to read for each question this page does not answer.

| Question | Document |
| --- | --- |
| What is this project and who is it for? | [[lat.md/product/intent]] |
| How is the system built? | [[lat.md/architecture/overview]] |
| What must be done next? | [[lat.md/plans/work-plan]] |
| How is anything proven? | [[lat.md/qa/verification]] |
| What did the research find? | [[lat.md/research/feasibility]] |
