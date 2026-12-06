# ADR-0003 — Post-hoc feedback for v1; realtime coaching deferred

**Status:** Accepted

**Context.**
The product needs to tell a learner what to change about their pronunciation. Two feedback
timings are possible: score the attempt after the learner submits it, or score it live while they
are still speaking.

Realtime is the more impressive demo and the weaker teacher. Detailed articulatory coaching —
"your tongue tip is 4 mm too low, open the constriction to 1.2 cm², and hold it 30 ms longer" —
requires the *whole* trajectory of the utterance: the formant path, the closure duration, the
stress contour. Mid-utterance, only the first phoneme has been said, so the system can only
guess, and a wrong guess teaches the wrong thing.

Realtime also changes the shape of the system: streaming capture, partial forced alignment
recomputed on a rolling buffer, a WebSocket channel, and a live formant tracker. That is roughly
another week of work plus a permanently worse feedback surface.

**Decision.**
We will ship **post-hoc feedback** in v1: the learner records, submits, and receives a full
per-phoneme breakdown with visuals.

- Realtime scoring moves to a later phase and stays behind [[lat.md/plans/work-plan]] Phase 6.
- The recording pipeline is built so that the same audio can be re-scored; realtime becomes an
  addition to the scorer, not a replacement for it.
- The visuals that carry the real teaching value — spectrogram overlay, target-vs-learner phoneme
  timeline, F1/F2 vowel chart with the native norm band, 3D articulator view — are all
  post-hoc by nature. See [[lat.md/architecture/drill-surface]].

**Consequences.**
- (+) v1 is roughly 2–3 weeks instead of 3–4, and the feedback is genuinely instructive.
- (+) The scoring engine has one code path. Realtime later means running the same scorer on a
  partial timeline, not writing a second scorer.
- (+) Matches how ELSA itself works: detailed feedback arrives per attempt, not per frame.
- (−) The learner waits for a result, which costs engagement. A progress indicator and a short
  turn-around target (<2 s) are required; the scoring service must be fast enough to feel
  responsive.
- (−) No live "you're doing it right" moment. If that turns out to matter, the phase 6 plan
  covers it.
