//! MIS-0219 milestone 1: the server judges a bench with the model and numbers it.

use minifactory_model::bench::{
    Bench, BenchEvent, BenchKind, BenchState, Candidate, Constraint, Criterion, Measure, Weight,
};
use minifactory_model::{BenchId, EntityId, HumanForm, ResearchId, Role, Timestamp};
use minifactory_protocol::{Definition, Entity, Event, Kind};
use minifactory_server::judge;

use crate::writer::{append, create, opened};

const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn ben() -> BenchId {
    BenchId::new(1)
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn asked(by: Role) -> Definition {
    Definition::Bench(
        Bench::new(
            ben(),
            "Pick a queue",
            BenchKind::Tech,
            by,
            None,
            "Which queue carries the jobs?",
            at(0),
        )
        .unwrap(),
    )
}

fn framed() -> Event {
    Event::Bench(BenchEvent::Framed {
        bench: ben(),
        constraints: vec![Constraint {
            text: "no GPL dependency".to_owned(),
            from: None,
        }],
        criteria: vec![Criterion {
            name: "throughput".to_owned(),
            weight: Weight::Must,
        }],
        script: None,
        at: at(1),
    })
}

fn researched() -> Event {
    Event::Bench(BenchEvent::Researched {
        bench: ben(),
        candidates: vec![Candidate {
            name: "alpha".to_owned(),
            dropped: None,
        }],
        research: vec![ResearchId::new(1)],
        at: at(2),
    })
}

fn tried() -> Event {
    Event::Bench(BenchEvent::Tried {
        bench: ben(),
        option: "alpha".to_owned(),
        measures: vec![Measure {
            name: "jobs per second".to_owned(),
            value: "2000".to_owned(),
        }],
        summary: "Done.".to_owned(),
        at: at(3),
    })
}

#[test]
fn every_role_asks_a_bench_and_the_stages_follow_the_model() {
    for role in Role::ALL {
        let mut entity = judge::create(&asked(role), role).unwrap();
        for event in [framed(), researched(), tried()] {
            entity = judge::append(&entity, &event, role).unwrap();
        }
        let Entity::Bench(bench) = entity else {
            panic!("not a bench");
        };
        assert_eq!(bench.state, BenchState::Trying, "{role}");
    }
}

#[test]
fn an_event_out_of_order_is_refused_by_the_server() {
    let entity = judge::create(&asked(Role::Steward), Role::Steward).unwrap();
    assert!(judge::append(&entity, &tried(), Role::Steward).is_err());
}

#[tokio::test]
async fn the_writer_numbers_a_bench_and_stores_its_frame() {
    let opened = opened();
    let written = create(&opened.project, asked(HUMAN)).await.unwrap();
    let first = written.entities.first().unwrap();
    assert_eq!(first.entity.id().to_string(), "BEN-0001");
    append(
        &opened.project,
        EntityId::Bench(ben()),
        first.sequence,
        framed(),
    )
    .await
    .unwrap();
    let listed = opened.project.entities(Kind::Bench).await.unwrap();
    assert_eq!(listed.len(), 1);
    let Entity::Bench(stored) = &listed[0].entity else {
        panic!("not a bench");
    };
    assert_eq!(stored.state, BenchState::Researching);
}
