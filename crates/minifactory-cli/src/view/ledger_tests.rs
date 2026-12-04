//! MIS-0101 milestone 1: the models of the five ledger pages and the sidebar's counts, on
//! a store that holds one record of every state of each kind.

use std::num::NonZeroU32;

use minifactory_model::debt::{Debt, DebtStatus};
use minifactory_model::defect::{Defect, DefectStatus};
use minifactory_model::note::{NoteAuthor, NoteBase, NoteScope};
use minifactory_model::{DebtId, DefectId};
use minifactory_model::{
    Decision, DecisionEvent, DecisionId, DecisionStatus, Declaration, Drive, DriveId, Ending,
    InitiativeEvent, InitiativeId, InitiativeStatus, Layout, Milestone, MilestoneId, Mission,
    MissionId, MissionSnapshot, Role, Scope, SessionEvent, SessionId, Timestamp,
};
use minifactory_store::Record;

use super::act::Act;
use super::icons::IconSet;
use super::ledger::{decisions, drives, initiatives, notes, questions};
use super::model::{Snapshot, read};
use super::pages::{Page, sidebar};
use super::tests::{Fixture, seeded};
use crate::actor::Actor;
use crate::cli::{NoteType, NoteWrite};

fn human() -> Role {
    crate::drive::role_of(Actor::Human)
}

/// A mission with one milestone that belongs to `initiative` and owns `drive`, finished.
fn finished_mission(f: &Fixture, initiative: Option<InitiativeId>, drive: Option<DriveId>) {
    mission_with(f, initiative, drive, true);
}

/// A mission of `initiative`, finished when `done`, else a draft.
fn mission_in(f: &Fixture, initiative: InitiativeId, done: bool) {
    mission_with(f, Some(initiative), None, done);
}

fn mission_with(f: &Fixture, initiative: Option<InitiativeId>, drive: Option<DriveId>, done: bool) {
    let id = f.store.allocate::<MissionId>(human()).expect("id");
    let milestone = f.store.allocate::<MilestoneId>(human()).expect("id");
    let mut definition = Mission::new(id, "A mission").with_body("## Objective\n\nShow it.\n");
    definition.milestones = vec![milestone];
    definition.initiative = initiative;
    definition.drives = drive.into_iter().collect();
    f.store
        .append::<MissionSnapshot>(id, None, &Record::Created(definition), human())
        .expect("mission");
    let position = NonZeroU32::new(1).expect("one");
    f.store
        .append::<minifactory_model::MilestoneSnapshot>(
            milestone,
            None,
            &Record::Created(
                Milestone::new(milestone, id, position, "a milestone")
                    .with_body("## Objective\n\nDo it.\n"),
            ),
            human(),
        )
        .expect("milestone");
    if done {
        f.to_review(id, &[milestone]);
        f.declare(id, vec![Declaration::Valid]);
    }
}

fn decision(f: &Fixture, title: &str, events: &[fn(DecisionId) -> DecisionEvent]) -> DecisionId {
    let id = f.store.allocate::<DecisionId>(human()).expect("id");
    let mut head = f
        .store
        .append::<Decision>(
            id,
            None,
            &Record::Created(Decision::new(id, title)),
            human(),
        )
        .expect("decision");
    for event in events {
        head = f
            .store
            .append::<Decision>(id, Some(head), &Record::Event(event(id)), human())
            .expect("event");
    }
    id
}

/// A drive of `scope`, saved once when `saved`, cleaned when `cleaned`.
fn drive(f: &Fixture, name: &str, scope: Scope, saved: bool, cleaned: bool) -> DriveId {
    // The initiative of a cleaned drive is a finished one, as cleaning requires.
    let initiative = InitiativeId::new(if cleaned { 3 } else { 2 });
    let id = f.store.allocate::<DriveId>(human()).expect("id");
    // A cleaned session drive belongs to a session of the finished MIS-0004.
    let session = if cleaned {
        f.session(
            "MIS-0004".parse().expect("id"),
            Role::Coder,
            "host",
            f.now.as_unix_seconds() - 100,
            &[SessionEvent::Ended {
                at: Timestamp::from_unix_seconds(f.now.as_unix_seconds() - 50),
                how: Ending::Exited { code: 0 },
            }],
        )
    } else {
        "SES-0001".parse::<SessionId>().expect("id")
    };
    let mut drive = match scope {
        Scope::Project | Scope::Mission => Drive::new(id, name, scope, Layout::Free),
        Scope::Initiative => Drive::for_initiative(id, initiative),
        Scope::Session => Drive::for_session(id, name, session, Role::Coder),
    };
    if !drive.writers.contains(&Role::Coder) {
        drive.writers.push(Role::Coder);
    }
    f.store
        .append::<Drive>(id, None, &Record::Created(drive), human())
        .expect("drive");
    if saved {
        let folder = tempfile::tempdir().expect("folder");
        std::fs::write(folder.path().join("notes.md"), "a note\n").expect("file");
        f.store
            .save_drive(id, folder.path(), Role::Coder, None, "first save")
            .expect("saved");
    }
    if cleaned && scope == Scope::Mission {
        // A mission drive is cleaned only once a mission that owns it is finished.
        finished_mission(f, None, Some(id));
    }
    if cleaned {
        f.store
            .clean_drive(id, f.now, None, human())
            .expect("cleaned");
    }
    id
}

fn note(f: &Fixture, kind: NoteType, title: &str) -> String {
    let args = NoteWrite {
        kind,
        title: title.to_owned(),
        body: None,
        scope: "project".to_owned(),
        links: if kind == NoteType::Alert {
            vec!["MIS-0001".to_owned()]
        } else {
            Vec::new()
        },
        priority: (kind == NoteType::Debt).then(|| "medium".to_owned()),
        effort: matches!(kind, NoteType::Debt | NoteType::Defect).then(|| "S".to_owned()),
        severity: matches!(kind, NoteType::Defect | NoteType::Risk).then(|| "high".to_owned()),
        evidence: (kind == NoteType::Defect).then(|| "reproduced".to_owned()),
        actor: matches!(kind, NoteType::Defect | NoteType::Risk).then(|| "normal use".to_owned()),
        level: (kind == NoteType::Alert).then(|| "warning".to_owned()),
    };
    let output = f
        .here(|| crate::note::write(&args))
        .unwrap_or_else(|err| panic!("{title}: {err:#}"));
    output
        .text()
        .split_whitespace()
        .nth(1)
        .expect("an identifier")
        .to_owned()
}

/// A note of `kind` whose grade is `grade`: the level of an alert, the severity of a defect
/// or a risk, the priority of a debt. None leaves the property unset.
pub(super) fn graded(f: &Fixture, kind: NoteType, title: &str, grade: Option<&str>) -> String {
    // The command always asks for the grade; a note without one is what `note import`
    // writes, so it is written to the store the way the import does.
    if grade.is_none() && matches!(kind, NoteType::Debt | NoteType::Defect) {
        return unset_grade(f, kind, title);
    }
    let args = NoteWrite {
        kind,
        title: title.to_owned(),
        body: None,
        scope: "project".to_owned(),
        links: if kind == NoteType::Alert {
            vec!["MIS-0001".to_owned()]
        } else {
            Vec::new()
        },
        priority: grade.filter(|_| kind == NoteType::Debt).map(str::to_owned),
        effort: matches!(kind, NoteType::Debt | NoteType::Defect).then(|| "S".to_owned()),
        severity: grade
            .filter(|_| matches!(kind, NoteType::Defect | NoteType::Risk))
            .map(str::to_owned),
        evidence: (kind == NoteType::Defect).then(|| "reproduced".to_owned()),
        actor: matches!(kind, NoteType::Defect | NoteType::Risk).then(|| "normal use".to_owned()),
        level: grade.filter(|_| kind == NoteType::Alert).map(str::to_owned),
    };
    let output = f
        .here(|| crate::note::write(&args))
        .unwrap_or_else(|err| panic!("{title}: {err:#}"));
    output
        .text()
        .split_whitespace()
        .nth(1)
        .expect("an identifier")
        .to_owned()
}

/// A debt or a defect whose priority or severity is not stored.
fn unset_grade(f: &Fixture, kind: NoteType, title: &str) -> String {
    let author = NoteAuthor {
        role: human(),
        session: None,
    };
    let base = || {
        NoteBase::new(
            title,
            "",
            NoteScope::Project,
            author,
            None,
            Vec::new(),
            f.now,
        )
        .expect("a base")
    };
    if kind == NoteType::Debt {
        let id = f.store.allocate::<DebtId>(human()).expect("id");
        let debt = Debt {
            id,
            base: base(),
            status: DebtStatus::Open,
            priority: None,
            effort: None,
            claims: Vec::new(),
            record: None,
        };
        f.store
            .append::<Debt>(id, None, &Record::Created(debt), human())
            .expect("written");
        id.to_string()
    } else {
        let id = f.store.allocate::<DefectId>(human()).expect("id");
        let defect = Defect {
            id,
            base: base(),
            status: DefectStatus::Open,
            severity: None,
            effort: None,
            evidence: None,
            actor: None,
            claims: Vec::new(),
            record: None,
        };
        f.store
            .append::<Defect>(id, None, &Record::Created(defect), human())
            .expect("written");
        id.to_string()
    }
}

/// Notes with every grade a row can show, and notes that have none: the titles say what
/// each is.
pub(super) fn graded_notes() -> Fixture {
    let f = seeded();
    for (kind, title, grade) in [
        (NoteType::Alert, "critical alert", Some("critical")),
        (NoteType::Alert, "warning alert", Some("warning")),
        (NoteType::Defect, "high defect", Some("high")),
        (NoteType::Defect, "ungraded defect", None),
        (NoteType::Risk, "high risk", Some("high")),
        (NoteType::Risk, "low risk", Some("low")),
        (NoteType::Debt, "urgent debt", Some("urgent")),
        (NoteType::Debt, "medium debt", Some("medium")),
        (NoteType::Debt, "unprioritised debt", None),
        (NoteType::Note, "plain note", None),
        (NoteType::Trap, "a trap", None),
    ] {
        graded(&f, kind, title, grade);
    }
    f
}

/// The ledger of every kind: four initiatives (one of each status), seven drives, thirteen
/// notes, five decisions and four questions. See the tests for the order.
pub(super) fn ledger() -> Fixture {
    let f = seeded();
    let draft = f.initiative("Draft initiative", vec![]);
    let active = f.initiative(
        "Active initiative",
        vec![InitiativeEvent::Activated {
            initiative: InitiativeId::new(2),
        }],
    );
    f.initiative(
        "Done initiative",
        vec![
            InitiativeEvent::Activated {
                initiative: InitiativeId::new(3),
            },
            InitiativeEvent::Done {
                initiative: InitiativeId::new(3),
            },
        ],
    );
    f.initiative(
        "Dropped initiative",
        vec![InitiativeEvent::Abandoned {
            initiative: InitiativeId::new(4),
        }],
    );
    for done in [true, true, false, false] {
        mission_in(&f, active, done);
    }
    mission_in(&f, draft, false);

    decision(&f, "Proposed one", &[]);
    decision(
        &f,
        "Accepted one",
        &[|d| DecisionEvent::Accepted { decision: d }],
    );
    decision(
        &f,
        "Rejected one",
        &[|d| DecisionEvent::Rejected { decision: d }],
    );
    let older = decision(
        &f,
        "Superseded one",
        &[|d| DecisionEvent::Accepted { decision: d }],
    );
    let newer = decision(
        &f,
        "Replacement",
        &[|d| DecisionEvent::Accepted { decision: d }],
    );
    // Superseded by the newer one, appended after both exist.
    let entry = f
        .store
        .read::<Decision>(older)
        .expect("reads")
        .expect("exists");
    f.store
        .append::<Decision>(
            older,
            Some(entry.head),
            &Record::Event(DecisionEvent::Superseded {
                decision: older,
                by: newer,
            }),
            human(),
        )
        .expect("superseded");

    for (scope, name) in [
        (Scope::Project, "project drive"),
        (Scope::Initiative, "initiative drive"),
        (Scope::Mission, "mission drive"),
        (Scope::Session, "session drive"),
    ] {
        // The session drive is never saved: its row says so. A project drive is permanent
        // (DEC-0047) and is never cleaned.
        drive(&f, name, scope, scope != Scope::Session, false);
        if scope != Scope::Project {
            drive(&f, &format!("old {name}"), scope, false, true);
        }
    }

    let mission: MissionId = "MIS-0001".parse().expect("id");
    let session: SessionId = "SES-0001".parse().expect("id");
    let open = f.ask(mission, session, "Which grammar?\nA body line.");
    let answered = f.ask(mission, session, "Which format?");
    let free = f.ask_free(mission, session, "Rename it?");
    let free_answered = f.ask_free(mission, session, "Rename the other?");
    for id in [answered, free_answered] {
        Act::Answer {
            id: id.to_string(),
            text: "yes".to_owned(),
        }
        .run(&f.store, Actor::Human)
        .expect("answered");
    }
    let _ = (open, free);

    for (kind, title) in [
        (NoteType::Debt, "debt"),
        (NoteType::Defect, "defect"),
        (NoteType::Risk, "risk"),
        (NoteType::Note, "note"),
        (NoteType::Trap, "trap"),
        (NoteType::Alert, "alert"),
    ] {
        let live = note(&f, kind, &format!("a live {title}"));
        let closed = note(&f, kind, &format!("a closed {title}"));
        f.here(|| match kind {
            NoteType::Debt | NoteType::Defect | NoteType::Trap => {
                crate::note::obsolete(&closed, "no longer true")
            }
            NoteType::Risk => crate::note::accept(&closed),
            NoteType::Note => crate::note::archive(&closed),
            NoteType::Alert => {
                // An alert is acknowledged before it is closed.
                crate::note::acknowledge(&closed).and_then(|_| crate::note::close(&closed))
            }
        })
        .unwrap_or_else(|err| panic!("{closed}: {err:#}"));
        if kind == NoteType::Alert {
            // A raised alert, an acknowledged one, and a closed one.
            let acknowledged = note(&f, kind, "an acknowledged alert");
            f.here(|| crate::note::acknowledge(&acknowledged))
                .expect("acknowledged");
        }
        let _ = live;
    }
    f
}

fn now_of(f: &Fixture) -> Timestamp {
    Timestamp::from_unix_seconds(f.now.as_unix_seconds() + 3 * 3600)
}

fn snapshot(f: &Fixture) -> Snapshot {
    read(&f.store, f.now).expect("reads")
}

#[test]
fn an_initiative_row_has_the_glyph_of_its_status_its_progress_bar_and_its_counts() {
    let f = ledger();
    let rows = initiatives(&snapshot(&f));
    // Newest first: the highest identifier on top.
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["INI-0004", "INI-0003", "INI-0002", "INI-0001"]);
    let by = |id: &str| rows.iter().find(|row| row.id == id).expect(id);
    for (id, status, glyph) in [
        ("INI-0001", InitiativeStatus::Draft, "○"),
        ("INI-0002", InitiativeStatus::Active, "◍"),
        ("INI-0003", InitiativeStatus::Done, "●"),
        ("INI-0004", InitiativeStatus::Abandoned, "⊘"),
    ] {
        assert_eq!(by(id).status, status, "{id}");
        assert_eq!(by(id).glyph.glyph(IconSet::Unicode), glyph, "{id}");
    }
    assert_eq!(by("INI-0002").title, "Active initiative");
    // Two of its four missions are done: half the ten cells, and `2/4`.
    assert_eq!((by("INI-0002").done, by("INI-0002").total), (2, 4));
    assert_eq!(by("INI-0002").bar, "▮▮▮▮▮▯▯▯▯▯");
    // One mission, none done; and none at all.
    assert_eq!((by("INI-0001").done, by("INI-0001").total), (0, 1));
    assert_eq!(by("INI-0001").bar, "▯▯▯▯▯▯▯▯▯▯");
    assert_eq!((by("INI-0003").done, by("INI-0003").total), (0, 0));
    assert_eq!(by("INI-0003").bar, "▯▯▯▯▯▯▯▯▯▯");
}

#[test]
fn the_bar_rounds_a_half_cell_to_the_even_one_as_the_prototype_does() {
    // The prototype fills round(done / total * 10) cells, Python's round: 2.5 gives 2 and
    // 7.5 gives 8, a full bar when all are done.
    for (done, total, filled) in [(1, 4, 2), (3, 4, 8), (1, 3, 3), (2, 3, 7), (4, 4, 10)] {
        assert_eq!(
            super::ledger::bar(done, total)
                .chars()
                .filter(|c| *c == '▮')
                .count(),
            filled,
            "{done}/{total}"
        );
        assert_eq!(super::ledger::bar(done, total).chars().count(), 10);
    }
}

#[test]
fn a_drive_row_has_its_scope_its_state_and_its_last_save() {
    let f = ledger();
    let rows = drives(&snapshot(&f), now_of(&f));
    assert_eq!(rows.len(), 7);
    // Newest first.
    let numbers: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let mut sorted = numbers.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(numbers, sorted);
    // One active drive of every scope; a cleaned one of every scope but the project's,
    // which is permanent.
    for scope in ["project", "initiative", "mission", "session"] {
        let of = |state: &str| {
            rows.iter()
                .filter(|row| row.scope == scope && row.state == state)
                .count()
        };
        assert_eq!(of("active"), 1, "an active {scope} drive");
        assert_eq!(of("cleaned"), usize::from(scope != "project"), "{scope}");
    }
    let named = |name: &str| rows.iter().find(|row| row.name == name).expect(name);
    // Saved: how long ago. Never saved: said so. Cleaned: its content is gone, so it says
    // nothing.
    assert!(
        named("project drive").saved.contains('h'),
        "{:?}",
        named("project drive")
    );
    assert_eq!(named("session drive").saved, "never");
    assert_eq!(named("old mission drive").saved, "");
    assert_eq!(named("old mission drive").state, "cleaned");
    assert_eq!(named("old session drive").scope, "session");
}

#[test]
fn a_note_row_has_its_type_its_status_its_scope_and_its_title_as_notes_lists_them() {
    let f = ledger();
    let rows = notes(&snapshot(&f), now_of(&f));
    assert_eq!(rows.len(), 13);
    let by = |title: &str| rows.iter().find(|row| row.title == title).expect(title);
    for (title, word, status, live) in [
        ("a live debt", "debt", "open", true),
        ("a closed debt", "debt", "obsolete", false),
        ("a live defect", "defect", "open", true),
        ("a closed defect", "defect", "obsolete", false),
        ("a live risk", "risk", "open", true),
        ("a closed risk", "risk", "accepted", false),
        ("a live note", "note", "open", true),
        ("a closed note", "note", "archived", false),
        ("a live trap", "trap", "active", true),
        ("a closed trap", "trap", "obsolete", false),
        ("a live alert", "alert", "raised", true),
        ("an acknowledged alert", "alert", "acknowledged", true),
        ("a closed alert", "alert", "closed", false),
    ] {
        let row = by(title);
        assert_eq!(
            (row.word, row.status, row.live),
            (word, status, live),
            "{title}"
        );
        assert_eq!(row.scope, "project", "{title}");
        assert!(
            row.id.len() == 8 && row.id.contains('-'),
            "{title}: {}",
            row.id
        );
    }
    // A question is not a note: the Questions page lists it.
    assert!(rows.iter().all(|row| row.word != "question"));
}

#[test]
fn notes_are_newest_first() {
    let f = ledger();
    let snapshot = snapshot(&f);
    let rows = notes(&snapshot, now_of(&f));
    // Never older than the one after it, and of one type the higher number first.
    let at = |id: &str| {
        snapshot
            .ledger
            .notes
            .iter()
            .find(|info| info.id == id)
            .map(|info| info.written_at)
            .expect(id)
    };
    for pair in rows.windows(2) {
        assert!(
            at(&pair[0].id) >= at(&pair[1].id),
            "{} {}",
            pair[0].id,
            pair[1].id
        );
    }
    let position = |title: &str| rows.iter().position(|row| row.title == title).expect(title);
    assert!(position("a closed alert") > position("an acknowledged alert"));
    assert!(position("a live alert") > position("a closed alert"));
}

#[test]
fn a_note_row_has_the_grade_of_its_type_and_none_where_the_type_or_the_note_has_none() {
    let f = graded_notes();
    let rows = notes(&snapshot(&f), f.now);
    let grade = |title: &str| {
        rows.iter()
            .find(|row| row.title == title)
            .unwrap_or_else(|| panic!("{title}"))
            .grade()
    };
    for (title, expected) in [
        ("critical alert", Some("critical")),
        ("warning alert", Some("warning")),
        ("high defect", Some("high")),
        ("high risk", Some("high")),
        ("low risk", Some("low")),
        ("urgent debt", Some("urgent")),
        ("medium debt", Some("medium")),
        // A stored value of none, and the types that have no such property.
        ("ungraded defect", None),
        ("unprioritised debt", None),
        ("plain note", None),
        ("a trap", None),
    ] {
        assert_eq!(grade(title), expected, "{title}");
    }
    // The property each grade comes from, so a filter on one field sees only its types.
    let by = |title: &str| rows.iter().find(|row| row.title == title).expect(title);
    assert_eq!(by("critical alert").level, Some("critical"));
    assert_eq!(by("critical alert").severity, None);
    assert_eq!(by("high risk").severity, Some("high"));
    assert_eq!(by("high risk").priority, None);
    assert_eq!(by("urgent debt").priority, Some("urgent"));
    assert_eq!(by("urgent debt").level, None);
}

#[test]
fn a_decision_row_has_its_state_and_decisions_are_ordered_by_identifier_highest_first() {
    let f = ledger();
    let rows = decisions(&snapshot(&f));
    let seen: Vec<(&str, DecisionStatus)> = rows
        .iter()
        .map(|row| (row.title.as_str(), row.status))
        .collect();
    assert_eq!(
        seen,
        [
            ("Replacement", DecisionStatus::Accepted),
            ("Superseded one", DecisionStatus::Superseded),
            ("Rejected one", DecisionStatus::Rejected),
            ("Accepted one", DecisionStatus::Accepted),
            ("Proposed one", DecisionStatus::Proposed),
        ]
    );
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(
        ids,
        ["DEC-0005", "DEC-0004", "DEC-0003", "DEC-0002", "DEC-0001"]
    );
}

#[test]
fn a_question_row_says_open_or_answered_and_blocking_and_its_mission_and_its_first_line() {
    let f = ledger();
    let rows = questions(&snapshot(&f), now_of(&f));
    // The four of this store, and the open one `seeded()` asks on MIS-0003.
    assert_eq!(rows.len(), 5);
    let by = |title: &str| rows.iter().find(|row| row.title == title).expect(title);
    for (title, open, blocking) in [
        ("Which grammar?", true, true),
        ("Which format?", false, true),
        ("Rename it?", true, false),
        ("Rename the other?", false, false),
    ] {
        let row = by(title);
        assert_eq!((row.open, row.blocking), (open, blocking), "{title}");
        assert_eq!(row.scope, "MIS-0001", "{title}");
    }
    // Asked at the same moment: the higher identifier first.
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(ids, sorted);
}

#[test]
fn the_sidebar_counts_all_initiatives_all_drives_the_live_notes_all_decisions_and_the_open_questions()
 {
    let f = ledger();
    let side = sidebar(&snapshot(&f));
    let count = |page: Page| {
        side.workshop
            .iter()
            .chain(&side.ledger)
            .find(|entry| entry.page == page)
            .unwrap_or_else(|| panic!("{page:?} is in the sidebar"))
            .count
    };
    assert_eq!(count(Page::Initiatives), Some(4));
    assert_eq!(count(Page::Drives), Some(7));
    // Seven notes are not closed: open, active, raised and acknowledged.
    assert_eq!(count(Page::Notes), Some(7));
    assert_eq!(count(Page::Decisions), Some(5));
    // Three are open: the two of this store, and the one `seeded()` asks.
    assert_eq!(count(Page::Questions), Some(3));
    let pages: Vec<Page> = side.ledger.iter().map(|entry| entry.page).collect();
    assert_eq!(
        pages,
        [
            Page::Drives,
            Page::Notes,
            Page::Decisions,
            Page::Questions,
            Page::Project
        ]
    );
    let pages: Vec<Page> = side.workshop.iter().map(|entry| entry.page).collect();
    assert_eq!(pages, [Page::Initiatives, Page::Missions, Page::Sessions]);
}

#[test]
fn the_pages_have_the_keys_of_dec_0098() {
    for (page, key) in [
        (Page::Home, '1'),
        (Page::Inbox, '2'),
        (Page::Initiatives, '3'),
        (Page::Missions, '4'),
        (Page::Sessions, '5'),
        (Page::Drives, '6'),
        (Page::Notes, '7'),
        (Page::Decisions, '8'),
        (Page::Questions, '9'),
        (Page::Project, '0'),
        (Page::Settings, ','),
    ] {
        assert_eq!(page.key(), key);
        assert_eq!(Page::from_key(key), Some(page));
    }
    assert_eq!(Page::from_key('x'), None);
}
