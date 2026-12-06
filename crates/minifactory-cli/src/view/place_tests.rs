//! MIS-0068: every open mission is in one section and every count is the missions of its
//! section, on `status`, `view` and `view --all` (NB-0214).

use std::collections::BTreeSet;

use minifactory_model::{
    Declaration, MilestoneEvent, MissionId, MissionState, Role, SessionEvent, Timestamp,
};
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::app::App;
use super::draw::draw_with;
use super::look::Look;
use super::model::{Facts, Section, count, items, place, read};
use super::screen_tests::screen_of;
use super::tests::Fixture;
use crate::overview::model::read_all;
use crate::overview::projects::Project;

fn facts(state: MissionState) -> Facts {
    Facts {
        state,
        live_session: false,
        open_question: false,
        queue_takes: false,
    }
}

#[test]
fn a_held_mission_a_mission_in_problem_and_a_draft_need_you() {
    for state in [
        MissionState::Held,
        MissionState::Problem,
        MissionState::Draft,
    ] {
        assert_eq!(place(facts(state)), Section::Waiting, "{state}");
        // A live session does not take them out of it.
        let live = Facts {
            live_session: true,
            ..facts(state)
        };
        assert_eq!(place(live), Section::Waiting, "{state} with a session");
    }
}

#[test]
fn a_mission_waiting_on_a_question_needs_you_whatever_its_state() {
    for state in MissionState::ALL {
        let asked = Facts {
            open_question: true,
            live_session: true,
            queue_takes: true,
            ..facts(state)
        };
        assert_eq!(place(asked), Section::Waiting, "{state}");
    }
}

#[test]
fn a_running_mission_with_no_session_and_no_question_needs_you() {
    assert_eq!(place(facts(MissionState::Running)), Section::Waiting);
}

#[test]
fn a_running_mission_with_a_live_session_runs() {
    let live = Facts {
        live_session: true,
        ..facts(MissionState::Running)
    };
    assert_eq!(place(live), Section::Running);
}

#[test]
fn a_review_mission_runs_with_or_without_a_session() {
    assert_eq!(place(facts(MissionState::Review)), Section::Running);
    let live = Facts {
        live_session: true,
        ..facts(MissionState::Review)
    };
    assert_eq!(place(live), Section::Running);
}

#[test]
fn a_ready_mission_is_queued_and_runs_only_with_a_live_session() {
    let ready = Facts {
        queue_takes: true,
        ..facts(MissionState::Ready)
    };
    assert_eq!(place(ready), Section::Queued);
    let live = Facts {
        live_session: true,
        ..ready
    };
    assert_eq!(place(live), Section::Running);
}

#[test]
fn a_done_mission_with_its_merge_to_do_is_queued_even_with_a_leftover_session() {
    let to_merge = Facts {
        queue_takes: true,
        ..facts(MissionState::Done)
    };
    assert_eq!(place(to_merge), Section::Queued);
    let leftover = Facts {
        live_session: true,
        ..to_merge
    };
    assert_eq!(place(leftover), Section::Queued);
}

#[test]
fn a_done_merged_or_abandoned_mission_is_done_and_a_live_session_does_not_make_it_run() {
    for state in [MissionState::Done, MissionState::Abandoned] {
        assert_eq!(place(facts(state)), Section::Done, "{state}");
        let leftover = Facts {
            live_session: true,
            ..facts(state)
        };
        assert_eq!(place(leftover), Section::Done, "{state} with a session");
    }
}

struct Everything {
    f: Fixture,
    /// The missions and the section each must be in.
    expected: Vec<(MissionId, Section)>,
}

/// One store with every case: a review mission with a live session and an open question;
/// a running mission no session runs; a held mission; a ready mission with a live session;
/// a review mission between two sessions; a done mission with a live leftover session
/// and its merge done; a done one with its merge to do; a ready one; a done merged one.
fn everything() -> Everything {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let live = [SessionEvent::Heartbeat {
        at: Timestamp::from_unix_seconds(now - 5),
    }];
    let started = |f: &Fixture, id: MissionId, milestone| {
        f.declare(
            id,
            vec![
                Declaration::Validate,
                Declaration::Milestone(MilestoneEvent::Started { milestone }),
            ],
        );
    };
    let mut expected = Vec::new();
    let (asked, milestones) = f.mission("Review that asks", 1);
    f.to_review(asked, &milestones);
    let asking = f.session(asked, Role::Reviewer, "laptop", now - 60, &live);
    f.ask(asked, asking, "Which parser?");
    expected.push((asked, Section::Waiting));
    let (orphan, milestones) = f.mission("Orphan", 1);
    started(&f, orphan, milestones[0]);
    expected.push((orphan, Section::Waiting));
    let (held, _) = f.mission("Held", 1);
    f.declare(
        held,
        vec![
            Declaration::Validate,
            Declaration::Hold {
                reason: "reviewer stopped".to_owned(),
                next: "minifactory show MIS-0003".to_owned(),
            },
        ],
    );
    expected.push((held, Section::Waiting));
    // A held mission with two open questions: three rows, one mission.
    let (twice, _) = f.mission("Held and asked twice", 1);
    f.declare(
        twice,
        vec![
            Declaration::Validate,
            Declaration::Hold {
                reason: "reviewer stopped".to_owned(),
                next: "minifactory show MIS-0010".to_owned(),
            },
        ],
    );
    f.ask(twice, asking, "First?");
    f.ask(twice, asking, "Second?");
    expected.push((twice, Section::Waiting));
    let (working, milestones) = f.mission("Coder at work", 1);
    started(&f, working, milestones[0]);
    f.session(working, Role::Coder, "laptop", now - 60, &live);
    expected.push((working, Section::Running));
    let (between, milestones) = f.mission("Between sessions", 1);
    f.to_review(between, &milestones);
    expected.push((between, Section::Running));
    let leftover = f.done_mission("Done with a leftover session");
    f.merge_branch(leftover);
    f.session(leftover, Role::Coder, "desk", now - 90, &live);
    expected.push((leftover, Section::Done));
    let to_merge = f.done_mission("Merge to do");
    expected.push((to_merge, Section::Queued));
    let (ready, _) = f.mission("Ready", 1);
    f.declare(ready, vec![Declaration::Validate]);
    expected.push((ready, Section::Queued));
    let merged = f.done_mission("Merged");
    f.merge_branch(merged);
    expected.push((merged, Section::Done));
    let (abandoned, _) = f.mission("Abandoned", 1);
    f.declare(abandoned, vec![Declaration::Abandon]);
    expected.push((abandoned, Section::Done));
    Everything { f, expected }
}

/// How many of `expected` belong in `section`.
fn counts_of(expected: &[(MissionId, Section)], section: Section) -> usize {
    expected
        .iter()
        .filter(|(_, placed)| *placed == section)
        .count()
}

#[test]
fn the_store_places_each_mission_in_the_section_the_rule_gives_it() {
    let Everything { f, expected } = everything();
    let snapshot = read(&f.store, f.now).expect("reads");
    for (mission, section) in &expected {
        assert_eq!(
            snapshot.places.get(&mission.to_string()),
            Some(section),
            "{mission}"
        );
    }
    // The session of the leftover is not a row under RUNNING.
    let running = items(&snapshot, Section::Running, f.now);
    let sessions: Vec<&str> = running
        .iter()
        .filter_map(|row| row.mission.as_deref())
        .collect();
    assert_eq!(sessions, ["MIS-0005", "MIS-0006"]);
}

fn rendered(app: &App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    terminal
        .draw(|frame| draw_with(frame, app, false))
        .expect("draws");
    screen_of(&terminal)
}

#[test]
fn status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place() {
    let Everything { f, expected } = everything();
    // Every count is the number of the missions the fixture puts in the section; nothing in
    // the store is a proposed decision, so no item waits that belongs to no mission.
    let (running, waiting, queued, done) = (
        counts_of(&expected, Section::Running),
        counts_of(&expected, Section::Waiting),
        counts_of(&expected, Section::Queued),
        counts_of(&expected, Section::Done),
    );

    // `status`, plain form.
    let status = f.here(crate::status::run).expect("status").text();
    for line in [
        format!("running {running}"),
        format!("queued {queued}"),
        format!("waiting {waiting}"),
        format!("done {done}"),
    ] {
        assert!(
            status.lines().any(|found| found == line),
            "{line}\n{status}"
        );
    }

    // `view`: Home's counts line, and the sidebar's Inbox count and its two counts.
    let snapshot = read(&f.store, f.now).expect("reads");
    let records = super::pages::inbox_count(&snapshot);
    let screen = rendered(&App::new(snapshot).with_look(Look::still()));
    // Home counts the live sessions, which are the three rows of "Running now": the review
    // that asks, the coder at work, and the leftover of a done mission. Done and abandoned
    // are told apart, and add up to `status`'s done.
    let (live, abandoned) = (3, 1);
    let header = format!(
        "◆ {waiting} need you    ◍ {live} running    ○ {queued} queued    ● {} done    ⊘ {abandoned} abandoned",
        done - abandoned
    );
    assert!(screen.contains(&header), "{header}\n{screen}");
    // The sidebar counts the records the Inbox lists (DEC-0076), not the missions.
    assert_eq!(
        super::act_tests::waiting_count(&screen),
        format!("Inbox {records}"),
        "{screen}"
    );
    for side in [format!("◍ {live} running"), format!("○ {queued} queued")] {
        assert!(
            screen
                .lines()
                .any(|line| line.trim_start().starts_with(&side)),
            "{side}\n{screen}"
        );
    }

    // `view --all`, plain form.
    let project = Project {
        name: "all".to_owned(),
        path: f.path().to_path_buf(),
    };
    let plain = read_all(&[project], f.now)[0].plain().join("\n");
    let line = format!("running {running} waiting {waiting} queued {queued} done {done} ");
    assert!(plain.contains(&line), "{line}\n{plain}");

    // Each mission is in exactly one section.
    let snapshot = read(&f.store, f.now).expect("reads");
    for (mission, section) in &expected {
        let id = mission.to_string();
        let found: BTreeSet<usize> = Section::ALL
            .iter()
            .enumerate()
            .filter(|(_, listed)| {
                items(&snapshot, **listed, f.now)
                    .iter()
                    .any(|row| row.mission.as_deref() == Some(id.as_str()))
            })
            .map(|(at, _)| at)
            .collect();
        let at = Section::ALL
            .iter()
            .position(|listed| listed == section)
            .expect("a section");
        assert_eq!(
            found,
            BTreeSet::from([at]),
            "{id} should be only in {section:?}"
        );
    }
    assert_eq!(count(&snapshot, Section::Running), running);
}

#[test]
fn a_mission_counts_once_under_needs_you_however_many_questions_or_reasons_it_has() {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let live = [SessionEvent::Heartbeat {
        at: Timestamp::from_unix_seconds(now - 5),
    }];
    let (twice, _) = f.mission("Two questions", 1);
    f.declare(twice, vec![Declaration::Validate]);
    let session = f.session(twice, Role::Coder, "laptop", now - 60, &live);
    f.ask(twice, session, "First?");
    f.ask(twice, session, "Second?");
    let snapshot = read(&f.store, f.now).expect("reads");
    assert_eq!(items(&snapshot, Section::Waiting, f.now).len(), 2);
    assert_eq!(count(&snapshot, Section::Waiting), 1);

    let (held, _) = f.mission("Held and asked", 1);
    f.declare(
        held,
        vec![
            Declaration::Validate,
            Declaration::Hold {
                reason: "stopped".to_owned(),
                next: "minifactory show MIS-0002".to_owned(),
            },
        ],
    );
    f.ask(held, session, "Held, still asking?");
    let snapshot = read(&f.store, f.now).expect("reads");
    // Two questions, one held row and one question on the held mission: four rows, two missions.
    assert_eq!(items(&snapshot, Section::Waiting, f.now).len(), 4);
    assert_eq!(count(&snapshot, Section::Waiting), 2);
}

#[test]
fn a_running_triage_shows_one_running_on_the_sidebar_and_on_home_and_one_row_of_running_now() {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    f.triage_session(
        now - 60,
        &[SessionEvent::Heartbeat {
            at: Timestamp::from_unix_seconds(now - 5),
        }],
    );
    let snapshot = read(&f.store, f.now).expect("reads");
    let screen = rendered(&App::new(snapshot).with_look(Look::still()));
    // Home's counts line and the sidebar's count both say 1.
    assert!(screen.contains("◍ 1 running"), "{screen}");
    assert!(
        screen
            .lines()
            .any(|line| line.trim_start().starts_with("◍ 1 running")),
        "the sidebar:\n{screen}"
    );
    assert!(!screen.contains("◍ 0 running"), "{screen}");
    // "Running now" holds the one row, which is the triage agent's, bound to the project.
    let rows = screen
        .lines()
        .filter(|line| line.contains("triage") && line.contains("SES-0001"))
        .count();
    assert_eq!(rows, 1, "{screen}");
    assert!(!screen.contains("Nothing runs."), "{screen}");
    // `status` keeps counting missions.
    let status = f.here(crate::status::run).expect("status").text();
    assert!(status.lines().any(|line| line == "running 0"), "{status}");
}
