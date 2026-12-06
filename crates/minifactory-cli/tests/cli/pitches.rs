//! MIS-0209 milestone 2: `minifactory pitch`, and the bet it proposes. Accepting the
//! decision is what creates the delivery, which the server judges (DEC-0072).

use minifactory_model::{
    Authorizes, Decision, DecisionId, Delivery, DeliveryId, Origin, Pitch, PitchId, PitchStatus,
};

use crate::common::*;

fn pitch(repo: &Repo) -> Pitch {
    repo.store()
        .read::<Pitch>(PitchId::new(1))
        .unwrap()
        .unwrap()
        .snapshot
}

fn written(repo: &Repo) {
    step(
        &repo.path,
        &[
            "pitch",
            "new",
            "--title",
            "Offline notes",
            "--problem",
            "Notes are lost offline.",
        ],
    );
}

fn shaped(repo: &Repo) {
    written(repo);
    step(&repo.path, &["pitch", "explore", "PIT-0001"]);
    step(
        &repo.path,
        &[
            "pitch",
            "shape",
            "PIT-0001",
            "--appetite",
            "two weeks",
            "--solution",
            "Queue writes locally.",
            "--no-go",
            "No merge UI.",
        ],
    );
}

#[test]
fn a_pitch_is_written_explored_shaped_and_read() {
    let repo = Repo::new();
    written(&repo);
    assert_eq!(pitch(&repo).status, PitchStatus::Idea);
    step(&repo.path, &["pitch", "explore", "PIT-0001"]);
    assert_eq!(pitch(&repo).status, PitchStatus::Exploring);
    shaped_after_explore(&repo);
    let list = repo.run(&["pitch", "list", "--json"]);
    assert_eq!(list.code, 0, "{}", list.stderr);
    assert_eq!(list.json_lines().len(), 1);
    let shown = repo.run(&["pitch", "show", "PIT-0001"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("Offline notes"), "{}", shown.stdout);
}

fn shaped_after_explore(repo: &Repo) {
    step(
        &repo.path,
        &[
            "pitch",
            "shape",
            "PIT-0001",
            "--appetite",
            "two weeks",
            "--solution",
            "Queue writes locally.",
        ],
    );
    let shaped = pitch(repo);
    assert_eq!(shaped.status, PitchStatus::Shaped);
    assert_eq!(shaped.appetite, "two weeks");
}

#[test]
fn a_bet_on_a_pitch_that_is_not_shaped_is_refused() {
    let repo = Repo::new();
    written(&repo);
    step(&repo.path, &["pitch", "explore", "PIT-0001"]);
    let run = repo.run(&["pitch", "bet", "PIT-0001"]);
    assert_ne!(run.code, 0);
    assert!(run.stderr.contains("shaped"), "{}", run.stderr);
    assert!(
        repo.store()
            .read::<Decision>(DecisionId::new(1))
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_bet_proposes_a_product_decision_and_accepting_it_creates_the_delivery() {
    let repo = Repo::new();
    shaped(&repo);
    let bet = step(&repo.path, &["pitch", "bet", "PIT-0001"]);
    assert!(bet.stdout.contains("DEC-0001"), "{}", bet.stdout);
    let decision = repo
        .store()
        .read::<Decision>(DecisionId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(
        decision.authorizes,
        Some(Authorizes::Bet {
            pitch: PitchId::new(1),
            into: None
        })
    );
    assert_eq!(
        decision.template.map(|template| template.kind),
        Some(minifactory_model::decision::DecisionKind::Product)
    );
    assert_eq!(pitch(&repo).status, PitchStatus::Shaped);
    step(&repo.path, &["decision", "accept", "DEC-0001"]);
    let bet = pitch(&repo);
    assert_eq!(bet.status, PitchStatus::Bet);
    let delivery = repo
        .store()
        .read::<Delivery>(DeliveryId::new(1))
        .unwrap()
        .unwrap()
        .snapshot;
    assert_eq!(delivery.origin, Origin::Pitch(PitchId::new(1)));
}

#[test]
fn a_dropped_pitch_cannot_be_bet_on() {
    let repo = Repo::new();
    written(&repo);
    step(
        &repo.path,
        &["pitch", "drop", "PIT-0001", "--reason", "Not worth it."],
    );
    assert_eq!(pitch(&repo).status, PitchStatus::Dropped);
    assert_ne!(repo.run(&["pitch", "bet", "PIT-0001"]).code, 0);
}
