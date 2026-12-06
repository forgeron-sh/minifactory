//! MIS-0201 milestone 1: re-review on the fix diff only (DEC-0086 stage 7).

use super::*;
use crate::id::MissionId;
use crate::note::{Actor, Effort, Severity};

fn mis() -> MissionId {
    MissionId::new(201)
}

fn raw(path: &str, first: u32, last: u32) -> RawFinding {
    RawFinding {
        lens: Lens::Defect,
        category: Category::Defect,
        path: path.to_owned(),
        lines: Lines::new(first, last).expect("lines"),
        title: "wrong result".to_owned(),
        body: "wrong result on an empty list".to_owned(),
        severity: Severity::High,
        actor: Actor::NormalUse,
        effort: Effort::S,
    }
}

fn confirmed() -> Verification {
    Verification {
        answer: Answer::Confirmed,
        reason: "the guard upstream does not cover it".to_owned(),
        tests: FourTests {
            category: true,
            evidence: true,
            realistic_actor: true,
            in_scope: true,
        },
        reproduced: false,
        needs_human: false,
    }
}

fn diff() -> FixDiff {
    FixDiff::new(vec![Changed {
        path: "src/a.rs".to_owned(),
        lines: Lines::new(10, 30).expect("lines"),
    }])
}

fn fresh() -> Reround {
    Reround {
        undoes: None,
        security: false,
    }
}

fn block(id: u32, proofs: &[&str]) -> Block {
    Block {
        id: FindingNumber(id),
        proofs: proofs.iter().map(|proof| (*proof).to_owned()).collect(),
    }
}

fn run(test: &str, passed: bool) -> ProofRun {
    ProofRun {
        test: test.to_owned(),
        passed,
    }
}

#[test]
fn a_new_confirmed_finding_inside_the_fix_diff_still_blocks() {
    let outcome = rereview_outcome(
        mis(),
        &raw("src/a.rs", 12, 14),
        &confirmed(),
        &diff(),
        fresh(),
    );
    assert_eq!(outcome, Outcome::Block);
}

#[test]
fn a_new_finding_outside_the_fix_diff_becomes_a_ticket_and_does_not_block() {
    for finding in [raw("src/a.rs", 100, 110), raw("src/b.rs", 12, 14)] {
        let outcome = rereview_outcome(mis(), &finding, &confirmed(), &diff(), fresh());
        assert!(matches!(outcome, Outcome::Ticket(_)), "{outcome:?}");
    }
}

#[test]
fn a_finding_asking_to_undo_an_earlier_round_is_dropped() {
    let undo = Reround {
        undoes: Some(FindingNumber(2)),
        security: false,
    };
    let outcome = rereview_outcome(mis(), &raw("src/a.rs", 12, 14), &confirmed(), &diff(), undo);
    assert_eq!(outcome, Outcome::Logged);
}

#[test]
fn a_finding_asking_to_undo_an_earlier_round_is_kept_when_marked_security() {
    let undo = Reround {
        undoes: Some(FindingNumber(2)),
        security: true,
    };
    let outcome = rereview_outcome(mis(), &raw("src/a.rs", 12, 14), &confirmed(), &diff(), undo);
    assert_eq!(outcome, Outcome::Block);
}

#[test]
fn a_security_finding_outside_the_fix_diff_still_does_not_block() {
    let undo = Reround {
        undoes: Some(FindingNumber(2)),
        security: true,
    };
    let outcome = rereview_outcome(mis(), &raw("src/z.rs", 1, 2), &confirmed(), &diff(), undo);
    assert!(matches!(outcome, Outcome::Ticket(_)), "{outcome:?}");
}

#[test]
fn a_refuted_finding_stays_logged_on_a_re_review() {
    let mut check = confirmed();
    check.answer = Answer::Refuted;
    let outcome = rereview_outcome(mis(), &raw("src/a.rs", 12, 14), &check, &diff(), fresh());
    assert_eq!(outcome, Outcome::Logged);
}

#[test]
fn a_block_is_fixed_when_every_proof_test_passed_at_the_new_head() {
    let runs = [run("t::one", true), run("t::two", true)];
    assert_eq!(
        block_status(&block(1, &["t::one", "t::two"]), &runs),
        BlockStatus::Fixed
    );
}

#[test]
fn a_block_is_not_fixed_when_a_proof_failed_or_never_ran() {
    let runs = [run("t::one", true), run("t::two", false)];
    assert_eq!(
        block_status(&block(1, &["t::one", "t::two"]), &runs),
        BlockStatus::NotFixed
    );
    assert_eq!(
        block_status(&block(1, &["t::one", "t::missing"]), &runs),
        BlockStatus::NotFixed
    );
}

#[test]
fn a_block_with_no_proof_test_is_not_fixed() {
    assert_eq!(block_status(&block(1, &[]), &[]), BlockStatus::NotFixed);
}
