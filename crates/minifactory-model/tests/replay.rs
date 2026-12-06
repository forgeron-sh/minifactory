//! MIS-0232 milestone 1: the frozen case of DEC-0088 and the score of a replay against its
//! reference outcome.

use minifactory_model::replay::{CaseKind, Outcome, ReplayCase, ReplayError, Score};

const CASE: &str = r###"
name = "fix-round-loop"
kind = "capability"
base = "c6041899"
mission = "## Objective\nMake the round loop stop."

[reference]
tests_pass = true
blocks = 1
"###;

#[test]
fn a_case_holds_its_base_mission_and_reference() {
    let case = ReplayCase::parse(CASE).expect("the case is valid");
    assert_eq!(case.name(), "fix-round-loop");
    assert_eq!(case.kind(), CaseKind::Capability);
    assert_eq!(case.base(), "c6041899");
    assert!(case.mission().contains("Make the round loop stop."));
    assert_eq!(
        case.reference(),
        Outcome {
            tests_pass: true,
            blocks: 1
        }
    );
}

#[test]
fn a_case_without_a_base_commit_is_refused() {
    let text = CASE.replace("base = \"c6041899\"\n", "");
    assert!(matches!(
        ReplayCase::parse(&text),
        Err(ReplayError::Malformed(_))
    ));
}

#[test]
fn a_base_that_is_not_a_commit_hash_is_refused() {
    let text = CASE.replace("c6041899", "main");
    assert_eq!(
        ReplayCase::parse(&text),
        Err(ReplayError::BadBase("main".to_owned()))
    );
}

#[test]
fn an_empty_mission_is_refused() {
    let text = CASE.replace("## Objective\\nMake the round loop stop.", "  ");
    assert_eq!(ReplayCase::parse(&text), Err(ReplayError::EmptyMission));
}

#[test]
fn an_unknown_key_is_refused() {
    let text = format!("{CASE}\nextra = 1\n");
    assert!(matches!(
        ReplayCase::parse(&text),
        Err(ReplayError::Malformed(_))
    ));
}

#[test]
fn a_replay_that_matches_the_reference_scores_as_matching() {
    let reference = Outcome {
        tests_pass: true,
        blocks: 1,
    };
    assert_eq!(
        Score::of(reference, reference),
        Score {
            tests_pass: true,
            extra_blocks: 0
        }
    );
}

#[test]
fn failing_tests_and_extra_blocks_are_scored() {
    let reference = Outcome {
        tests_pass: true,
        blocks: 1,
    };
    let replayed = Outcome {
        tests_pass: false,
        blocks: 4,
    };
    assert_eq!(
        Score::of(reference, replayed),
        Score {
            tests_pass: false,
            extra_blocks: 3
        }
    );
}

#[test]
fn fewer_blocks_than_the_reference_are_not_negative() {
    let reference = Outcome {
        tests_pass: true,
        blocks: 3,
    };
    let replayed = Outcome {
        tests_pass: true,
        blocks: 0,
    };
    assert_eq!(Score::of(reference, replayed).extra_blocks, 0);
}
