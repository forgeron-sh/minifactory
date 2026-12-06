//! MIS-0219 milestone 1: a bench walks its stages, and each refusal names the rule.

use super::*;
use crate::stored::Stored;

fn ben() -> BenchId {
    BenchId::new(1)
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn asked() -> Bench {
    Bench::new(
        ben(),
        "Pick a queue",
        BenchKind::Tech,
        Role::Steward,
        None,
        "Which queue carries the jobs?",
        at(0),
    )
    .unwrap()
}

fn framed_event() -> BenchEvent {
    BenchEvent::Framed {
        bench: ben(),
        constraints: vec![Constraint {
            text: "no GPL dependency".to_owned(),
            from: None,
        }],
        criteria: vec![
            Criterion {
                name: "throughput".to_owned(),
                weight: Weight::Must,
            },
            Criterion {
                name: "size".to_owned(),
                weight: Weight::Low,
            },
        ],
        script: Some("./measure.sh".to_owned()),
        at: at(1),
    }
}

fn candidates(dropped: Option<&str>) -> BenchEvent {
    BenchEvent::Researched {
        bench: ben(),
        candidates: vec![
            Candidate {
                name: "alpha".to_owned(),
                dropped: None,
            },
            Candidate {
                name: "beta".to_owned(),
                dropped: dropped.map(str::to_owned),
            },
        ],
        research: vec![ResearchId::new(1)],
        at: at(2),
    }
}

fn tried(option: &str) -> BenchEvent {
    BenchEvent::Tried {
        bench: ben(),
        option: option.to_owned(),
        measures: vec![Measure {
            name: "jobs per second".to_owned(),
            value: "2000".to_owned(),
        }],
        summary: "Done in 40 lines.".to_owned(),
        at: at(3),
    }
}

fn presented() -> BenchEvent {
    BenchEvent::Presented {
        bench: ben(),
        at: at(4),
    }
}

fn feedback() -> BenchEvent {
    BenchEvent::Feedback {
        bench: ben(),
        round: Round {
            by: Role::Human(crate::HumanForm::Terminal),
            place: Place::Feedback,
            said: "Size matters more.".to_owned(),
            changed: "size is now high".to_owned(),
            at: at(5),
        },
    }
}

fn recommended(option: &str) -> BenchEvent {
    BenchEvent::Recommended {
        bench: ben(),
        option: option.to_owned(),
        confidence: Confidence::Medium,
        evidence: "It measured best on the common task.".to_owned(),
        at: at(6),
    }
}

fn fold(events: &[BenchEvent]) -> Result<Bench, Refusal> {
    asked().replay(events)
}

fn error(result: Result<Bench, Refusal>) -> BenchError {
    match result {
        Err(Refusal::BenchRefused { error, .. }) => error,
        other => panic!("not a bench refusal: {other:?}"),
    }
}

#[test]
fn a_bench_walks_from_asked_to_recommended() {
    let steps = [
        (framed_event(), BenchState::Researching),
        (
            candidates(Some("breaks the licence rule")),
            BenchState::Researching,
        ),
        (tried("alpha"), BenchState::Trying),
        (presented(), BenchState::Workshop),
        (feedback(), BenchState::Workshop),
        (recommended("alpha"), BenchState::Recommended),
    ];
    let mut bench = asked();
    assert_eq!(bench.state, BenchState::Asked);
    for (event, state) in &steps {
        bench = bench.apply(event).unwrap();
        assert_eq!(bench.state, *state);
        assert!(bench.validate().is_ok());
    }
    assert_eq!(bench.research, vec![ResearchId::new(1)]);
    assert_eq!(bench.options.len(), 2);
    assert_eq!(bench.survivors().count(), 1);
    assert_eq!(bench.rounds.len(), 1);
    assert_eq!(bench.recommendation.unwrap().option, "alpha");
}

#[test]
fn a_dropped_candidate_keeps_its_reason_and_is_never_tried() {
    let bench = fold(&[framed_event(), candidates(Some("breaks the licence rule"))]).unwrap();
    assert_eq!(
        bench.options[1].dropped.as_deref(),
        Some("breaks the licence rule")
    );
    let refused = error(bench.apply(&tried("beta")));
    assert_eq!(
        refused,
        BenchError::DroppedOption {
            name: "beta".to_owned()
        }
    );
}

#[test]
fn research_with_no_survivor_is_refused() {
    let event = BenchEvent::Researched {
        bench: ben(),
        candidates: vec![Candidate {
            name: "alpha".to_owned(),
            dropped: Some("too slow".to_owned()),
        }],
        research: Vec::new(),
        at: at(2),
    };
    assert_eq!(error(fold(&[framed_event(), event])), BenchError::NoOption);
}

#[test]
fn a_bench_is_framed_with_a_criterion() {
    let BenchEvent::Framed {
        constraints,
        script,
        at,
        ..
    } = framed_event()
    else {
        panic!("not a frame");
    };
    let event = BenchEvent::Framed {
        bench: ben(),
        constraints,
        criteria: Vec::new(),
        script,
        at,
    };
    assert_eq!(error(fold(&[event])), BenchError::NoCriterion);
}

#[test]
fn the_workshop_needs_every_surviving_option_tried() {
    let refused = error(fold(&[
        framed_event(),
        candidates(None),
        tried("alpha"),
        presented(),
    ]));
    assert_eq!(
        refused,
        BenchError::Untried {
            name: "beta".to_owned()
        }
    );
}

#[test]
fn an_option_is_tried_once_until_the_workshop_sends_it_back() {
    let steps = [framed_event(), candidates(None), tried("alpha")];
    assert_eq!(
        error(fold(&[&steps[..], &[tried("alpha")]].concat())),
        BenchError::AlreadyTried {
            name: "alpha".to_owned()
        }
    );
    let back = fold(&[
        framed_event(),
        candidates(None),
        tried("alpha"),
        tried("beta"),
        presented(),
        feedback(),
        BenchEvent::Retried {
            bench: ben(),
            at: at(7),
        },
    ])
    .unwrap();
    assert_eq!(back.state, BenchState::Trying);
    assert!(back.options.iter().all(|option| option.tried.is_none()));
    assert_eq!(back.rounds.len(), 1);
}

#[test]
fn a_retry_needs_a_round() {
    let refused = error(fold(&[
        framed_event(),
        candidates(None),
        tried("alpha"),
        tried("beta"),
        presented(),
        BenchEvent::Retried {
            bench: ben(),
            at: at(7),
        },
    ]));
    assert_eq!(refused, BenchError::NoRound);
}

#[test]
fn events_out_of_order_are_refused() {
    assert!(matches!(
        error(fold(&[candidates(None)])),
        BenchError::OutOfOrder {
            state: BenchState::Asked,
            ..
        }
    ));
    assert!(matches!(
        error(fold(&[framed_event(), feedback()])),
        BenchError::OutOfOrder {
            state: BenchState::Researching,
            ..
        }
    ));
}

#[test]
fn a_bench_is_dropped_with_a_reason_until_it_is_over() {
    let drop = |reason: &str| BenchEvent::Dropped {
        bench: ben(),
        reason: reason.to_owned(),
        at: at(8),
    };
    let dropped = fold(&[framed_event(), drop("no longer needed")]).unwrap();
    assert_eq!(dropped.state, BenchState::Dropped);
    assert!(dropped.validate().is_ok());
    assert!(matches!(
        error(fold(&[drop("a"), drop("b")])),
        BenchError::OutOfOrder {
            state: BenchState::Dropped,
            ..
        }
    ));
    assert!(matches!(
        error(fold(&[drop(" ")])),
        BenchError::Note(NoteError::BlankLine { .. })
    ));
}

#[test]
fn the_inbox_holds_a_bench_that_waits_on_the_human() {
    let waiting: Vec<BenchState> = BenchState::ALL
        .into_iter()
        .filter(|state| state.waits_on_human())
        .collect();
    assert_eq!(waiting, [BenchState::Workshop, BenchState::Recommended]);
}

#[test]
fn a_created_bench_is_asked_whatever_its_definition_says() {
    let mut definition = asked();
    definition.state = BenchState::Recommended;
    definition.dropped = Some("x".to_owned());
    let created = <Bench as Stored>::create(definition);
    assert_eq!(created.state, BenchState::Asked);
    assert!(created.dropped.is_none());
}

#[test]
fn a_blank_problem_is_refused() {
    assert!(
        Bench::new(
            ben(),
            "A title",
            BenchKind::Process,
            Role::Author,
            None,
            "  ",
            at(0)
        )
        .is_err()
    );
}

fn chose(by: Role, option: &str) -> BenchEvent {
    BenchEvent::Chose {
        bench: ben(),
        option: option.to_owned(),
        decision: crate::DecisionId::new(7),
        by,
        at: at(9),
    }
}

fn recommended_bench() -> Vec<BenchEvent> {
    vec![
        framed_event(),
        candidates(Some("breaks the licence rule")),
        tried("alpha"),
        presented(),
        feedback(),
        recommended("alpha"),
    ]
}

#[test]
fn the_human_chooses_a_recommended_bench_and_it_is_decided() {
    let mut events = recommended_bench();
    events.push(chose(Role::Human(crate::HumanForm::Terminal), "alpha"));
    let bench = fold(&events).unwrap();
    assert_eq!(bench.state, BenchState::Decided);
    assert!(bench.validate().is_ok());
    let chosen = bench.chosen.unwrap();
    assert_eq!(chosen.option, "alpha");
    assert_eq!(chosen.decision, crate::DecisionId::new(7));
}

#[test]
fn an_agent_cannot_choose_or_answer_the_workshop() {
    let mut events = recommended_bench();
    events.push(chose(Role::Steward, "alpha"));
    assert_eq!(
        error(fold(&events)),
        BenchError::NotHuman { by: Role::Steward }
    );
    let BenchEvent::Feedback { bench, mut round } = feedback() else {
        panic!("not feedback");
    };
    round.by = Role::Coder;
    let answered = BenchEvent::Feedback { bench, round };
    let refused = fold(&[
        framed_event(),
        candidates(None),
        tried("alpha"),
        tried("beta"),
        presented(),
        answered,
    ]);
    assert_eq!(error(refused), BenchError::NotHuman { by: Role::Coder });
}

#[test]
fn a_choice_needs_a_recommendation_and_a_surviving_option() {
    let human = Role::Human(crate::HumanForm::Terminal);
    let early = fold(&[framed_event(), candidates(None), chose(human, "alpha")]);
    assert!(matches!(
        error(early),
        BenchError::OutOfOrder {
            state: BenchState::Researching,
            ..
        }
    ));
    let mut dropped = recommended_bench();
    dropped.push(chose(human, "beta"));
    assert_eq!(
        error(fold(&dropped)),
        BenchError::DroppedOption {
            name: "beta".to_owned()
        }
    );
    let mut twice = recommended_bench();
    twice.push(chose(human, "alpha"));
    twice.push(chose(human, "alpha"));
    assert!(matches!(
        error(fold(&twice)),
        BenchError::OutOfOrder {
            state: BenchState::Decided,
            ..
        }
    ));
}

#[test]
fn a_decided_bench_cannot_be_dropped() {
    let mut events = recommended_bench();
    events.push(chose(Role::Human(crate::HumanForm::Terminal), "alpha"));
    events.push(BenchEvent::Dropped {
        bench: ben(),
        reason: "late".to_owned(),
        at: at(10),
    });
    assert!(matches!(
        error(fold(&events)),
        BenchError::OutOfOrder {
            state: BenchState::Decided,
            ..
        }
    ));
}
