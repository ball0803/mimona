//! The review schedule's own tests: which rule schedules a word, and what it says.

use super::{link, save_by_hand, seed_attempt, store};

/// Given a word that was never attempted, when it is scheduled, then the rule says it is new.
#[test]
fn a_new_word_is_scheduled_for_tomorrow() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");

    let schedule = store.schedule_word(&id).expect("the word is scheduled");

    assert_eq!(
        schedule.rule, "review tomorrow: a new word",
        "the rule says so"
    );
    assert_eq!(schedule.interval_days, 1, "the word comes back tomorrow");
}

/// Given a word whose last attempt had a failing phone, when it is scheduled, then the rule says
/// it is due again at once.
#[test]
fn a_word_whose_last_attempt_failed_is_scheduled_for_today() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    seed_attempt(
        &store,
        "att_00000000000000000000000001",
        "bird",
        1_700_000_000_000,
        Some(0.5),
        &[("ɹ", Some(0.4))],
    );
    link(&store, "att_00000000000000000000000001", &id);

    let schedule = store.schedule_word(&id).expect("the word is scheduled");

    assert_eq!(
        schedule.rule, "review daily: the last attempt had a failing sound",
        "the rule says so"
    );
    assert_eq!(schedule.interval_days, 1, "the word comes back tomorrow");
}

/// Given a word whose only attempt was clean, when it is scheduled, then the rule says so.
///
/// THE RULE IS SHOWN TO THE LEARNER, so it has to be true of the attempt it names: a word that
/// was pronounced well is not told that it had a failing sound.
#[test]
fn a_word_whose_only_attempt_was_clean_is_scheduled_in_three_days() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    seed_attempt(
        &store,
        "att_00000000000000000000000001",
        "bird",
        1_700_000_000_000,
        Some(0.9),
        &[("ɹ", Some(0.9))],
    );
    link(&store, "att_00000000000000000000000001", &id);

    let schedule = store.schedule_word(&id).expect("the word is scheduled");

    assert_eq!(
        schedule.rule, "review in 3 days: the last attempt was clean",
        "the rule names the attempt it scheduled"
    );
    assert_eq!(schedule.interval_days, 3, "the word comes back in three days");
}

/// Given a word with one clean attempt after a failing one, when it is scheduled, then the rule
/// says it comes back in three days.
#[test]
fn a_word_whose_last_attempt_was_clean_is_scheduled_in_three_days() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    seed_attempt(
        &store,
        "att_00000000000000000000000001",
        "bird",
        1_700_000_000_000,
        Some(0.5),
        &[("ɹ", Some(0.4))],
    );
    seed_attempt(
        &store,
        "att_00000000000000000000000002",
        "bird",
        1_700_000_100_000,
        Some(0.9),
        &[("ɹ", Some(0.9))],
    );
    link(&store, "att_00000000000000000000000001", &id);
    link(&store, "att_00000000000000000000000002", &id);

    let schedule = store.schedule_word(&id).expect("the word is scheduled");

    assert_eq!(
        schedule.rule, "review in 3 days: the last attempt was clean",
        "the rule says so"
    );
    assert_eq!(
        schedule.interval_days, 3,
        "the word comes back in three days"
    );
}

/// Given a word with three clean attempts in a row, when it is scheduled, then the rule says it
/// comes back in a week.
#[test]
fn three_clean_attempts_in_a_row_are_scheduled_for_next_week() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    for index in 1..=3 {
        let attempt_id = format!("att_0000000000000000000000000{index}");
        seed_attempt(
            &store,
            &attempt_id,
            "bird",
            1_700_000_000_000 + index,
            Some(0.9),
            &[("ɹ", Some(0.9))],
        );
        link(&store, &attempt_id, &id);
    }

    let schedule = store.schedule_word(&id).expect("the word is scheduled");

    assert_eq!(
        schedule.rule, "review in 7 days: three clean attempts in a row",
        "the rule says so"
    );
    assert_eq!(schedule.interval_days, 7, "the word comes back in a week");
}
