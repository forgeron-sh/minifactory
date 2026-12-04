//! MIS-0103 milestone 1: the filters and the default views, on a seeded snapshot. DEC-0061's
//! two tables are written out here, apart from the code's own.

use std::collections::BTreeSet;

use minifactory_model::{Ending, MissionId, Role, SessionEnd, SessionEvent, Timestamp};

use super::ledger_tests::{graded_notes, ledger};
use super::model::{Snapshot, read};
use super::pages::{missions, sessions};
use super::tests::Fixture;
use super::views::{
    Field, Filter, View, ViewPage, defaults, filter_decisions, filter_drives, filter_initiatives,
    filter_missions, filter_notes, filter_questions, filter_sessions,
};
use crate::view::ledger::{decisions, drives, initiatives, notes, questions};

/// DEC-0061's second table: the default views of each page, in order.
const DEFAULT_NAMES: [(ViewPage, &[&str]); 7] = [
    (ViewPage::Initiatives, &["All", "Active", "Planned", "Done"]),
    (
        ViewPage::Missions,
        &["All", "Active", "Backlog", "Needs you", "Done"],
    ),
    (
        ViewPage::Sessions,
        &["All", "Running", "Waiting", "Ended", "Failed"],
    ),
    (ViewPage::Drives, &["All", "Active", "Shared", "Cleaned"]),
    (ViewPage::Notes, &["All", "Open", "Fixed"]),
    (
        ViewPage::Decisions,
        &["All", "Accepted", "Pending", "Expired", "Rejected"],
    ),
    (ViewPage::Questions, &["All", "Open", "Answered"]),
];

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

/// The ledger fixture, and sessions that wait, fail and exit with a code.
fn world() -> (Fixture, Snapshot) {
    let f = ledger();
    let now = f.now.as_unix_seconds();
    let mission: MissionId = "MIS-0001".parse().expect("id");
    let ended = |how| SessionEvent::Ended {
        at: at(now - 10),
        how,
    };
    f.session(
        mission,
        Role::Coder,
        "a",
        now - 100,
        &[ended(Ending::Waiting)],
    );
    f.session(
        mission,
        Role::Author,
        "b",
        now - 100,
        &[ended(Ending::Failed)],
    );
    f.session(
        mission,
        Role::Reviewer,
        "c",
        now - 100,
        &[ended(Ending::Exited { code: 3 })],
    );
    let snapshot = read(&f.store, f.now).expect("reads");
    (f, snapshot)
}

fn view_of(page: ViewPage, name: &str) -> View {
    defaults(page)
        .into_iter()
        .find(|view| view.name == name)
        .unwrap_or_else(|| panic!("{page:?} has no view {name}"))
}

#[test]
fn each_page_has_the_default_views_of_dec_0061_in_order_and_none_is_the_humans() {
    for (page, names) in DEFAULT_NAMES {
        let views = defaults(page);
        let found: Vec<&str> = views.iter().map(|view| view.name.as_str()).collect();
        assert_eq!(found, names, "{page:?}");
        assert!(views.iter().all(|view| !view.own), "{page:?}");
        // "All" sets nothing, and only Missions has the fixed rule "Needs you".
        assert_eq!(views[0].filter, Filter::default(), "{page:?}");
        for view in &views {
            assert_eq!(
                view.needs_you,
                page == ViewPage::Missions && view.name == "Needs you",
                "{page:?} {}",
                view.name
            );
        }
    }
    assert_eq!(DEFAULT_NAMES.len(), ViewPage::ALL.len());
}

#[test]
fn each_page_has_the_fields_and_values_of_dec_0061() {
    type Fields = &'static [(&'static str, &'static [&'static str])];
    let table: [(ViewPage, Fields); 7] = [
        (
            ViewPage::Initiatives,
            &[("state", &["draft", "active", "done", "abandoned"])],
        ),
        (
            ViewPage::Missions,
            &[
                (
                    "state",
                    &[
                        "draft",
                        "ready",
                        "running",
                        "review",
                        "done",
                        "problem",
                        "held",
                        "abandoned",
                    ],
                ),
                ("difficulty", &["low", "medium", "high"]),
            ],
        ),
        (
            ViewPage::Sessions,
            &[
                ("state", &["running", "waiting", "ended", "failed"]),
                ("role", &["author", "coder", "reviewer", "fixer", "steward"]),
            ],
        ),
        (
            ViewPage::Drives,
            &[
                ("scope", &["project", "initiative", "mission", "session"]),
                ("state", &["active", "cleaned"]),
            ],
        ),
        (
            ViewPage::Notes,
            &[
                ("type", &["note", "defect", "debt", "risk", "trap", "alert"]),
                (
                    "status",
                    &[
                        "open",
                        "active",
                        "raised",
                        "acknowledged",
                        "fixed",
                        "mitigated",
                        "accepted",
                        "archived",
                        "obsolete",
                        "closed",
                    ],
                ),
                ("scope", &["project", "initiative", "mission"]),
                ("level", &["warning", "critical"]),
                ("severity", &["critical", "high", "medium", "low"]),
                ("priority", &["urgent", "high", "medium", "low"]),
            ],
        ),
        (
            ViewPage::Decisions,
            &[("state", &["proposed", "accepted", "superseded", "rejected"])],
        ),
        (
            ViewPage::Questions,
            &[
                ("state", &["open", "answered"]),
                ("blocking", &["yes", "no"]),
                (
                    "asked_by",
                    &["author", "coder", "reviewer", "fixer", "steward", "human"],
                ),
            ],
        ),
    ];
    for (page, expected) in table {
        let found: Vec<(&str, &[&str])> = page
            .fields()
            .iter()
            .map(|(field, values)| (field.key(), *values))
            .collect();
        assert_eq!(found, expected, "{page:?}");
    }
}

#[test]
fn the_default_views_of_missions_keep_the_missions_of_their_states() {
    let (f, snapshot) = world();
    let all = || missions(&snapshot, f.now);
    let ids_of = |name: &str| -> BTreeSet<String> {
        filter_missions(all(), &view_of(ViewPage::Missions, name), &snapshot)
            .into_iter()
            .flatten()
            .map(|card| card.id)
            .collect()
    };
    let by_state = |states: &[&str]| -> BTreeSet<String> {
        snapshot
            .missions
            .iter()
            .filter(|(_, mission)| states.contains(&mission.state.as_str()))
            .map(|(id, _)| id.clone())
            .collect()
    };
    assert_eq!(ids_of("All"), snapshot.missions.keys().cloned().collect());
    assert_eq!(ids_of("Active"), by_state(&["running", "review"]));
    assert_eq!(ids_of("Backlog"), by_state(&["draft", "ready"]));
    assert_eq!(ids_of("Done"), by_state(&["done"]));
    // The fixture has missions in these states, so no view above is empty by accident.
    for name in ["Active", "Backlog", "Done"] {
        assert!(!ids_of(name).is_empty(), "{name}");
    }
    // "Needs you" is the missions `status` lists as waiting on the human: those of the
    // items it lists, an open blocking question's, and the ones whose agent ended mid-way.
    let mut needs: BTreeSet<String> = snapshot
        .waiting
        .iter()
        .filter_map(|item| {
            item.mission
                .filter(|_| !item.non_blocking)
                .map(|mission| mission.to_string())
                .or_else(|| item.row.id.starts_with("MIS-").then(|| item.row.id.clone()))
        })
        .collect();
    needs.extend(
        snapshot
            .orphans
            .iter()
            .map(|mission| mission.mission.id.to_string()),
    );
    assert_eq!(ids_of("Needs you"), needs);
    assert!(needs.contains("MIS-0003"), "the held mission: {needs:?}");
    assert!(needs.contains("MIS-0005"), "the draft: {needs:?}");
    assert!(!needs.contains("MIS-0002"), "in review: {needs:?}");
}

#[test]
fn a_board_keeps_a_view_in_its_columns_not_only_in_the_list() {
    let (f, snapshot) = world();
    let all = missions(&snapshot, f.now);
    let backlog = filter_missions(
        all.clone(),
        &view_of(ViewPage::Missions, "Backlog"),
        &snapshot,
    );
    // Same five columns; Draft and Ready hold their own cards, the others none.
    assert_eq!(backlog.len(), all.len());
    for (index, (kept, before)) in backlog.iter().zip(&all).enumerate() {
        match index {
            0 | 1 => assert_eq!(kept, before, "column {index}"),
            _ => assert!(kept.is_empty(), "column {index}: {kept:?}"),
        }
    }
    assert!(!backlog[0].is_empty() && !backlog[1].is_empty());
    // A column keeps the order it had.
    let done = filter_missions(all, &view_of(ViewPage::Missions, "Done"), &snapshot);
    assert!(done[..4].iter().all(Vec::is_empty));
    assert!(done[4].iter().all(|card| card.state.as_str() == "done"));
}

#[test]
fn the_default_views_of_sessions_keep_one_state_each_and_the_board_keeps_its_columns() {
    let (f, snapshot) = world();
    let all = sessions(&snapshot, f.now);
    let ids_of = |name: &str| -> Vec<Vec<String>> {
        filter_sessions(all.clone(), &view_of(ViewPage::Sessions, name))
            .into_iter()
            .map(|cards| cards.into_iter().map(|card| card.id).collect())
            .collect()
    };
    let ids = |view: &str| -> BTreeSet<String> { ids_of(view).into_iter().flatten().collect() };
    // The state of each session, from how it ended: live, waiting, exited 0, or the rest.
    let by_state = |word: &str| -> BTreeSet<String> {
        snapshot
            .sessions
            .iter()
            .filter(|session| {
                let state = match session.end {
                    None => "running",
                    Some(SessionEnd::Ended {
                        how: Ending::Waiting,
                        ..
                    }) => "waiting",
                    Some(SessionEnd::Ended {
                        how: Ending::Exited { code: 0 },
                        ..
                    }) => "ended",
                    Some(_) => "failed",
                };
                state == word
            })
            .map(|session| session.id.to_string())
            .collect()
    };
    assert_eq!(ids("All").len(), snapshot.sessions.len());
    for (name, word) in [
        ("Running", "running"),
        ("Waiting", "waiting"),
        ("Ended", "ended"),
        ("Failed", "failed"),
    ] {
        assert_eq!(ids(name), by_state(word), "{name}");
        assert!(!ids(name).is_empty(), "{name}");
    }
    // The board keeps its four columns, a session in its own.
    let waiting = ids_of("Waiting");
    assert_eq!(waiting.len(), 4);
    assert!(waiting[0].is_empty() && waiting[2].is_empty() && waiting[3].is_empty());
    assert_eq!(waiting[1].len(), by_state("waiting").len());
}

#[test]
fn the_default_views_of_the_five_ledger_pages_keep_what_they_name() {
    let (f, snapshot) = world();
    let kept = |ids: Vec<String>| -> BTreeSet<String> { ids.into_iter().collect() };

    let rows = || initiatives(&snapshot);
    let by_status = |status: &str| -> BTreeSet<String> {
        rows()
            .into_iter()
            .filter(|row| row.status.as_str() == status)
            .map(|row| row.id)
            .collect()
    };
    for (name, status) in [("Active", "active"), ("Planned", "draft"), ("Done", "done")] {
        let view = view_of(ViewPage::Initiatives, name);
        let found = kept(
            filter_initiatives(rows(), &view)
                .into_iter()
                .map(|r| r.id)
                .collect(),
        );
        assert_eq!(found, by_status(status), "{name}");
        assert_eq!(found.len(), 1, "{name}");
    }
    let all = view_of(ViewPage::Initiatives, "All");
    assert_eq!(filter_initiatives(rows(), &all).len(), rows().len());

    let drive_rows = || drives(&snapshot, f.now);
    let view = |name: &str| view_of(ViewPage::Drives, name);
    let ids = |rows: Vec<super::ledger::DriveRow>| kept(rows.into_iter().map(|r| r.id).collect());
    assert_eq!(filter_drives(drive_rows(), &view("All")).len(), 7);
    assert_eq!(
        ids(filter_drives(drive_rows(), &view("Active"))),
        kept(
            drive_rows()
                .into_iter()
                .filter(|r| r.state == "active")
                .map(|r| r.id)
                .collect()
        )
    );
    assert_eq!(
        ids(filter_drives(drive_rows(), &view("Cleaned"))),
        kept(
            drive_rows()
                .into_iter()
                .filter(|r| r.state == "cleaned")
                .map(|r| r.id)
                .collect()
        )
    );
    // Shared is the scope `project` (DEC-0047): one drive in the fixture.
    let shared = filter_drives(drive_rows(), &view("Shared"));
    assert_eq!(shared.len(), 1);
    assert!(shared.iter().all(|row| row.scope == "project"));

    let note_rows = || notes(&snapshot, f.now);
    let view = |name: &str| view_of(ViewPage::Notes, name);
    assert_eq!(
        filter_notes(note_rows(), &view("All")).len(),
        note_rows().len()
    );
    let open = filter_notes(note_rows(), &view("Open"));
    assert!(!open.is_empty());
    assert!(
        open.iter()
            .all(|row| ["open", "active", "raised", "acknowledged"].contains(&row.status)),
        "{open:?}"
    );
    assert_eq!(
        open.len(),
        note_rows()
            .iter()
            .filter(|row| ["open", "active", "raised", "acknowledged"].contains(&row.status))
            .count()
    );
    let fixed = filter_notes(note_rows(), &view("Fixed"));
    assert_eq!(
        fixed.len(),
        note_rows()
            .iter()
            .filter(|row| row.status == "fixed")
            .count()
    );
    assert!(fixed.iter().all(|row| row.status == "fixed"));

    let view = |name: &str| view_of(ViewPage::Decisions, name);
    let by_status = |status: &str| -> BTreeSet<String> {
        snapshot
            .ledger
            .decisions
            .iter()
            .filter(|decision| decision.status.as_str() == status)
            .map(|decision| decision.id.to_string())
            .collect()
    };
    let ids = |name: &str| -> BTreeSet<String> {
        kept(
            filter_decisions(decisions(&snapshot), &view(name))
                .into_iter()
                .map(|row| row.id)
                .collect(),
        )
    };
    assert_eq!(
        filter_decisions(decisions(&snapshot), &view("All")).len(),
        5
    );
    for (name, status) in [
        ("Accepted", "accepted"),
        ("Pending", "proposed"),
        ("Expired", "superseded"),
        ("Rejected", "rejected"),
    ] {
        assert_eq!(ids(name), by_status(status), "{name}");
        assert!(!ids(name).is_empty(), "{name}");
    }

    let view = |name: &str| view_of(ViewPage::Questions, name);
    let q_rows = || questions(&snapshot, f.now);
    assert_eq!(
        filter_questions(q_rows(), &view("All")).len(),
        q_rows().len()
    );
    let open = filter_questions(q_rows(), &view("Open"));
    let answered = filter_questions(q_rows(), &view("Answered"));
    assert_eq!(
        (open.len(), answered.len()),
        (
            q_rows().iter().filter(|row| row.open).count(),
            q_rows().iter().filter(|row| !row.open).count()
        )
    );
    assert!(!open.is_empty() && !answered.is_empty());
    assert!(open.iter().all(|row| row.open));
    assert!(answered.iter().all(|row| !row.open));
}

#[test]
fn a_row_is_kept_when_every_field_with_a_set_has_its_value_in_it() {
    let (f, snapshot) = world();
    let all = || missions(&snapshot, f.now);
    let cards = |filter: Filter| -> Vec<(String, String, String)> {
        filter_missions(all(), &View::own("mine", filter), &snapshot)
            .into_iter()
            .flatten()
            .map(|card| (card.id, card.state.as_str().to_owned(), card.difficulty))
            .collect()
    };
    let everything = cards(Filter::default());
    assert_eq!(everything.len(), snapshot.missions.len());
    // One field: the states in the set, whatever the other fields hold.
    let states = cards(Filter::of(&[(Field::State, &["draft", "held"])]));
    let wanted = snapshot
        .missions
        .values()
        .filter(|mission| matches!(mission.state.as_str(), "draft" | "held"))
        .count();
    assert!(wanted >= 2);
    assert_eq!(states.len(), wanted, "{states:?}");
    // Two fields: both must hold. The fixture's missions have no difficulty, so a
    // difficulty that none has leaves nothing, though the state alone would keep some.
    let both = cards(Filter::of(&[
        (Field::State, &["draft", "held"]),
        (Field::Difficulty, &["low"]),
    ]));
    assert!(both.is_empty(), "{both:?}");
    // An empty set sets nothing.
    assert_eq!(cards(Filter::of(&[(Field::State, &[])])), everything);
}

#[test]
fn a_row_with_no_value_for_a_field_with_a_set_is_dropped() {
    let (f, snapshot) = world();
    // Missions of the fixture have a difficulty only when they declared one.
    let difficulty = View::own(
        "difficulty",
        Filter::of(&[(Field::Difficulty, &["low", "medium", "high"])]),
    );
    let kept = filter_missions(missions(&snapshot, f.now), &difficulty, &snapshot);
    assert!(
        kept.iter()
            .flatten()
            .all(|card| ["low", "medium", "high"].contains(&card.difficulty.as_str())),
        "{kept:?}"
    );
}

#[test]
fn the_questions_and_notes_filters_read_who_asked_whether_it_blocks_and_the_scope() {
    let (f, snapshot) = world();
    let rows = || questions(&snapshot, f.now);
    // Every question of the fixture is asked by a coder, and some do not block.
    let by = |who: &'static str| {
        filter_questions(
            rows(),
            &View::own("by", Filter::of(&[(Field::AskedBy, &[who])])),
        )
        .len()
    };
    assert_eq!(
        (by("coder"), by("reviewer"), by("human")),
        (rows().len(), 0, 0)
    );
    let blocking = |value: &'static str| {
        filter_questions(
            rows(),
            &View::own("b", Filter::of(&[(Field::Blocking, &[value])])),
        )
        .len()
    };
    let (yes, no) = (blocking("yes"), blocking("no"));
    assert_eq!(yes + no, rows().len());
    assert_eq!(yes, rows().iter().filter(|row| row.blocking).count());
    assert!(yes > 0 && no > 0);
    let scoped = |scope: &'static str| {
        filter_notes(
            notes(&snapshot, f.now),
            &View::own("s", Filter::of(&[(Field::Scope, &[scope])])),
        )
        .len()
    };
    // Every note of the fixture is the project's.
    assert_eq!(scoped("project"), notes(&snapshot, f.now).len());
    assert_eq!((scoped("mission"), scoped("initiative")), (0, 0));
    let typed = |word: &'static str| {
        filter_notes(
            notes(&snapshot, f.now),
            &View::own("t", Filter::of(&[(Field::Type, &[word])])),
        )
        .len()
    };
    assert_eq!(typed("defect"), 2);
    assert_eq!(typed("alert"), 3);
}

/// The titles of the notes `filter` keeps, over the notes of `graded_notes`.
fn kept_by(filter: Filter) -> BTreeSet<String> {
    let f = graded_notes();
    let snapshot = read(&f.store, f.now).expect("reads");
    filter_notes(notes(&snapshot, f.now), &View::own("test", filter))
        .into_iter()
        .map(|row| row.title)
        .collect()
}

fn titles(words: &[&str]) -> BTreeSet<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn a_view_on_level_keeps_the_alerts_of_that_level_and_drops_every_other_type() {
    assert_eq!(
        kept_by(Filter::of(&[(Field::Level, &["critical"])])),
        titles(&["critical alert"])
    );
    assert_eq!(
        kept_by(Filter::of(&[(Field::Level, &["warning", "critical"])])),
        titles(&["critical alert", "warning alert"])
    );
}

#[test]
fn a_view_on_severity_keeps_the_defects_and_risks_of_that_severity_and_drops_the_debts() {
    assert_eq!(
        kept_by(Filter::of(&[(Field::Severity, &["high"])])),
        titles(&["high defect", "high risk"])
    );
    // A defect whose severity is none is dropped by any set on the field.
    assert_eq!(
        kept_by(Filter::of(&[(
            Field::Severity,
            &["critical", "high", "medium", "low"]
        )])),
        titles(&["high defect", "high risk", "low risk"])
    );
}

#[test]
fn a_view_on_priority_keeps_the_debts_of_that_priority_and_drops_a_debt_with_none() {
    assert_eq!(
        kept_by(Filter::of(&[(Field::Priority, &["urgent"])])),
        titles(&["urgent debt"])
    );
    assert_eq!(
        kept_by(Filter::of(&[(
            Field::Priority,
            &["urgent", "high", "medium", "low"]
        )])),
        titles(&["urgent debt", "medium debt"])
    );
}

#[test]
fn the_new_fields_combine_with_the_type_by_intersection() {
    assert_eq!(
        kept_by(Filter::of(&[
            (Field::Type, &["risk"]),
            (Field::Severity, &["high"])
        ])),
        titles(&["high risk"])
    );
}
