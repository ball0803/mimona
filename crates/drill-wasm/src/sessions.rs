//! The exercise sessions this module has recorded.
//!
//! WHY THE MODULE KEEPS THEM: the app's sessions live in the learner store, and the browser
//! preview has no store — but the preview still shows the learner their own runs, so the sessions
//! are kept here, newest first, exactly as the app's store lists them.

use std::cell::RefCell;

use drill_core::exercise::{
    ExerciseSession, PerceptionAnswer, PerceptionExercise, PerceptionRun, Template,
};

use crate::scoring;

/// The sessions this module has recorded.
#[derive(Default)]
struct Sessions {
    /// the sessions, newest first
    list: Vec<ExerciseSession>,
    /// the next session's number: the ids are handed out in order and are never reused
    next_id: usize,
}

thread_local! {
    static SESSIONS: RefCell<Sessions> = const { RefCell::new(Sessions {
        list: Vec::new(),
        next_id: 1,
    }) };
}

/// Score a run and record it as a session.
///
/// THE SCORING IS THE CORE'S RULE: the client sends the exercise and what the learner chose, and
/// the run is scored against the exercise's own answer key, so the client never keeps a second
/// copy of it. See `crate::scoring` for why the adapter does the scoring itself.
pub fn record(
    exercise: &PerceptionExercise,
    answers: &[PerceptionAnswer],
) -> Result<(ExerciseSession, PerceptionRun), String> {
    let run = scoring::score(exercise, answers)?;
    let parameters =
        serde_json::to_value(answers).map_err(|e| format!("the answers could not be read: {e}"))?;
    let result =
        serde_json::to_value(&run).map_err(|e| format!("the run could not be read: {e}"))?;
    let session = SESSIONS.with(|sessions| {
        let mut sessions = sessions.borrow_mut();
        let session = ExerciseSession {
            id: format!("s-{}", sessions.next_id),
            template: Template::Perception,
            kind: exercise.kind.name().to_string(),
            exercise_id: exercise.id.clone(),
            parameters,
            result,
            at: scoring::now(),
        };
        sessions.next_id += 1;
        sessions.list.insert(0, session.clone());
        session
    });
    Ok((session, run))
}

/// The recorded sessions, newest first, at most `limit` of them.
pub fn list(limit: usize) -> Vec<ExerciseSession> {
    SESSIONS.with(|sessions| {
        let sessions = sessions.borrow();
        sessions.list.iter().take(limit).cloned().collect()
    })
}
