//! MIS-0199 milestone 1: findings and verifications as data, merge by failure, the four
//! tests, the outcome of each finding and the verdict.

use super::*;
use crate::id::MissionId;
use crate::note::{Actor, Effort, Evidence, Severity};
use crate::ticket::{Properties, Source, TicketType};

fn mis() -> MissionId {
    MissionId::new(199)
}

fn raw(path: &str, first: u32, last: u32, text: &str) -> RawFinding {
    RawFinding {
        lens: Lens::Defect,
        category: Category::Defect,
        path: path.to_owned(),
        lines: Lines::new(first, last).expect("lines"),
        title: text.to_owned(),
        body: format!("{text}, in other words"),
        severity: Severity::High,
        actor: Actor::NormalUse,
        effort: Effort::S,
    }
}

fn pass() -> FourTests {
    FourTests {
        category: true,
        evidence: true,
        realistic_actor: true,
        in_scope: true,
    }
}

fn verified(answer: Answer, tests: FourTests) -> Verification {
    Verification {
        answer,
        reason: "read the guard upstream".to_owned(),
        tests,
        reproduced: false,
        needs_human: false,
    }
}

fn tracked(id: u32, finding: RawFinding) -> Tracked {
    Tracked {
        id: FindingNumber(id),
        finding,
    }
}

#[test]
fn two_defect_runs_reporting_the_same_failure_in_other_words_merge_into_one() {
    let first = raw("src/a.rs", 10, 20, "index out of range on an empty list");
    let second = raw("src/a.rs", 15, 25, "panics when the list has no item");
    let merged = merge(&[], vec![first, second]).expect("merge");
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].id, FindingNumber(1));
    assert_eq!(merged[0].finding.lines, Lines::new(10, 25).expect("lines"));
}

#[test]
fn findings_on_other_lines_or_files_stay_apart() {
    let found = vec![
        raw("src/a.rs", 10, 12, "one"),
        raw("src/a.rs", 40, 42, "two"),
        raw("src/b.rs", 10, 12, "three"),
    ];
    let merged = merge(&[], found).expect("merge");
    let ids: Vec<u32> = merged.iter().map(|t| t.id.0).collect();
    assert_eq!(ids, [1, 2, 3]);
}

#[test]
fn a_finding_keeps_its_id_across_rounds_and_a_new_one_gets_the_next() {
    let earlier = vec![tracked(4, raw("src/a.rs", 10, 20, "old"))];
    let merged = merge(
        &earlier,
        vec![
            raw("src/a.rs", 18, 22, "same failure"),
            raw("src/c.rs", 1, 2, "new"),
        ],
    )
    .expect("merge");
    let ids: Vec<u32> = merged.iter().map(|t| t.id.0).collect();
    assert_eq!(ids, [4, 5]);
}

#[test]
fn lines_must_start_at_one_and_not_run_backwards() {
    assert!(Lines::new(0, 3).is_err());
    assert!(Lines::new(5, 4).is_err());
}

#[test]
fn a_confirmed_finding_passing_the_four_tests_blocks() {
    let outcome = Outcome::of(
        mis(),
        &raw("a.rs", 1, 2, "x"),
        &verified(Answer::Confirmed, pass()),
    );
    assert!(matches!(outcome, Outcome::Block));
}

#[test]
fn a_confirmed_finding_failing_a_test_becomes_a_ticket_of_its_type_from_the_review() {
    for (category, expected, evidence_reproduced) in [
        (Category::Defect, TicketType::Bug, false),
        (Category::Risk, TicketType::Risk, false),
        (Category::Debt, TicketType::Debt, false),
    ] {
        for failing in 0..4 {
            let mut tests = pass();
            match failing {
                0 => tests.category = false,
                1 => tests.evidence = false,
                2 => tests.realistic_actor = false,
                _ => tests.in_scope = false,
            }
            let mut finding = raw("a.rs", 1, 2, "x");
            finding.category = category;
            let mut check = verified(Answer::Confirmed, tests);
            check.reproduced = evidence_reproduced;
            let Outcome::Ticket(draft) = Outcome::of(mis(), &finding, &check) else {
                panic!("not a ticket");
            };
            assert_eq!(draft.properties.ticket_type(), expected);
            assert_eq!(draft.source, Source::Review { mission: mis() });
        }
    }
}

#[test]
fn a_reproduced_defect_ticket_carries_that_evidence_and_a_read_one_the_other() {
    let mut tests = pass();
    tests.in_scope = false;
    let mut check = verified(Answer::Confirmed, tests);
    check.reproduced = true;
    let Outcome::Ticket(draft) = Outcome::of(mis(), &raw("a.rs", 1, 2, "x"), &check) else {
        panic!("not a ticket");
    };
    assert!(matches!(
        draft.properties,
        Properties::Bug {
            evidence: Evidence::Reproduced,
            ..
        }
    ));
    check.reproduced = false;
    let Outcome::Ticket(draft) = Outcome::of(mis(), &raw("a.rs", 1, 2, "x"), &check) else {
        panic!("not a ticket");
    };
    assert!(matches!(
        draft.properties,
        Properties::Bug {
            evidence: Evidence::ReadOnly,
            ..
        }
    ));
}

#[test]
fn an_unsure_finding_is_a_ticket_even_when_it_would_pass() {
    let outcome = Outcome::of(
        mis(),
        &raw("a.rs", 1, 2, "x"),
        &verified(Answer::Unsure, pass()),
    );
    assert!(matches!(outcome, Outcome::Ticket(_)));
}

#[test]
fn a_refuted_finding_stays_in_the_log_only() {
    let outcome = Outcome::of(
        mis(),
        &raw("a.rs", 1, 2, "x"),
        &verified(Answer::Refuted, pass()),
    );
    assert!(matches!(outcome, Outcome::Logged));
}

#[test]
fn a_confirmed_missing_artefact_is_a_chore() {
    let mut finding = raw("a.rs", 1, 2, "x");
    finding.category = Category::MissingArtefact;
    let outcome = Outcome::of(mis(), &finding, &verified(Answer::Confirmed, pass()));
    assert!(matches!(outcome, Outcome::Chore));
}

fn outcomes(list: &[Outcome]) -> Vec<Outcome> {
    list.to_vec()
}

#[test]
fn the_verdict_follows_what_was_confirmed() {
    let none = Coverage::complete();
    assert_eq!(
        verdict(&outcomes(&[Outcome::Logged, Outcome::Chore]), &none, false),
        ReviewVerdict::Valid
    );
    assert_eq!(verdict(&[], &none, false), ReviewVerdict::Valid);
    assert_eq!(
        verdict(&outcomes(&[Outcome::Block, Outcome::Logged]), &none, false),
        ReviewVerdict::NotValid
    );
    assert_eq!(
        verdict(&outcomes(&[Outcome::Block]), &none, true),
        ReviewVerdict::NotValidNeedsHuman
    );
}

#[test]
fn a_stage_that_failed_makes_the_review_incomplete_never_valid() {
    let coverage = Coverage {
        stages_run: 4,
        stages_failed: 1,
        refuted: 0,
    };
    assert_eq!(verdict(&[], &coverage, false), ReviewVerdict::Incomplete);
    assert_eq!(
        verdict(&outcomes(&[Outcome::Block]), &coverage, false),
        ReviewVerdict::Incomplete
    );
}

#[test]
fn only_a_blocking_finding_can_need_a_human() {
    let mut check = verified(Answer::Confirmed, pass());
    check.needs_human = true;
    assert!(needs_human(&[(Outcome::Block, check.clone())]));
    assert!(!needs_human(&[(Outcome::Logged, check)]));
    assert!(!needs_human(&[(
        Outcome::Block,
        verified(Answer::Confirmed, pass())
    )]));
}

#[test]
fn lines_read_from_data_keep_their_check() {
    assert!(serde_json::from_str::<Lines>(r#"{"first":0,"last":3}"#).is_err());
    assert!(serde_json::from_str::<Lines>(r#"{"first":9,"last":2}"#).is_err());
    assert!(serde_json::from_str::<Lines>(r#"{"first":2,"last":9}"#).is_ok());
}

#[test]
fn a_range_widened_by_a_merge_collapses_with_the_next_finding_it_reaches() {
    let found = vec![
        raw("a.rs", 10, 20, "a"),
        raw("a.rs", 30, 40, "b"),
        raw("a.rs", 18, 35, "c"),
    ];
    let merged = merge(&[], found).expect("merge");
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].finding.lines, Lines::new(10, 40).expect("lines"));
}

#[test]
fn an_unsure_missing_artefact_is_a_task_ticket() {
    let mut finding = raw("a.rs", 1, 2, "x");
    finding.category = Category::MissingArtefact;
    let Outcome::Ticket(draft) = Outcome::of(mis(), &finding, &verified(Answer::Unsure, pass()))
    else {
        panic!("not a ticket");
    };
    assert_eq!(draft.properties.ticket_type(), TicketType::Task);
}
