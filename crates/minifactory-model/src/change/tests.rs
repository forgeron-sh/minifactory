use std::num::NonZeroU32;

use super::*;
use crate::id::FixId;
use crate::id::MilestoneId;

fn mission() -> Mission {
    Mission::new(MissionId::new(155), "Flow:\n  states `checks`")
}

fn milestone(position: u32, title: &str) -> Milestone {
    Milestone::new(
        MilestoneId::new(position),
        MissionId::new(155),
        NonZeroU32::new(position).unwrap(),
        title,
    )
}

#[test]
fn the_title_is_the_mission_on_one_line_and_never_longer_than_the_limit() {
    let text = change_text(&mission(), &[], &ChangeReport::default(), Rounds::default());
    assert_eq!(text.title, "MIS-0155: Flow: states `checks`");
    let long = Mission::new(MissionId::new(1), "x".repeat(300));
    let text = change_text(&long, &[], &ChangeReport::default(), Rounds::default());
    assert_eq!(text.title.chars().count(), TITLE_LIMIT);
}

#[test]
fn the_body_names_milestones_in_order_tickets_delta_and_every_round() {
    let report = ChangeReport {
        tickets_closed: vec!["T-1 fix it".to_owned()],
        product_delta: "A change opens.".to_owned(),
        ..ChangeReport::default()
    };
    let text = change_text(
        &mission(),
        &[milestone(2, "second"), milestone(1, "first")],
        &report,
        Rounds { fix: 2, merge: 1 },
    );
    let first = text.body.find("1. first").unwrap();
    let second = text.body.find("2. second").unwrap();
    assert!(first < second);
    assert!(text.body.contains("- T-1 fix it"));
    assert!(text.body.contains("A change opens."));
    assert!(text.body.contains("fix rounds: 2"));
    assert!(text.body.contains("merge rounds: 1"));
}

#[test]
fn the_text_is_a_function_of_its_inputs_and_a_later_round_keeps_the_earlier_content() {
    let report = ChangeReport::default();
    let a = change_text(&mission(), &[milestone(1, "m")], &report, Rounds::default());
    let b = change_text(&mission(), &[milestone(1, "m")], &report, Rounds::default());
    assert_eq!(a, b);
    let later = change_text(
        &mission(),
        &[milestone(1, "m")],
        &report,
        Rounds { fix: 1, merge: 0 },
    );
    assert!(later.body.contains("1. m"));
    assert!(later.body.contains("fix rounds: 1"));
}

#[test]
fn a_change_id_is_one_word() {
    assert!(ChangeId::new("42").is_ok());
    assert!(ChangeId::new("").is_err());
    assert!(ChangeId::new("a b").is_err());
    assert_eq!(mission_branch(MissionId::new(7)), "minifactory/MIS-0007");
}

fn failed(name: &str, tail: &str) -> FailedJob {
    FailedJob {
        name: name.to_owned(),
        log_tail: tail.to_owned(),
    }
}

#[test]
fn a_failed_job_becomes_a_finding_with_the_end_of_its_log_inside_a_fence_it_cannot_close() {
    let head = Head("abc".to_owned());
    let found = failure_findings(
        &head,
        &[
            failed("test", "error: boom\n"),
            failed("lint", "```\nx\n```"),
        ],
    );
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].title, "Check failed: test");
    assert!(found[0].body.contains("`test` failed at head `abc`"));
    assert!(found[0].body.contains("```text\nerror: boom\n```"));
    assert!(
        found[1].body.contains("````text\n```\nx\n```\n````"),
        "{}",
        found[1].body
    );
    let none = failure_findings(&head, &[failed("build", "  \n")]);
    assert!(none[0].body.contains("kept no log"));
}

#[test]
fn the_causes_of_the_rounds_follow_the_events_and_skip_merge_rounds_and_a_last_failure() {
    let id = MissionId::new(157);
    let fix = |n: u32, title: &str| FixItem::new(FixId::new(n), id, 1, title);
    let events = [
        MissionEvent::ChecksFailed {
            mission: id,
            fixes: vec![FixId::new(1), FixId::new(2)],
            findings: Vec::new(),
        },
        MissionEvent::Verdict {
            mission: id,
            verdict: crate::flow::Verdict::NotValid,
            fixes: vec![FixId::new(3)],
            findings: Vec::new(),
        },
        MissionEvent::ChecksFailed {
            mission: id,
            fixes: Vec::new(),
            findings: vec![Finding {
                title: "t".to_owned(),
                body: String::new(),
            }],
        },
    ];
    let items = [
        fix(1, "Check failed: build"),
        fix(2, "Check failed: test"),
        fix(3, "a finding"),
    ];
    assert_eq!(
        round_causes(&events, &items),
        [
            "fix round 1, from the checks: Check failed: build; Check failed: test",
            "fix round 2, from the review: a finding",
        ]
    );
}

#[test]
fn the_body_lists_each_round_with_its_cause() {
    let report = ChangeReport {
        round_causes: vec![
            "fix round 1, from the checks: Check failed: test".to_owned(),
            "fix round 2, from the checks: Check failed: lint".to_owned(),
        ],
        ..ChangeReport::default()
    };
    let text = change_text(&mission(), &[], &report, Rounds { fix: 2, merge: 0 });
    let one = text.body.find("fix round 1").unwrap();
    let two = text.body.find("fix round 2").unwrap();
    assert!(one < two);
    assert!(text.body.contains("fix rounds: 2"));
}
