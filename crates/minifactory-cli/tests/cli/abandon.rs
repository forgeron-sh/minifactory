//! MIS-0061 milestone 4: `mission abandon` is a human gate on any open mission that no
//! live session works on (DEC-0040).

use minifactory_model::SessionEvent;
use minifactory_model::{Declaration, Ending, MissionId, MissionSnapshot, MissionState, Role};

use crate::common::*;

/// One mission in each state, MIS-0001 draft to MIS-0007 done, MIS-0008 abandoned.
fn seeded() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let hold = || Declaration::Hold {
        reason: "stopped".to_owned(),
        next: "minifactory show MIS-0001".to_owned(),
    };
    // MIS-0001 draft.
    mission(&store, "Draft", 1);
    // MIS-0002 ready.
    let (ready, _) = mission(&store, "Ready", 1);
    declare(&store, ready, vec![Declaration::Validate]);
    // MIS-0003 running.
    let (running, milestones) = mission(&store, "Running", 2);
    let mut start = vec![Declaration::Validate];
    start.extend(steps(milestones[0]).into_iter().take(1));
    declare(&store, running, start);
    // MIS-0004 review.
    let (review, milestones) = mission(&store, "Review", 1);
    to_review(&store, review, &milestones);
    // MIS-0005 held.
    let (held, _) = mission(&store, "Held", 1);
    declare(&store, held, vec![Declaration::Validate, hold()]);
    // MIS-0006 problem.
    in_problem(&store, "Problem");
    // MIS-0007 done.
    let (done, milestones) = mission(&store, "Done", 1);
    to_review(&store, done, &milestones);
    declare(&store, done, vec![Declaration::Valid]);
    // MIS-0008 abandoned.
    let (gone, _) = mission(&store, "Gone", 1);
    declare(&store, gone, vec![Declaration::Abandon]);
    repo
}

fn state(repo: &Repo, number: u32) -> MissionState {
    repo.store()
        .read::<MissionSnapshot>(MissionId::new(number))
        .unwrap()
        .unwrap()
        .snapshot
        .state
}

#[test]
fn a_human_abandons_a_mission_from_draft_ready_running_review_held_and_problem() {
    let repo = seeded();
    for (number, from) in [
        (1, MissionState::Draft),
        (2, MissionState::Ready),
        (3, MissionState::Running),
        (4, MissionState::Review),
        (5, MissionState::Held),
        (6, MissionState::Problem),
    ] {
        assert_eq!(state(&repo, number), from, "MIS-{number:04}");
        let id = format!("MIS-{number:04}");
        let run = repo.run(&["mission", "abandon", &id]);
        assert_eq!(run.code, 0, "{id}: {}", run.stderr);
        assert!(run.stdout.contains(&id), "{}", run.stdout);
        assert_eq!(state(&repo, number), MissionState::Abandoned, "{id}");
    }
}

#[test]
fn an_abandonment_is_refused_from_done_and_abandoned_and_writes_nothing() {
    let repo = seeded();
    for number in [7, 8] {
        let before = refs(&repo.path);
        let id = format!("MIS-{number:04}");
        let run = repo.run(&["mission", "abandon", &id]);
        let line = run.assert_one_line_error();
        assert!(line.contains(&id), "{line}");
        assert_eq!(refs(&repo.path), before, "{id}");
    }
    assert_eq!(state(&repo, 7), MissionState::Done);
}

#[test]
fn abandon_prints_one_json_value() {
    let repo = seeded();
    let value = repo
        .run(&["mission", "abandon", "MIS-0002", "--json"])
        .json();
    assert_eq!(value["id"], "MIS-0002", "{value}");
    assert_eq!(value["state"], "abandoned", "{value}");
}

#[test]
fn abandon_is_a_human_gate_refused_to_every_agent_role() {
    let repo = seeded();
    for role in ["author", "coder", "reviewer", "fixer"] {
        let before = refs(&repo.path);
        let run = run_as(&repo.path, role, &["mission", "abandon", "MIS-0002"]);
        let line = run.assert_one_line_refusal();
        assert!(line.contains("human gate"), "{role}: {line}");
        assert_eq!(refs(&repo.path), before, "{role}");
    }
    assert_eq!(state(&repo, 2), MissionState::Ready);
}

/// A session of MIS-0003, started `started` seconds ago, with `events` after its start.
fn session_of_running(repo: &Repo, started: u64, beat: Option<u64>, events: &[SessionEvent]) {
    let now = crate::sessions::now();
    let mut all = Vec::new();
    if let Some(beat) = beat {
        all.push(SessionEvent::Heartbeat { at: at(now - beat) });
    }
    all.extend(events.iter().cloned());
    crate::sessions::session(
        &repo.store(),
        MissionId::new(3),
        Role::Coder,
        "laptop",
        now - started,
        &all,
    );
}

#[test]
fn a_live_session_of_the_mission_refuses_the_abandonment_naming_its_log() {
    let repo = seeded();
    // A heartbeat 30 seconds ago, an interval of 300: younger than three intervals.
    session_of_running(&repo, 60, Some(30), &[]);
    let before = refs(&repo.path);
    let run = repo.run(&["mission", "abandon", "MIS-0003"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("SES-0001"), "{line}");
    assert!(line.contains("live"), "{line}");
    assert!(line.contains("minifactory logs MIS-0003"), "{line}");
    assert_eq!(refs(&repo.path), before);
    assert_eq!(state(&repo, 3), MissionState::Running);
}

#[test]
fn a_session_that_ended_or_went_silent_or_belongs_to_another_mission_does_not_refuse() {
    // Ended.
    let repo = seeded();
    let now = crate::sessions::now();
    session_of_running(
        &repo,
        600,
        Some(500),
        &[SessionEvent::Ended {
            at: at(now - 400),
            how: Ending::Exited { code: 0 },
        }],
    );
    assert_eq!(repo.run(&["mission", "abandon", "MIS-0003"]).code, 0);

    // Silent for more than three intervals, with no end recorded.
    let repo = seeded();
    session_of_running(&repo, 10_800, Some(7_200), &[]);
    assert_eq!(repo.run(&["mission", "abandon", "MIS-0003"]).code, 0);

    // Live, but on another mission.
    let repo = seeded();
    let now = crate::sessions::now();
    crate::sessions::session(
        &repo.store(),
        MissionId::new(2),
        Role::Coder,
        "laptop",
        now - 60,
        &[SessionEvent::Heartbeat { at: at(now - 30) }],
    );
    assert_eq!(repo.run(&["mission", "abandon", "MIS-0003"]).code, 0);
    assert_eq!(state(&repo, 3), MissionState::Abandoned);
}

#[test]
fn abandon_names_a_mission_that_does_not_exist() {
    let repo = seeded();
    let run = repo.run(&["mission", "abandon", "MIS-0099"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0099"), "{line}");
}
