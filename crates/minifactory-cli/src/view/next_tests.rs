//! MIS-0118: the next command of each record that waits on the human, from the one
//! function `status` uses, and where the view shows it.

use std::collections::BTreeMap;

use minifactory_model::alert::Alert;
use minifactory_model::note::{Level, NoteAuthor, NoteLink, NoteScope};
use minifactory_model::{
    AlertId, Declaration, EntityId, InitiativeEvent, MilestoneEvent, MissionId, SessionId,
    Timestamp,
};
use minifactory_store::Record;

use super::act_tests::acting;
use super::model::read;
use super::tests::Fixture;
use crate::actor::Actor;

/// A raised alert on the project.
fn raise(f: &Fixture, title: &str) -> AlertId {
    let human = crate::drive::role_of(Actor::Human);
    let id = f.store.allocate::<AlertId>(human).expect("id");
    let alert = Alert::write(
        id,
        title,
        "",
        NoteScope::Project,
        NoteAuthor {
            role: human,
            session: None,
        },
        None,
        vec![NoteLink::Entity(EntityId::Mission(MissionId::new(1)))],
        Level::Critical,
        Timestamp::from_unix_seconds(5),
    )
    .expect("an alert");
    f.store
        .append::<Alert>(id, None, &Record::Created(alert), human)
        .expect("alert");
    id
}

/// `acting()` and one record of each kind of the next set that it lacks:
///
/// In the set: MIS-0005 draft, MIS-0007 problem, MIS-0003 held with a recorded `next` that
/// is not the release command, DEC-0001 proposed, INI-0001 draft, QST-0001 blocking,
/// QST-0002 not blocking, ALR-0001 raised, MIS-0009 an orphan.
///
/// Outside it: MIS-0006 ready, MIS-0001 running with a session (not an orphan), MIS-0004
/// done, DEC-0002 accepted, INI-0002 active, QST-0003 answered, ALR-0002 acknowledged and
/// SES-0001, a session.
pub(super) fn next_set() -> Fixture {
    let f = acting();
    let (orphan, milestones) = f.mission("Orphan", 1);
    f.declare(
        orphan,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    assert_eq!(orphan, MissionId::new(9));
    f.initiative("Draft goal", vec![]);
    let active = f.initiative("Active goal", vec![]);
    let human = crate::drive::role_of(Actor::Human);
    f.store
        .append::<minifactory_model::Initiative>(
            active,
            f.store
                .read::<minifactory_model::Initiative>(active)
                .expect("reads")
                .expect("exists")
                .head
                .into(),
            &Record::Event(InitiativeEvent::Activated { initiative: active }),
            human,
        )
        .expect("activated");
    let session = SessionId::new(1);
    f.ask_free(MissionId::new(1), session, "Later?");
    f.ask_free(MissionId::new(1), session, "Answered later?");
    crate::question::answer_in(&f.store, Actor::Human, "QST-0003", "yes").expect("answered");
    raise(&f, "Disk almost full");
    let seen = raise(&f, "Seen already");
    f.here(|| crate::note::acknowledge(&seen.to_string()))
        .expect("acknowledged");
    let decision = f
        .store
        .allocate::<minifactory_model::DecisionId>(human)
        .expect("id");
    f.store
        .append::<minifactory_model::Decision>(
            decision,
            None,
            &Record::Created(minifactory_model::Decision::new(decision, "Use Y")),
            human,
        )
        .expect("decision");
    crate::decision::accept_in(&f.store, Actor::Human, "DEC-0002").expect("accepted");
    f
}

/// What the plain form of `status` says for each id: the text after `next `.
fn status_next(f: &Fixture) -> BTreeMap<String, String> {
    let snapshot = read(&f.store, f.now).expect("reads");
    let output = crate::status::waiting_output(&f.store, &snapshot.orphans).expect("status");
    let mut by_id = BTreeMap::new();
    let mut last = String::new();
    for line in output.text().lines() {
        if let Some(rest) = line.strip_prefix("waits ") {
            last = rest.split(' ').next().unwrap_or_default().to_owned();
        } else if let Some(command) = line.strip_prefix("next ") {
            by_id.insert(last.clone(), command.to_owned());
        }
    }
    by_id
}

const IN_THE_SET: [&str; 9] = [
    "MIS-0005", "MIS-0007", "MIS-0003", "DEC-0001", "INI-0001", "QST-0001", "QST-0002", "ALR-0001",
    "MIS-0009",
];
const OUTSIDE: [&str; 8] = [
    "MIS-0006", "MIS-0001", "MIS-0004", "DEC-0002", "INI-0002", "QST-0003", "ALR-0002", "SES-0001",
];

#[test]
fn the_views_next_command_of_each_record_is_the_next_line_of_status() {
    let f = next_set();
    let snapshot = read(&f.store, f.now).expect("reads");
    let said = status_next(&f);
    assert_eq!(said.len(), IN_THE_SET.len(), "{said:?}");
    for id in IN_THE_SET {
        let expected = said
            .get(id)
            .unwrap_or_else(|| panic!("status prints no next line for {id}: {said:?}"));
        assert_eq!(snapshot.next_command(id).as_ref(), Some(expected), "{id}");
    }
    // The held mission's own recorded command, and an orphan's run.
    assert_eq!(
        snapshot.next_command("MIS-0003").as_deref(),
        Some("minifactory show MIS-0003")
    );
    assert_eq!(
        snapshot.next_command("MIS-0009").as_deref(),
        Some("minifactory run MIS-0009")
    );
}

#[test]
fn a_record_outside_the_next_set_has_no_next_command() {
    let f = next_set();
    let snapshot = read(&f.store, f.now).expect("reads");
    for id in OUTSIDE {
        assert_eq!(snapshot.next_command(id), None, "{id}");
    }
    assert_eq!(snapshot.next_command("MIS-9999"), None);
}
