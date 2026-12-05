use std::num::NonZeroU32;

use super::*;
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
