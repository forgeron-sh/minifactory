//! MIS-0100 milestone 1: the pages as data, on stores made as the other tests of the view
//! make them. The tables of DEC-0060 are written out here, apart from the code's own.

use minifactory_model::{
    Declaration, Ending, MilestoneEvent, MissionState, Role, SessionEvent, Timestamp,
};

use super::act_tests::acting;
use super::icons::IconSet;
use super::model::{Section, count, read};
use super::pages::{
    Line, MissionColumn, Page, SessionColumn, counts, inbox, mission_column, mission_glyph,
    missions, running_now, session_column, sessions, sidebar,
};
use super::tests::{Fixture, seeded};

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

/// DEC-0060's board of missions and the prototype's glyphs, one row per state. Abandoned
/// is off the board (DEC-0081).
const MISSION_TABLE: [(MissionState, Option<MissionColumn>, &str); 10] = [
    (MissionState::Draft, Some(MissionColumn::Draft), "◌"),
    (MissionState::Ready, Some(MissionColumn::Ready), "○"),
    (MissionState::Running, Some(MissionColumn::InProgress), "◍"),
    (MissionState::Checks, Some(MissionColumn::InProgress), "◍"),
    (MissionState::Review, Some(MissionColumn::InReview), "◉"),
    (MissionState::Human, Some(MissionColumn::InReview), "◉"),
    (MissionState::Done, Some(MissionColumn::Done), "●"),
    (MissionState::Problem, Some(MissionColumn::InProgress), "✕"),
    (MissionState::Held, Some(MissionColumn::InProgress), "‖"),
    (MissionState::Abandoned, None, "⊘"),
];

#[test]
fn every_mission_state_lands_in_its_column_with_its_own_glyph() {
    assert_eq!(MISSION_TABLE.len(), MissionState::ALL.len());
    for state in MissionState::ALL {
        let (_, column, glyph) = MISSION_TABLE
            .iter()
            .find(|(listed, _, _)| *listed == state)
            .unwrap_or_else(|| panic!("{state:?} has no row"));
        assert_eq!(mission_column(state), *column, "{state:?}");
        assert_eq!(
            mission_glyph(state).glyph(IconSet::Unicode),
            *glyph,
            "{state:?}"
        );
    }
}

/// `acting()` and a running mission and an abandoned one: a mission in every state.
pub(super) fn every_state() -> Fixture {
    let f = acting();
    let (running, milestones) = f.mission("At work", 1);
    f.declare(
        running,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    let (abandoned, _) = f.mission("Given up", 1);
    f.declare(abandoned, vec![Declaration::Abandon]);
    f
}

#[test]
fn the_missions_board_puts_each_mission_in_its_column_with_its_state_glyph() {
    let f = every_state();
    let snapshot = read(&f.store, f.now).expect("reads");
    let columns = missions(&snapshot, f.now);
    // The five columns, then the missions off the board.
    assert_eq!(columns.len(), MissionColumn::ALL.len() + 1);
    let mut states = std::collections::BTreeSet::new();
    for (index, cards) in columns.iter().enumerate() {
        for card in cards {
            let (_, column, glyph) = MISSION_TABLE
                .iter()
                .find(|(state, _, _)| *state == card.state)
                .expect("a row");
            assert_eq!(
                MissionColumn::ALL.get(index).copied(),
                *column,
                "{}",
                card.id
            );
            assert_eq!(card.column, *column, "{}", card.id);
            assert_eq!(mission_glyph(card.state).glyph(IconSet::Unicode), *glyph);
            states.insert(card.state.as_str());
        }
    }
    // Every state is listed, and every mission once.
    // The git store this view reads until MIS-0147 never reaches `checks` or `human`,
    // which only the server writes, so the fixture has no mission in them.
    assert_eq!(states.len(), MissionState::ALL.len() - 2, "{states:?}");
    assert_eq!(
        columns.iter().map(Vec::len).sum::<usize>(),
        snapshot.missions.len()
    );
    // In a column the missions follow their identifiers, which is the order of the list.
    for cards in &columns {
        let ids: Vec<&str> = cards.iter().map(|card| card.id.as_str()).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        assert_eq!(ids, sorted);
    }
}

#[test]
fn a_card_says_what_its_column_does_not() {
    let f = every_state();
    let snapshot = read(&f.store, f.now).expect("reads");
    let cards: Vec<_> = missions(&snapshot, f.now).into_iter().flatten().collect();
    let card = |id: &str| cards.iter().find(|card| card.id == id).expect(id);
    // Held says why; a draft says it waits to be validated; a mission with a live session
    // has its duration in the corner; the queue says the place of a ready one.
    assert_eq!(card("MIS-0003").line, "held: reviewer stopped");
    assert_eq!(card("MIS-0005").line, "to validate");
    assert!(
        card("MIS-0001").corner.ends_with('s') || card("MIS-0001").corner.contains('m'),
        "{:?}",
        card("MIS-0001").corner
    );
    assert!(
        card("MIS-0008").corner.starts_with("queued "),
        "{:?}",
        card("MIS-0008")
    );
    assert_eq!(card("MIS-0007").line, "needs a decision");
}

#[test]
fn every_session_end_lands_in_its_column() {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let (mission, _) = f.mission("Work", 1);
    let ended = |how| SessionEvent::Ended {
        at: at(now - 10),
        how,
    };
    let live = [SessionEvent::Heartbeat { at: at(now - 5) }];
    // (what it is, the session, the column DEC-0060 gives it)
    let table = [
        (
            "running",
            f.session(mission, Role::Coder, "a", now - 60, &live),
            SessionColumn::Running,
        ),
        (
            "stale",
            f.session(mission, Role::Coder, "b", now - 7200, &[]),
            SessionColumn::Running,
        ),
        (
            "waiting",
            f.session(
                mission,
                Role::Coder,
                "c",
                now - 100,
                &[ended(Ending::Waiting)],
            ),
            SessionColumn::Waiting,
        ),
        (
            "exited 0",
            f.session(
                mission,
                Role::Coder,
                "d",
                now - 100,
                &[ended(Ending::Exited { code: 0 })],
            ),
            SessionColumn::Ended,
        ),
        (
            "exited 1",
            f.session(
                mission,
                Role::Coder,
                "e",
                now - 100,
                &[ended(Ending::Exited { code: 1 })],
            ),
            SessionColumn::Failed,
        ),
        (
            "timed out",
            f.session(
                mission,
                Role::Coder,
                "f",
                now - 100,
                &[ended(Ending::TimedOut)],
            ),
            SessionColumn::Failed,
        ),
        (
            "interrupted",
            f.session(
                mission,
                Role::Coder,
                "g",
                now - 100,
                &[ended(Ending::Interrupted)],
            ),
            SessionColumn::Failed,
        ),
        (
            "failed",
            f.session(
                mission,
                Role::Coder,
                "h",
                now - 100,
                &[ended(Ending::Failed)],
            ),
            SessionColumn::Failed,
        ),
        (
            "lost",
            f.session(
                mission,
                Role::Coder,
                "i",
                // Only a silent session can be lost.
                now - 7200,
                &[SessionEvent::Lost { at: at(now - 10) }],
            ),
            SessionColumn::Failed,
        ),
    ];
    let snapshot = read(&f.store, f.now).expect("reads");
    let columns = sessions(&snapshot, f.now);
    assert_eq!(columns.len(), SessionColumn::ALL.len());
    for (what, id, expected) in table {
        let found = columns
            .iter()
            .enumerate()
            .find_map(|(index, cards)| {
                cards
                    .iter()
                    .any(|card| card.id == id.to_string())
                    .then_some(index)
            })
            .unwrap_or_else(|| panic!("{what} is on no column"));
        assert_eq!(SessionColumn::ALL.get(found), Some(&expected), "{what}");
        let session = snapshot
            .sessions
            .iter()
            .find(|session| session.id == id)
            .expect("read");
        assert_eq!(session_column(session, f.now), expected, "{what}");
    }
    assert_eq!(columns.iter().map(Vec::len).sum::<usize>(), 9);
    // The Failed column says why: the end, in the words of the log.
    let failed: Vec<&str> = columns[3].iter().map(|card| card.line.as_str()).collect();
    for why in ["exit 1", "timed out", "interrupted", "failed", "lost"] {
        assert!(failed.contains(&why), "{why} in {failed:?}");
    }
}

#[test]
fn the_sidebar_and_home_count_what_status_and_the_overview_count() {
    let f = seeded();
    let snapshot = read(&f.store, f.now).expect("reads");
    let side = sidebar(&snapshot, Page::Home);
    let n = counts(&snapshot);
    // What "Running now" lists, the stale session of the fixture included.
    assert_eq!(side.running, running_now(&snapshot, snapshot.read_at).len());
    assert_eq!(side.queued, snapshot.queued.len());
    assert_eq!(n.running, side.running);
    assert_eq!(n.queued, side.queued);
    assert_eq!(n.need, count(&snapshot, Section::Waiting));
    // Done and abandoned are the one count of `status` told apart.
    assert_eq!(n.done + n.abandoned, count(&snapshot, Section::Done));
    let entries: Vec<(Page, Option<usize>)> = side
        .lines
        .iter()
        .filter_map(|line| match line {
            Line::Entry(entry) => Some((entry.page, entry.count)),
            Line::Blank | Line::Title(_) => None,
        })
        .collect();
    // The Inbox counts its records, each once (DEC-0083).
    let records: std::collections::BTreeSet<String> = inbox(&snapshot, snapshot.read_at)
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert_eq!(
        entries,
        [
            (Page::Home, None),
            (Page::Inbox, Some(records.len())),
            (Page::Deliveries, Some(snapshot.ledger.deliveries.len())),
            (Page::Decisions, Some(snapshot.ledger.decisions.len())),
            (Page::Tickets, Some(0)),
            (Page::Product, None),
            (Page::Missions, Some(snapshot.missions.len())),
            (Page::Checks, Some(0)),
            (Page::Sessions, Some(snapshot.sessions.len())),
            (Page::Drives, Some(snapshot.ledger.drives.len())),
            (Page::Settings, None),
            (Page::Preferences, None),
        ]
    );
}

#[test]
fn the_inbox_lists_what_status_lists_in_its_order() {
    let f = seeded();
    f.delivery("Typed notes", vec![]);
    let session = minifactory_model::SessionId::new(1);
    let free = f.ask_free(minifactory_model::MissionId::new(2), session, "Later?");
    let snapshot = read(&f.store, f.now).expect("reads");
    let rows = inbox(&snapshot, f.now);
    let status = f.here(crate::status::run).expect("status").text();
    let mut from = 0;
    for row in &rows {
        let at = status[from..].find(&row.id).unwrap_or_else(|| {
            panic!("{} is not listed by status after {from}:\n{status}", row.id)
        });
        from += at;
    }
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let free = free.to_string();
    assert!(ids.contains(&free.as_str()), "{free} in {ids:?}");
    // A question that blocks nothing is still a question to the human: it comes with the
    // questions, after those a mission is blocked on, and before every other kind
    // (DEC-0083).
    let free_at = ids.iter().position(|id| *id == free).expect("listed");
    assert!(
        ids[..free_at].iter().all(|id| id.starts_with("QST-")),
        "{ids:?}"
    );
    assert!(
        ids[free_at + 1..].iter().all(|id| !id.starts_with("QST-")),
        "{ids:?}"
    );
    assert_eq!(
        counts(&snapshot).need,
        count(&snapshot, Section::Waiting),
        "one count for the sidebar, Home and status"
    );
}

/// The three counts that must agree, and `status`'s own `running` line.
fn running_counts(f: &Fixture) -> (usize, usize, usize, usize, String) {
    let snapshot = read(&f.store, f.now).expect("reads");
    let status = f.here(crate::status::run).expect("status").text();
    let line = status
        .lines()
        .find(|line| line.starts_with("running "))
        .expect("a running line")
        .to_owned();
    (
        sidebar(&snapshot, Page::Home).running,
        counts(&snapshot).running,
        running_now(&snapshot, snapshot.read_at).len(),
        snapshot.running_count(),
        line,
    )
}

#[test]
fn a_running_steward_with_no_running_mission_counts_one_and_status_still_counts_none() {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    f.steward_session(now - 60, &[SessionEvent::Heartbeat { at: at(now - 5) }]);
    let (side, home, rows, missions, status) = running_counts(&f);
    assert_eq!((side, home, rows), (1, 1, 1));
    // The mission-placed count keeps its meaning for `status` and `view --all`.
    assert_eq!(missions, 0);
    assert_eq!(status, "running 0");
}

#[test]
fn two_live_sessions_on_one_mission_and_a_stale_one_each_count_once_as_a_row() {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let live = [SessionEvent::Heartbeat { at: at(now - 5) }];
    let (working, milestones) = f.mission("Two sessions", 1);
    f.declare(
        working,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    f.session(working, Role::Coder, "laptop", now - 60, &live);
    f.session(working, Role::Reviewer, "desk", now - 50, &live);
    let (side, home, rows, missions, status) = running_counts(&f);
    assert_eq!((side, home, rows), (2, 2, 2));
    assert_eq!(missions, 1);
    assert_eq!(status, "running 1");

    // A stale session is a row of "Running now" too, and counts as one.
    let (silent, milestones) = f.mission("Silent", 1);
    f.to_review(silent, &milestones);
    f.session(silent, Role::Reviewer, "desk", now - 5000, &[]);
    let (side, home, rows, missions, status) = running_counts(&f);
    assert_eq!((side, home, rows), (3, 3, 3));
    assert_eq!(missions, 2);
    assert_eq!(status, "running 2");
}

#[test]
fn done_and_abandoned_missions_under_done_are_counted_apart_and_add_up_to_status() {
    let f = Fixture::empty();
    let merged = f.done_mission("Merged");
    f.merge_branch(merged);
    let (dropped, _) = f.mission("Dropped", 1);
    f.declare(dropped, vec![Declaration::Abandon]);
    let (another, _) = f.mission("Dropped too", 1);
    f.declare(another, vec![Declaration::Abandon]);
    let snapshot = read(&f.store, f.now).expect("reads");
    let n = counts(&snapshot);
    assert_eq!((n.done, n.abandoned), (1, 2));
    assert_eq!(count(&snapshot, Section::Done), 3);
    let status = f.here(crate::status::run).expect("status").text();
    assert!(status.lines().any(|line| line == "done 3"), "{status}");
}

// MIS-0120 milestone 4: the corner names the phase, the card says the merge round.

#[test]
fn a_card_with_a_live_session_has_its_phase_and_its_span_in_the_corner() {
    let f = seeded();
    let snapshot = read(&f.store, f.now).expect("reads");
    let cards: Vec<_> = missions(&snapshot, f.now).into_iter().flatten().collect();
    let card = |id: &str| cards.iter().find(|card| card.id == id).expect(id);
    // MIS-0001 runs a coder for two minutes; MIS-0002's reviewer is stale since two hours.
    assert_eq!(card("MIS-0001").corner, "coder 2m00s");
    assert_eq!(card("MIS-0002").corner, "reviewer 2h00m");
    // With no live session the corner keeps its facts: the merge head, the queue.
    assert_eq!(card("MIS-0004").corner, card_head(&snapshot, "MIS-0004"));
    assert!(!card("MIS-0004").corner.is_empty());
    assert!(
        card("MIS-0006").corner.starts_with("queued "),
        "{:?}",
        card("MIS-0006")
    );
    assert_eq!(card("MIS-0005").corner, "");
}

/// The head of a merge as the snapshot records it.
fn card_head(snapshot: &super::model::Snapshot, id: &str) -> String {
    snapshot
        .done
        .iter()
        .find(|finished| finished.snapshot.mission.id.to_string() == id)
        .map(|finished| finished.head.clone())
        .expect("a finished mission")
}

/// `acting()` and a done mission whose merge conflicted: its first merge round is open.
pub(super) fn with_a_merge_round() -> Fixture {
    let f = acting();
    let done = f.done_mission("Conflicted");
    let fix = f
        .store
        .allocate::<minifactory_model::FixId>(crate::drive::role_of(crate::actor::Actor::Human))
        .expect("id");
    f.declare(
        done,
        vec![Declaration::Conflict {
            base: "abc1234".to_owned(),
            paths: vec!["src/lib.rs".to_owned()],
            fix,
            title: "Merge main into the branch".to_owned(),
            body: "body\n".to_owned(),
        }],
    );
    f
}

#[test]
fn a_card_carries_the_merge_rounds_of_its_mission_and_none_without() {
    let f = with_a_merge_round();
    let snapshot = read(&f.store, f.now).expect("reads");
    let cards: Vec<_> = missions(&snapshot, f.now).into_iter().flatten().collect();
    let conflicted = cards
        .iter()
        .find(|card| card.title == "Conflicted")
        .expect("a card");
    assert_eq!(conflicted.merge_rounds, 1);
    for card in cards.iter().filter(|card| card.title != "Conflicted") {
        assert_eq!(card.merge_rounds, 0, "{}", card.id);
    }
}
