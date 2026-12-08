//! The run of a perception exercise: the answer key, and the time.
//!
//! WHY THE ADAPTER SCORES THE RUN ITSELF: the core's `score` stamps the run with the time it
//! happened, and the browser's WebAssembly target has no clock — the standard library's clock
//! panics on `wasm32-unknown-unknown`, and the module may not import one, because the client
//! instantiates it with no imports at all. That target cannot unwind either (`panic = "abort"`),
//! so the panic would take the whole module down instead of becoming an error answer.
//!
//! IT IS THE CORE'S RULE, AND A TEST LOCKS IT: the core's `score` is the one answer key, and the
//! test `the_adapter_scores_the_run_the_way_the_core_does` scores the same run with the core and
//! compares the two, so the adapter's rule cannot drift away from the core's.

use std::collections::HashMap;

use drill_core::exercise::{ItemResult, PerceptionAnswer, PerceptionExercise, PerceptionRun, Template};

/// The run of a perception exercise: what was played, what was chosen, and how it went.
///
/// EVERY FAILURE IS NAMED, as the core names it: an answer for an item that is not there, an
/// index out of range, a missing answer and a repeated answer are all refused, because a run that
/// quietly dropped an item would report an accuracy the learner never earned.
pub fn score(
    exercise: &PerceptionExercise,
    answers: &[PerceptionAnswer],
) -> Result<PerceptionRun, String> {
    drill_core::exercise::validate_exercise(exercise)?;

    let mut given: HashMap<&str, &PerceptionAnswer> = HashMap::new();
    for answer in answers {
        let Some(item) = exercise.items.iter().find(|item| item.id == answer.item_id) else {
            return Err(format!(
                "the answer names the item {:?}, which this exercise does not have",
                answer.item_id
            ));
        };
        if given.contains_key(answer.item_id.as_str()) {
            return Err(format!("the item {:?} was answered twice", answer.item_id));
        }
        if answer.play >= item.stimuli.len() {
            return Err(format!(
                "the answer for the item {:?} says stimulus {} was played, and the item has {}",
                answer.item_id,
                answer.play,
                item.stimuli.len()
            ));
        }
        if answer.choice >= item.options.len() {
            return Err(format!(
                "the answer for the item {:?} says choice {} was chosen, and the item has {}",
                answer.item_id,
                answer.choice,
                item.options.len()
            ));
        }
        given.insert(answer.item_id.as_str(), answer);
    }

    let mut items = Vec::with_capacity(exercise.items.len());
    let mut correct = 0usize;
    for item in &exercise.items {
        let Some(answer) = given.get(item.id.as_str()) else {
            return Err(format!("the item {:?} was not answered", item.id));
        };
        // THE ANSWER IS THE OPTION THAT NAMES THE STIMULUS THAT WAS PLAYED: the exercise's own
        // key says which option that is, so the key stays in the content and nowhere else.
        let expected = item.stimulus_options[answer.play];
        let is_correct = answer.choice == expected;
        if is_correct {
            correct += 1;
        }
        items.push(ItemResult {
            item_id: item.id.clone(),
            choice: answer.choice,
            correct: is_correct,
        });
    }

    let total = exercise.items.len();
    Ok(PerceptionRun {
        exercise_id: exercise.id.clone(),
        template: Template::Perception,
        kind: exercise.kind,
        items,
        correct,
        total,
        accuracy: correct as f64 / total as f64,
        at: now(),
    })
}

/// The time the run happened, as the core writes it.
///
/// THE BROWSER'S TARGET HAS NO CLOCK: `wasm32-unknown-unknown` has no time source at all, so the
/// run carries the core's own "now" marker — an empty timestamp, which the core reads as "now".
/// Everywhere else the core's own clock is used, so the timestamp is the core's.
pub fn now() -> String {
    if cfg!(target_os = "unknown") {
        String::new()
    } else {
        drill_core::exercise::now_rfc3339()
    }
}
