//! MIS-0206 milestone 2: the server judges research with the model. Every role writes an
//! entry, and a recheck by a fake agent keeps the old finding in the entry's history.

use minifactory_model::research::{Research, ResearchEvent, ResearchKind, Source};
use minifactory_model::{EntityId, HumanForm, ResearchId, Role, Timestamp};
use minifactory_protocol::{Definition, Entity, Event, Kind};
use minifactory_server::judge;

use crate::writer::{append, create, opened};

const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn res() -> ResearchId {
    ResearchId::new(1)
}

fn at(days: u64) -> Timestamp {
    Timestamp::from_unix_seconds(days * 86_400)
}

fn web() -> Source {
    Source::Web {
        url: "https://example.org/report".to_owned(),
    }
}

fn entry(author: Role) -> Definition {
    Definition::Research(
        Research::new(
            res(),
            "Queue throughput",
            "The queue holds 2k jobs per second.",
            ResearchKind::Watch,
            vec![web()],
            author,
            at(0),
            Vec::new(),
        )
        .unwrap(),
    )
}

fn recheck(by: Role) -> Event {
    Event::Research(ResearchEvent::Rechecked {
        commit: None,
        research: res(),
        finding: "The queue holds 3k jobs per second.".to_owned(),
        sources: vec![web()],
        at: at(40),
        by,
    })
}

#[test]
fn every_role_writes_and_rechecks_research() {
    for role in Role::ALL {
        let entity = judge::create(&entry(role), role).unwrap();
        assert!(
            judge::append(&entity, &recheck(role), role).is_ok(),
            "{role}"
        );
    }
}

#[test]
fn a_recheck_by_a_fake_agent_keeps_the_old_finding_and_sets_it_current() {
    let entity = judge::create(&entry(Role::Author), Role::Author).unwrap();
    let Entity::Research(rechecked) =
        judge::append(&entity, &recheck(Role::Steward), Role::Steward).unwrap()
    else {
        panic!("not research");
    };
    assert_eq!(rechecked.finding, "The queue holds 3k jobs per second.");
    assert_eq!(rechecked.checked, at(40));
    assert_eq!(rechecked.history.len(), 1);
    assert_eq!(
        rechecked.history[0].finding,
        "The queue holds 2k jobs per second."
    );
}

#[tokio::test]
async fn the_writer_numbers_research_and_stores_a_recheck() {
    let opened = opened();
    let written = create(&opened.project, entry(HUMAN)).await.unwrap();
    let first = written.entities.first().unwrap();
    assert_eq!(first.entity.id().to_string(), "RES-0001");
    let id = EntityId::Research(res());
    append(&opened.project, id, first.sequence, recheck(Role::Steward))
        .await
        .unwrap();
    let listed = opened.project.entities(Kind::Research).await.unwrap();
    assert_eq!(listed.len(), 1);
    let Entity::Research(stored) = &listed[0].entity else {
        panic!("not research");
    };
    assert_eq!(stored.history.len(), 1);
}
