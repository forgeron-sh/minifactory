//! MIS-0206 milestone 2: the server judges research with the model. Every role writes an
//! entry, and a recheck by a fake agent keeps the old finding in the entry's history.

use minifactory_model::research::{
    Changed, Periods, Research, ResearchEvent, ResearchKind, Source, Staleness,
};
use minifactory_model::{EntityId, HumanForm, ResearchId, Role, Setting, Timestamp};
use minifactory_protocol::{ChangeSettings, Command, Definition, Entity, Event, Kind, Refusal};
use minifactory_server::{Work, judge};

use crate::writer::{append, create, human, opened};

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

async fn staleness_at(opened: &crate::writer::Opened, days: u64) -> Staleness {
    opened
        .project
        .research_staleness(EntityId::Research(res()), at(days), &Changed::default())
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn a_research_period_in_settings_decides_staleness_on_the_next_read() {
    let opened = opened();
    create(&opened.project, entry(HUMAN)).await.unwrap();
    // A watch checked at day 0 is current at day 10 with the default of 30 days.
    assert_eq!(staleness_at(&opened, 10).await, Staleness::Current);
    let change = Work::Command(Command::ChangeSettings(ChangeSettings {
        actor: HUMAN,
        setting: Setting::ResearchPeriod(ResearchKind::Watch, 7),
    }));
    opened.project.write(human(), change).await.unwrap();
    assert!(staleness_at(&opened, 10).await.is_stale());
    assert_eq!(staleness_at(&opened, 5).await, Staleness::Current);
}

#[tokio::test]
async fn an_agent_cannot_set_a_research_period() {
    let opened = opened();
    let change = Work::Command(Command::ChangeSettings(ChangeSettings {
        actor: Role::Steward,
        setting: Setting::ResearchPeriod(ResearchKind::Watch, 7),
    }));
    let refusal = opened.project.write(human(), change).await.unwrap_err();
    assert!(matches!(refusal, Refusal::Forbidden { .. }));
    assert_eq!(
        opened.project.settings().await.unwrap().settings.research,
        Periods::default()
    );
}
