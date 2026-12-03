use super::*;

fn every(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n).unwrap()
}

fn due(done: u32, running: Option<u32>, launch: bool) -> StewardDue {
    StewardDue {
        done,
        running: running.map(SessionId::new),
        launch,
    }
}

#[test]
fn nothing_is_said_below_every() {
    assert_eq!(
        decide(every(2), &due(1, None, false), false),
        Decision::Nothing
    );
    assert_eq!(
        decide(every(2), &due(0, None, false), true),
        Decision::Nothing
    );
}

#[test]
fn a_running_steward_below_every_says_nothing() {
    assert_eq!(
        decide(every(3), &due(2, Some(4), false), false),
        Decision::Nothing
    );
}

#[test]
fn a_due_steward_is_launched() {
    assert_eq!(
        decide(every(2), &due(2, None, true), false),
        Decision::Launch
    );
    assert_eq!(
        decide(every(2), &due(5, None, true), false),
        Decision::Launch
    );
}

#[test]
fn a_running_steward_blocks_a_due_launch_and_is_named_on_one_line() {
    let Decision::NotLaunched { cause } = decide(every(2), &due(2, Some(3), false), false) else {
        panic!("expected a refusal");
    };
    assert!(cause.contains("SES-0003"), "{cause}");
    assert!(!cause.contains('\n'), "{cause}");
}

#[test]
fn an_attempt_that_recorded_no_session_is_not_tried_again() {
    let Decision::NotLaunched { cause } = decide(every(1), &due(1, None, true), true) else {
        panic!("expected a refusal");
    };
    assert!(cause.contains("no steward session"), "{cause}");
    assert!(!cause.contains('\n'), "{cause}");
}

#[test]
fn the_entry_of_a_launch_and_of_a_refusal_say_their_line_and_json() {
    let launched = Entry {
        after: MissionId::new(2),
        outcome: Ok(SessionId::new(7)),
    };
    assert_eq!(launched.line(), "steward SES-0007 after MIS-0002");
    assert_eq!(
        launched.json(),
        json!({ "after": "MIS-0002", "session": "SES-0007", "cause": null })
    );
    let refused = Entry {
        after: MissionId::new(1),
        outcome: Err("a steward session SES-0003 runs".to_owned()),
    };
    assert_eq!(
        refused.line(),
        "steward not launched after MIS-0001: a steward session SES-0003 runs"
    );
    assert_eq!(
        refused.json(),
        json!({ "after": "MIS-0001", "session": null, "cause": "a steward session SES-0003 runs" })
    );
}
