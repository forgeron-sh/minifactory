//! MIS-0238 milestone 1: `minifactory delivery` and `minifactory initiative`, each move a
//! protocol call judged by the server (DEC-0063, DEC-0110).

use minifactory_model::{
    Authorizes, Decision, DecisionEvent, DecisionId, Delivery, DeliveryStatus, Initiative,
    InitiativeEvent, InitiativeId, InitiativeStatus, Origin,
};
use minifactory_store::Record;

use crate::common::*;

const AGENTS: [&str; 5] = ["author", "coder", "reviewer", "fixer", "steward"];

/// A strategic initiative written through the store and moved to `status` by the events
/// its life cycle allows, the plan decision included.
fn initiative_at(store: &minifactory_cli::state::Store, status: &str) -> InitiativeId {
    let id = store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap();
    let definition = Initiative::new(
        id,
        "Grow",
        "More people.",
        "weekly users",
        100,
        (at(1), at(1000)),
    )
    .unwrap();
    store
        .append::<Initiative>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    let step = |event: InitiativeEvent| {
        let head = store.head(id).unwrap();
        store
            .append::<Initiative>(id, head, &Record::Event(event), HUMAN_ACTOR)
            .unwrap();
    };
    let steps: &[&str] = match status {
        "draft" => &[],
        "planned" => &["plan"],
        "active" => &["plan", "start"],
        "review" => &["plan", "start", "review"],
        other => panic!("no such initiative state: {other}"),
    };
    for named in steps {
        match *named {
            "plan" => {
                let plan = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
                store
                    .append::<Decision>(
                        plan,
                        None,
                        &Record::Created(
                            Decision::new(plan, "Plan")
                                .with_body(BODY)
                                .authorizing(Authorizes::Initiative(id)),
                        ),
                        HUMAN_ACTOR,
                    )
                    .unwrap();
                decide(store, plan, DecisionEvent::Accepted { decision: plan });
            }
            "start" => step(InitiativeEvent::Activated { initiative: id }),
            _ => step(InitiativeEvent::ReviewRequested { initiative: id }),
        }
    }
    id
}

fn delivery_status(repo: &Repo, number: u32) -> DeliveryStatus {
    repo.store()
        .read::<Delivery>(minifactory_model::DeliveryId::new(number))
        .unwrap()
        .unwrap()
        .snapshot
        .status
}

fn initiative(repo: &Repo, number: u32) -> Initiative {
    repo.store()
        .read::<Initiative>(InitiativeId::new(number))
        .unwrap()
        .unwrap()
        .snapshot
}

#[test]
fn a_human_creates_a_draft_delivery_and_reads_it() {
    let repo = Repo::new();
    let run = step(
        &repo.path,
        &[
            "delivery",
            "new",
            "--title",
            "Ship it",
            "--goal",
            "A shipped thing.",
        ],
    );
    assert_eq!(
        run.stdout.lines().next().unwrap(),
        "delivery DLV-0001 draft Ship it"
    );
    let store = repo.store();
    let entry = store
        .read::<Delivery>(minifactory_model::DeliveryId::new(1))
        .unwrap()
        .unwrap();
    assert_eq!(entry.snapshot.origin, Origin::Human);
    assert_eq!(entry.snapshot.status, DeliveryStatus::Draft);
    let list = repo.run(&["delivery", "list", "--json"]);
    assert_eq!(list.code, 0, "{}", list.stderr);
    assert_eq!(list.json_lines().len(), 1);
    let shown = repo.run(&["delivery", "show", "DLV-0001"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("Ship it"), "{}", shown.stdout);
}

#[test]
fn a_delivery_plan_is_a_proposed_decision_and_accepting_it_plans_the_delivery() {
    let repo = Repo::new();
    step(
        &repo.path,
        &[
            "delivery", "new", "--title", "Ship it", "--goal", "A thing.",
        ],
    );
    let plan = step(&repo.path, &["delivery", "plan", "DLV-0001"]);
    assert!(plan.stdout.contains("DEC-0001"), "{}", plan.stdout);
    let decision = repo
        .store()
        .read::<Decision>(DecisionId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(
        decision.authorizes,
        Some(Authorizes::Delivery(minifactory_model::DeliveryId::new(1)))
    );
    assert_eq!(delivery_status(&repo, 1), DeliveryStatus::Draft);
    step(&repo.path, &["decision", "accept", "DEC-0001"]);
    assert_eq!(delivery_status(&repo, 1), DeliveryStatus::Planned);
}

#[test]
fn a_human_moves_a_delivery_from_planned_to_done_and_abandons_another() {
    let repo = Repo::new();
    let store = repo.store();
    delivery_at(&store, "planned");
    delivery_at(&store, "planned");
    step(&repo.path, &["delivery", "start", "DLV-0001"]);
    assert_eq!(delivery_status(&repo, 1), DeliveryStatus::Active);
    assert!(
        store
            .delivery_drive(minifactory_model::DeliveryId::new(1))
            .unwrap()
            .is_some(),
        "starting a delivery creates its drive"
    );
    step(&repo.path, &["delivery", "review", "DLV-0001"]);
    assert_eq!(delivery_status(&repo, 1), DeliveryStatus::Review);
    step(&repo.path, &["delivery", "done", "DLV-0001"]);
    assert_eq!(delivery_status(&repo, 1), DeliveryStatus::Done);
    step(&repo.path, &["delivery", "abandon", "DLV-0002"]);
    assert_eq!(delivery_status(&repo, 2), DeliveryStatus::Abandoned);
}

#[test]
fn each_agent_role_is_refused_each_delivery_move_with_the_gate_failure() {
    let repo = Repo::new();
    let store = repo.store();
    for role in AGENTS {
        for (verb, from) in [
            ("start", "planned"),
            ("review", "active"),
            ("done", "review"),
            ("abandon", "draft"),
        ] {
            let id = delivery_at(&store, from);
            let run = run_as(&repo.path, role, &["delivery", verb, &id.to_string()]);
            let line = run.assert_one_line_error();
            assert!(line.contains("human alone"), "{role} {verb}: {line}");
            let held = store.read::<Delivery>(id).unwrap().unwrap().snapshot.status;
            assert_eq!(held.as_str(), from, "{role} {verb} moved the delivery");
        }
    }
}

#[test]
fn an_agent_may_propose_a_plan_and_the_human_alone_accepts_it() {
    let repo = Repo::new();
    let store = repo.store();
    let id = delivery_at(&store, "draft");
    let run = step_as(&repo.path, "author", &["delivery", "plan", &id.to_string()]);
    assert!(run.stdout.contains("DEC-0001"), "{}", run.stdout);
    let accept = run_as(&repo.path, "author", &["decision", "accept", "DEC-0001"]);
    accept.assert_one_line_refusal();
    assert_eq!(delivery_status(&repo, 1), DeliveryStatus::Draft);
}

#[test]
fn a_human_creates_plans_and_moves_an_initiative() {
    let repo = Repo::new();
    let run = step(
        &repo.path,
        &[
            "initiative",
            "new",
            "--title",
            "Grow",
            "--why",
            "More people.",
            "--measure",
            "weekly users",
            "--target",
            "100",
            "--from",
            "2026-01-01",
            "--to",
            "2026-12-31",
        ],
    );
    assert_eq!(
        run.stdout.lines().next().unwrap(),
        "initiative INI-0001 draft Grow"
    );
    step(&repo.path, &["initiative", "plan", "INI-0001"]);
    step(&repo.path, &["decision", "accept", "DEC-0001"]);
    assert_eq!(initiative(&repo, 1).status, InitiativeStatus::Planned);
    step(&repo.path, &["initiative", "start", "INI-0001"]);
    step(&repo.path, &["initiative", "review", "INI-0001"]);
    step(&repo.path, &["initiative", "achieve", "INI-0001"]);
    assert_eq!(initiative(&repo, 1).status, InitiativeStatus::Achieved);
    let list = repo.run(&["initiative", "list", "--json"]);
    assert_eq!(list.code, 0, "{}", list.stderr);
    assert_eq!(list.json_lines().len(), 1);
}

#[test]
fn a_human_drops_an_initiative() {
    let repo = Repo::new();
    initiative_at(&repo.store(), "draft");
    step(&repo.path, &["initiative", "drop", "INI-0001"]);
    assert_eq!(initiative(&repo, 1).status, InitiativeStatus::Dropped);
}

#[test]
fn each_agent_role_is_refused_each_initiative_move_with_the_gate_failure() {
    let repo = Repo::new();
    let store = repo.store();
    for role in AGENTS {
        for (verb, from) in [
            ("start", "planned"),
            ("review", "active"),
            ("achieve", "review"),
            ("drop", "draft"),
        ] {
            let id = initiative_at(&store, from);
            let run = run_as(&repo.path, role, &["initiative", verb, &id.to_string()]);
            let line = run.assert_one_line_error();
            assert!(line.contains("human alone"), "{role} {verb}: {line}");
            let held = store
                .read::<Initiative>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .status;
            assert_eq!(held.as_str(), from, "{role} {verb} moved the initiative");
        }
    }
}

#[test]
fn an_agent_measures_an_active_initiative_and_cannot_change_its_target() {
    let repo = Repo::new();
    let store = repo.store();
    let id = initiative_at(&store, "active").to_string();
    for (role, value) in [("coder", "40"), ("steward", "55")] {
        step_as(&repo.path, role, &["initiative", "measure", &id, value]);
    }
    let held = initiative(&repo, 1);
    assert_eq!(held.current(), Some(55));
    let values: Vec<i64> = held.history.iter().map(|reading| reading.value).collect();
    assert_eq!(values, [40, 55]);
    assert_eq!(held.target, 100);
    for role in AGENTS {
        let run = run_as(&repo.path, role, &["initiative", "retarget", &id, "500"]);
        let line = run.assert_one_line_error();
        assert!(line.contains("human alone"), "{role}: {line}");
    }
    assert_eq!(initiative(&repo, 1).target, 100);
    step(&repo.path, &["initiative", "retarget", &id, "500"]);
    let held = initiative(&repo, 1);
    assert_eq!(held.target, 500);
    assert_eq!(held.history.len(), 2, "a new target keeps the readings");
}

#[test]
fn a_reading_of_an_initiative_that_is_not_active_is_refused() {
    let repo = Repo::new();
    initiative_at(&repo.store(), "planned");
    let run = repo.run(&["initiative", "measure", "INI-0001", "5"]);
    run.assert_one_line_error();
    assert!(initiative(&repo, 1).history.is_empty());
}

// MIS-0238 milestone 2: the steward proposes draft deliveries and never an initiative.

#[test]
fn a_steward_writes_a_draft_delivery_marked_as_its_own() {
    let repo = Repo::new();
    let run = step_as(
        &repo.path,
        "steward",
        &[
            "delivery",
            "new",
            "--title",
            "Fix the flaky lock",
            "--goal",
            "One cause, one fix.",
        ],
    );
    assert_eq!(
        run.stdout.lines().next().unwrap(),
        "delivery DLV-0001 draft Fix the flaky lock"
    );
    let held = repo
        .store()
        .read::<Delivery>(minifactory_model::DeliveryId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(held.origin, Origin::Steward);
    assert_eq!(held.status, DeliveryStatus::Draft);
}

#[test]
fn a_steward_writes_no_initiative_and_proposes_no_plan() {
    let repo = Repo::new();
    let run = run_as(
        &repo.path,
        "steward",
        &[
            "initiative",
            "new",
            "--title",
            "Grow",
            "--why",
            "More.",
            "--measure",
            "users",
            "--target",
            "10",
            "--to",
            "2030-01-01",
        ],
    );
    let line = run.assert_one_line_error();
    assert!(line.contains("never a strategic initiative"), "{line}");
    assert!(repo.store().list::<InitiativeId>().unwrap().ids.is_empty());
    let store = repo.store();
    let id = delivery_at(&store, "draft");
    run_as(
        &repo.path,
        "steward",
        &["delivery", "plan", &id.to_string()],
    )
    .assert_one_line_refusal();
}
