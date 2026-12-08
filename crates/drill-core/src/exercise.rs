//! The exercise runtime's perception template: "hear it, then say which one it was".
//!
//! WHY THIS LIVES IN THE CORE: an exercise is content and a rule, and the rule has to be the
//! same wherever the exercise runs. The lesson package is data — a JSON file a lesson author can
//! edit — and the template is the code that plays it and scores it
//! ([[lat.md/specs/lesson-package]] §4).
//!
//! A PERCEPTION EXERCISE MEASURES HEARING, NOT SPEAKING: the learner hears a stimulus and names
//! it. The five sub-scores of the scorecard describe the learner's own production, so this
//! template never writes to them — the graph's rule V-8
//! ([[lat.md/specs/lesson-package]] §8). The run therefore carries no scorecard, and the session
//! is stored as an opaque blob rather than as an attempt.
//!
//! WHAT A SCORE NAMES: the measurement is the choice the learner made and the reference is the
//! exercise's own answer key. No corpus reference distribution is needed for this template at
//! all, because nothing about the learner's voice is being measured.

// @lat: [[lat.md/architecture/exercise-runtime]]

use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::target;

/// The template of an exercise: which of the runtime's three templates it is.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Template {
    /// hear it, then name it
    Perception,
    /// say it, then be measured against the native speakers
    Production,
    /// use it in something the learner has to say
    Application,
}

impl Template {
    /// The template's name, as it is stored and as the wire names it.
    pub fn name(&self) -> &'static str {
        match self {
            Template::Perception => "perception",
            Template::Production => "production",
            Template::Application => "application",
        }
    }

    /// The template a name stands for.
    pub fn from_name(name: &str) -> Result<Template, String> {
        match name {
            "perception" => Ok(Template::Perception),
            "production" => Ok(Template::Production),
            "application" => Ok(Template::Application),
            other => Err(format!(
                "unknown template {other:?}; have perception, production, application"
            )),
        }
    }
}

/// What the perception template varies.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PerceptionKind {
    /// two words that differ in one sound
    MinimalPair,
    /// one word, and the learner picks the pronunciation they heard
    PronunciationChoice,
    /// one word, and the learner picks the stress or the pitch they heard
    ProsodyChoice,
}

impl PerceptionKind {
    /// The kind's name, as it is stored and as the wire names it.
    pub fn name(&self) -> &'static str {
        match self {
            PerceptionKind::MinimalPair => "minimal_pair",
            PerceptionKind::PronunciationChoice => "pronunciation_choice",
            PerceptionKind::ProsodyChoice => "prosody_choice",
        }
    }
}

/// How a stimulus is written.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StimulusKind {
    /// a word, spoken through the dictionary
    Text,
    /// explicit IPA, spoken through the engine's own IPA front end
    Ipa,
}

/// One thing the learner hears.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Stimulus {
    /// how the stimulus is written
    pub kind: StimulusKind,
    /// the word, or the IPA
    pub value: String,
    /// the voice that speaks it: `male`, `female` or `child`
    pub body: String,
}

/// One thing the learner can answer.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    /// the choice's own id
    pub id: String,
    /// what the learner reads beside it
    pub label: String,
    /// the IPA of the choice, as the engine says it
    pub ipa: String,
}

/// How an exercise is scored.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Scoring {
    /// the name of the scoring rule
    pub kind: String,
    /// whether the result is written to the scorecard — never, for a perception exercise
    pub into_scorecard: bool,
}

/// One question of a perception exercise.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerceptionItem {
    /// the item's own id
    pub id: String,
    /// what the learner is asked
    pub prompt: String,
    /// the things that can be played
    pub stimuli: Vec<Stimulus>,
    /// the things that can be chosen
    pub options: Vec<Choice>,
    /// for each stimulus, the option that names it
    pub stimulus_options: Vec<usize>,
    /// the contrast this item is about, written for the learner
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contrast: Option<String>,
    /// what the learner is told once the item is answered
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explain: Option<String>,
}

/// One perception exercise: the template's kind, and its items.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerceptionExercise {
    /// the exercise's own id
    pub id: String,
    /// what the exercise varies
    pub kind: PerceptionKind,
    /// what the learner is told before the first item
    pub instruction: String,
    /// how the exercise is scored
    pub scoring: Scoring,
    /// the items, in the order they are played
    pub items: Vec<PerceptionItem>,
}

/// What the learner chose for one item.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerceptionAnswer {
    /// the item this answer is for
    pub item_id: String,
    /// which stimulus was played
    pub play: usize,
    /// which option the learner chose
    pub choice: usize,
}

/// How one item went.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemResult {
    /// the item this result is for
    pub item_id: String,
    /// which option the learner chose
    pub choice: usize,
    /// whether that was the option naming the stimulus that was played
    pub correct: bool,
}

/// One run of a perception exercise: what was played, what was chosen, and how it went.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerceptionRun {
    /// the exercise that was run
    pub exercise_id: String,
    /// the template that ran it
    pub template: Template,
    /// what the exercise varies
    pub kind: PerceptionKind,
    /// the items, in the exercise's order
    pub items: Vec<ItemResult>,
    /// how many items were answered right
    pub correct: usize,
    /// how many items there were
    pub total: usize,
    /// the fraction that were answered right
    pub accuracy: f64,
    /// when the run happened, as an RFC3339 timestamp
    pub at: String,
}

/// The shipped content: the exercises of one pack.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PerceptionContent {
    /// the exercises, in the order they are offered
    pub exercises: Vec<PerceptionExercise>,
}

/// The English perception content, shipped inside the binary.
const PERCEPTION_CONTENT: &str = include_str!("../content/perception.en.json");

/// The perception exercises this app ships.
///
/// THE CONTENT IS DATA, NOT CODE: a lesson author adds an exercise by editing the JSON file, and
/// no template source file is touched. The file is parsed once per process and checked against
/// the template's rules, so a broken pack is refused with the exercise named rather than reaching
/// the learner.
pub fn perception_exercises() -> Result<Vec<PerceptionExercise>, String> {
    Ok(perception_content()?.exercises.clone())
}

/// A stored session: the template, the parameters, the result, the timestamp.
///
/// THE PARAMETERS ARE WHAT WAS ASKED, AND THE RESULT IS WHAT IT CAME TO: the parameters are
/// stored verbatim, so a session can be read back later without re-deriving it from the content,
/// and the result is the run the template scored.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseSession {
    /// the session's id; an empty one means the core names it
    #[serde(default)]
    pub id: String,
    /// the template that ran
    pub template: Template,
    /// what the exercise varies
    pub kind: String,
    /// the exercise that ran
    pub exercise_id: String,
    /// what was asked
    #[serde(default)]
    pub parameters: serde_json::Value,
    /// what the run came to
    #[serde(default)]
    pub result: serde_json::Value,
    /// when the run happened, as an RFC3339 timestamp; an empty one means now
    #[serde(default)]
    pub at: String,
}

/// The shipped content, parsed and checked once per process.
pub fn perception_content() -> Result<&'static PerceptionContent, String> {
    static CONTENT: OnceLock<Result<PerceptionContent, String>> = OnceLock::new();
    match CONTENT.get_or_init(|| {
        let content: PerceptionContent = serde_json::from_str(PERCEPTION_CONTENT)
            .map_err(|e| format!("the shipped perception content could not be read: {e}"))?;
        for exercise in &content.exercises {
            validate_exercise(exercise)
                .map_err(|e| format!("the shipped perception content is not usable: {e}"))?;
            validate_stimuli(exercise)
                .map_err(|e| format!("the shipped perception content is not usable: {e}"))?;
        }
        Ok(content)
    }) {
        Ok(content) => Ok(content),
        Err(e) => Err(e.clone()),
    }
}

/// Check every stimulus of an exercise against the engine, where the content is read.
///
/// THE CONTENT CLAIMS THE IPA OF EVERY STIMULUS, SO THE CLAIM IS CHECKED: the app plays the
/// stimulus and shows the learner the IPA that belongs to it, and if the two disagree the
/// exercise teaches the wrong thing. A stimulus is planned the way it is played — through the
/// dictionary for a word, through the engine's IPA front end for an IPA — and the plan's own
/// IPA has to be the one the content claims.
fn validate_stimuli(exercise: &PerceptionExercise) -> Result<(), String> {
    let dictionary = crate::dictionary::installed()?;
    for item in &exercise.items {
        for (index, stimulus) in item.stimuli.iter().enumerate() {
            let mix = target::body_from_name(&stimulus.body)?;
            let spec = match stimulus.kind {
                StimulusKind::Text => target::plan(&stimulus.value, mix, dictionary),
                StimulusKind::Ipa => target::plan_ipa(&stimulus.value, mix),
            }
            .map_err(|e| {
                format!(
                    "the exercise {:?} cannot say its stimulus {index} ({:?}): {e}",
                    exercise.id, stimulus.value
                )
            })?;
            let spoken = target::stress_marked_ipa(&spec);
            let claimed = &item.options[item.stimulus_options[index]].ipa;
            if &spoken != claimed {
                return Err(format!(
                    "the exercise {:?} claims {claimed:?} for its stimulus {index} ({:?}), and the engine says {spoken:?}",
                    exercise.id, stimulus.value
                ));
            }
        }
    }
    Ok(())
}

/// Check an exercise against the template's rules.
///
/// THE SCORECARD RULE IS CHECKED FIRST, BECAUSE IT IS THE ONE THAT CANNOT BE FIXED BY EDITING A
/// NUMBER: a perception exercise that writes to the scorecard would report the learner's hearing
/// as a pronunciation score, which is the thing the graph's rule V-8 forbids.
pub fn validate_exercise(exercise: &PerceptionExercise) -> Result<(), String> {
    if exercise.scoring.into_scorecard {
        return Err(format!(
            "the exercise {:?} writes to the scorecard, but a perception exercise must not write to the scorecard: the five sub-scores describe the learner's own production, and this exercise measures what the learner heard",
            exercise.id
        ));
    }
    if exercise.items.is_empty() {
        return Err(format!("the exercise {:?} has no items", exercise.id));
    }
    for item in &exercise.items {
        if item.options.len() < 2 {
            return Err(format!(
                "the item {:?} offers {} choices, and a perception item needs at least two",
                item.id,
                item.options.len()
            ));
        }
        if item.stimuli.is_empty() {
            return Err(format!("the item {:?} has no stimulus", item.id));
        }
        if item.stimulus_options.len() != item.stimuli.len() {
            return Err(format!(
                "the item {:?} has {} stimuli and {} answers, so they do not line up",
                item.id,
                item.stimuli.len(),
                item.stimulus_options.len()
            ));
        }
        for (index, option) in item.stimulus_options.iter().enumerate() {
            if *option >= item.options.len() {
                return Err(format!(
                    "the item {:?} says its stimulus {index} is choice {option}, and it has {} choices",
                    item.id,
                    item.options.len()
                ));
            }
        }
    }
    Ok(())
}

/// Score a run of a perception exercise.
///
/// THE ANSWER KEY IS THE EXERCISE'S OWN: the option that names the stimulus that was played is
/// `item.stimulus_options[answer.play]`, and the learner is right when that is the option they
/// chose. The `play` index is what makes the exercise honest — for a minimal pair the client
/// chooses which member to play, so the answer cannot be learned.
///
/// EVERY FAILURE IS NAMED: an answer for an item that is not there, an index out of range, a
/// missing answer and a repeated answer are all refused, because a run that quietly dropped an
/// item would report an accuracy the learner never earned.
pub fn score(
    exercise: &PerceptionExercise,
    answers: &[PerceptionAnswer],
) -> Result<PerceptionRun, String> {
    validate_exercise(exercise)?;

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
        at: now_rfc3339(),
    })
}

/// The current time, as an RFC3339 timestamp in UTC.
///
/// THE TIMESTAMP IS BUILT BY HAND: the crate carries no date library, and a run and a stored
/// session both need a timestamp that sorts as text, so the calendar is computed from the Unix
/// epoch here rather than taken from a dependency.
pub fn now_rfc3339() -> String {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = since.as_secs() as i64;
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    let time_of_day = seconds.rem_euclid(86_400);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        time_of_day / 3600,
        (time_of_day % 3600) / 60,
        time_of_day % 60,
        since.subsec_millis()
    )
}

/// The calendar date of a day count since 1970-01-01.
///
/// The days-from-civil algorithm, in the form Howard Hinnant gives it: the era is a 400-year
/// cycle, the day of the era is counted out of it, and the month follows from the day of the
/// year.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_of_year = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_of_year + 2) / 5 + 1;
    let month = if month_of_year < 10 {
        month_of_year + 3
    } else {
        month_of_year - 9
    };
    (
        if month <= 2 { year + 1 } else { year },
        month as u32,
        day as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dictionary::testing::dictionary;
    use crate::target;
    use chimera::anatomy::human::BodyMix;

    /// A minimal pair exercise with one item, used by the scoring tests.
    fn pair_exercise() -> PerceptionExercise {
        PerceptionExercise {
            id: "en.perception.minimal_pairs".to_string(),
            kind: PerceptionKind::MinimalPair,
            instruction: "One word is played. Say which one it was.".to_string(),
            scoring: Scoring {
                kind: "choice_accuracy".to_string(),
                into_scorecard: false,
            },
            items: vec![PerceptionItem {
                id: "rl.right.light".to_string(),
                prompt: "Which one did you hear?".to_string(),
                stimuli: vec![
                    Stimulus {
                        kind: StimulusKind::Text,
                        value: "right".to_string(),
                        body: "male".to_string(),
                    },
                    Stimulus {
                        kind: StimulusKind::Text,
                        value: "light".to_string(),
                        body: "male".to_string(),
                    },
                ],
                options: vec![
                    Choice {
                        id: "right".to_string(),
                        label: "right".to_string(),
                        ipa: "ɹˈaɪt".to_string(),
                    },
                    Choice {
                        id: "light".to_string(),
                        label: "light".to_string(),
                        ipa: "lˈaɪt".to_string(),
                    },
                ],
                stimulus_options: vec![0, 1],
                contrast: Some("/ɹ/ ~ /l/".to_string()),
                explain: None,
            }],
        }
    }

    /// An answer for the exercise's only item.
    fn answer(play: usize, choice: usize) -> PerceptionAnswer {
        PerceptionAnswer {
            item_id: "rl.right.light".to_string(),
            play,
            choice,
        }
    }

    /// The right answer is the option that names the stimulus that was played.
    #[test]
    fn a_correct_answer_is_scored_correct() {
        let run = score(&pair_exercise(), &[answer(0, 0)]).expect("a run");

        assert_eq!(run.correct, 1);
        assert_eq!(run.total, 1);
        assert_eq!(run.accuracy, 1.0);
        assert_eq!(run.template, Template::Perception);
        assert_eq!(run.kind, PerceptionKind::MinimalPair);
        assert_eq!(run.items.len(), 1);
        assert!(run.items[0].correct);
    }

    /// The same option is wrong when the other stimulus was played: the answer key follows the
    /// stimulus, not the option.
    #[test]
    fn a_wrong_answer_is_scored_wrong() {
        let run = score(&pair_exercise(), &[answer(1, 0)]).expect("a run");

        assert_eq!(run.correct, 0);
        assert_eq!(run.accuracy, 0.0);
        assert!(!run.items[0].correct);
        assert_eq!(run.items[0].choice, 0);
    }

    /// The run carries a timestamp the client can show.
    #[test]
    fn a_run_is_stamped_with_an_rfc3339_time() {
        let run = score(&pair_exercise(), &[answer(0, 0)]).expect("a run");
        let stamp = run.at;

        assert!(stamp.ends_with('Z'), "the timestamp is UTC: {stamp}");
        assert_eq!(stamp.len(), 24, "the timestamp is to the millisecond: {stamp}");
        let (date, time) = stamp.split_once('T').expect("a date and a time");
        assert_eq!(date.split('-').count(), 3, "the date is written out: {date}");
        assert_eq!(time.split(':').count(), 3, "the time is written out: {time}");
    }

    /// An index that names nothing is refused, not clamped and not ignored.
    #[test]
    fn an_answer_out_of_range_is_refused() {
        let error = score(&pair_exercise(), &[answer(0, 7)]).expect_err("the choice is out of range");
        assert!(error.contains("choice 7"), "the error says so: {error}");

        let error = score(&pair_exercise(), &[answer(9, 0)]).expect_err("the stimulus is out of range");
        assert!(error.contains("stimulus 9"), "the error says so: {error}");
    }

    /// An item with no answer, and an item answered twice, are both refused.
    #[test]
    fn a_missing_or_repeated_answer_is_refused() {
        let error = score(&pair_exercise(), &[]).expect_err("the item was not answered");
        assert!(error.contains("not answered"), "the error says so: {error}");

        let error = score(&pair_exercise(), &[answer(0, 0), answer(1, 1)])
            .expect_err("the item was answered twice");
        assert!(error.contains("twice"), "the error says so: {error}");
    }

    /// An answer for an item the exercise does not have is refused.
    #[test]
    fn an_answer_for_an_unknown_item_is_refused() {
        let error = score(
            &pair_exercise(),
            &[PerceptionAnswer {
                item_id: "some.other.item".to_string(),
                play: 0,
                choice: 0,
            }],
        )
        .expect_err("the item is not in the exercise");
        assert!(error.contains("some.other.item"), "the error names it: {error}");
    }

    /// An exercise with no items cannot be scored.
    #[test]
    fn an_exercise_with_no_items_is_refused() {
        let mut exercise = pair_exercise();
        exercise.items.clear();

        let error = score(&exercise, &[]).expect_err("there is nothing to score");
        assert!(error.contains("no items"), "the error says so: {error}");
    }

    /// A perception exercise must never write to the scorecard.
    #[test]
    fn an_exercise_that_writes_to_the_scorecard_is_refused() {
        let mut exercise = pair_exercise();
        exercise.scoring.into_scorecard = true;

        let error = score(&exercise, &[answer(0, 0)]).expect_err("the scorecard is refused");
        assert!(
            error.contains("must not write to the scorecard"),
            "the error says why: {error}"
        );
    }

    /// An item whose answer key does not line up with its stimuli is refused.
    #[test]
    fn an_item_whose_answer_key_does_not_line_up_is_refused() {
        let mut exercise = pair_exercise();
        exercise.items[0].stimulus_options = vec![0];

        let error = score(&exercise, &[answer(0, 0)]).expect_err("the key does not line up");
        assert!(error.contains("do not line up"), "the error says so: {error}");

        let mut exercise = pair_exercise();
        exercise.items[0].stimulus_options = vec![0, 5];
        let error = score(&exercise, &[answer(0, 0)]).expect_err("the key points nowhere");
        assert!(error.contains("choice 5"), "the error says so: {error}");

        let mut exercise = pair_exercise();
        exercise.items[0].options.truncate(1);
        let error = score(&exercise, &[answer(0, 0)]).expect_err("there is nothing to choose");
        assert!(error.contains("at least two"), "the error says so: {error}");
    }

    /// The shipped content loads, and every exercise in it obeys the template's rules.
    #[test]
    fn the_shipped_content_obeys_the_template_rules() {
        let _ = dictionary();
        let content = perception_content().expect("the shipped content");

        assert!(
            !content.exercises.is_empty(),
            "the app ships at least one perception exercise"
        );
        for exercise in &content.exercises {
            validate_exercise(exercise).expect("the exercise is usable");
            assert!(
                !exercise.scoring.into_scorecard,
                "a perception exercise never writes to the scorecard"
            );
        }
    }

    /// The shipped content covers all three kinds of the perception template.
    #[test]
    fn the_shipped_content_covers_every_perception_kind() {
        let _ = dictionary();
        let content = perception_content().expect("the shipped content");

        for kind in [
            PerceptionKind::MinimalPair,
            PerceptionKind::PronunciationChoice,
            PerceptionKind::ProsodyChoice,
        ] {
            assert!(
                content.exercises.iter().any(|e| e.kind == kind),
                "the app ships a {kind:?} exercise"
            );
        }
    }

    /// EVERY OPTION IS AN IPA THE ENGINE CAN SAY: the option that is not the answer is never
    /// played, so nothing else checks it — and an option the engine cannot render would show the
    /// learner a symbol that means nothing.
    #[test]
    fn every_option_is_ipa_the_engine_renders_as_it_is_written() {
        let _ = dictionary();
        let content = perception_content().expect("the shipped content");

        for exercise in &content.exercises {
            for item in &exercise.items {
                for option in &item.options {
                    let spec = target::plan_ipa(&option.ipa, BodyMix::MALE)
                        .expect("the option is renderable");
                    assert_eq!(
                        &target::stress_marked_ipa(&spec),
                        &option.ipa,
                        "the exercise {:?} offers the option {:?}, which the engine renders differently",
                        exercise.id,
                        option.id
                    );
                }
            }
        }
    }

    /// EVERY STIMULUS IS CHECKED AGAINST THE ENGINE: the IPA the content claims for a stimulus is
    /// the IPA the engine renders for it. This is the invariant that keeps the content honest —
    /// a lesson that shows the learner one IPA and plays another teaches the wrong thing.
    #[test]
    fn every_stimulus_matches_the_ipa_the_engine_renders() {
        let _ = dictionary();
        let content = perception_content().expect("the shipped content");

        for exercise in &content.exercises {
            for item in &exercise.items {
                for (index, stimulus) in item.stimuli.iter().enumerate() {
                    let mix = target::body_from_name(&stimulus.body).expect("a known body");
                    let spec = match stimulus.kind {
                        StimulusKind::Text => {
                            target::plan(&stimulus.value, mix, dictionary()).expect("a plan")
                        }
                        StimulusKind::Ipa => target::plan_ipa(&stimulus.value, mix).expect("a plan"),
                    };
                    let spoken = target::stress_marked_ipa(&spec);
                    let claimed = &item.options[item.stimulus_options[index]].ipa;

                    assert_eq!(
                        &spoken,
                        claimed,
                        "the exercise {:?} claims {claimed:?} for its stimulus {index} ({:?}), and the engine renders {spoken:?}",
                        exercise.id,
                        stimulus.value
                    );
                }
            }
        }
    }
}
