//! MIS-0201 milestone 1: `review.md` from the findings and verdicts, as snapshots.

use super::*;
use crate::id::MissionId;
use crate::note::{Actor, Effort, Severity};

fn raw(category: Category, path: &str, title: &str) -> RawFinding {
    RawFinding {
        lens: Lens::Defect,
        category,
        path: path.to_owned(),
        lines: Lines::new(10, 20).expect("lines"),
        title: title.to_owned(),
        body: format!("{title}, in detail"),
        severity: Severity::High,
        actor: Actor::NormalUse,
        effort: Effort::S,
    }
}

fn check(answer: Answer, reproduced: bool) -> Verification {
    Verification {
        answer,
        reason: "read the caller".to_owned(),
        tests: FourTests {
            category: true,
            evidence: true,
            realistic_actor: true,
            in_scope: true,
        },
        reproduced,
        needs_human: false,
    }
}

fn verified(id: u32, finding: RawFinding, check: Verification) -> Verified {
    let outcome = Outcome::of(MissionId::new(201), &finding, &check);
    Verified {
        tracked: Tracked {
            id: FindingNumber(id),
            finding,
        },
        check,
        outcome,
    }
}

fn coverage(run: u32, failed: u32, refuted: u32) -> Coverage {
    Coverage {
        stages_run: run,
        stages_failed: failed,
        refuted,
    }
}

#[test]
fn a_review_with_no_finding_says_so_in_one_line() {
    let document = ReviewDocument::new(MissionId::new(201), "abc123", &[], coverage(3, 0, 0), None);
    assert_eq!(
        document.render(),
        "# Review of MIS-0201 at abc123\n\
         \n\
         Verdict: valid\n\
         \n\
         No finding.\n\
         \n\
         ## Coverage\n\
         \n\
         Stages run: 3, failed: 0, findings refuted: 0\n"
    );
}

#[test]
fn a_review_opens_on_the_verdict_then_blocks_with_trigger_and_proof_chores_and_coverage() {
    let findings = [
        verified(
            1,
            raw(Category::Defect, "src/a.rs", "Index out of range"),
            check(Answer::Confirmed, true),
        ),
        verified(
            2,
            raw(
                Category::MissingArtefact,
                "report.md",
                "No Tests removed section",
            ),
            check(Answer::Confirmed, false),
        ),
        verified(
            3,
            raw(Category::Risk, "src/b.rs", "Maybe racy"),
            check(Answer::Unsure, false),
        ),
    ];
    let document = ReviewDocument::new(
        MissionId::new(201),
        "abc123",
        &findings,
        coverage(5, 0, 1),
        None,
    );
    assert_eq!(
        document.render(),
        "# Review of MIS-0201 at abc123\n\
         \n\
         Verdict: not valid\n\
         \n\
         ## Blocks\n\
         \n\
         - F-1 Index out of range\n\
         \u{20} Trigger: normal use, src/a.rs:10-20\n\
         \u{20} Proof: a test that fails at the reviewed commit. Verifier: read the caller\n\
         \n\
         ## Chores\n\
         \n\
         - F-2 No Tests removed section\n\
         \n\
         ## Coverage\n\
         \n\
         Stages run: 5, failed: 0, findings refuted: 1\n\
         \n\
         ## Tickets\n\
         \n\
         - F-3 Maybe racy\n"
    );
}

#[test]
fn a_block_without_a_failing_test_says_it_was_read_only() {
    let findings = [verified(
        1,
        raw(Category::Defect, "src/a.rs", "Index out of range"),
        check(Answer::Confirmed, false),
    )];
    let text = ReviewDocument::new(
        MissionId::new(201),
        "abc123",
        &findings,
        coverage(2, 0, 0),
        None,
    )
    .render();
    assert!(
        text.contains("Proof: read only. Verifier: read the caller"),
        "{text}"
    );
}

#[test]
fn an_incomplete_review_says_so_on_its_first_line_of_verdict() {
    let document = ReviewDocument::new(MissionId::new(201), "abc123", &[], coverage(3, 1, 0), None);
    assert!(document.render().contains("Verdict: incomplete\n"));
}

#[test]
fn a_re_review_shows_whether_each_earlier_block_is_fixed() {
    let statuses = [
        (FindingNumber(1), BlockStatus::Fixed),
        (FindingNumber(2), BlockStatus::NotFixed),
    ];
    let document = ReviewDocument::new(
        MissionId::new(201),
        "def456",
        &[],
        coverage(3, 0, 0),
        Some(&statuses),
    );
    let text = document.render();
    assert!(
        text.contains("## Earlier blocks\n\n- F-1 fixed\n- F-2 not fixed\n"),
        "{text}"
    );
}
