//! MIS-0034 milestone 2: `mission hold` and `mission release`, and what a held mission
//! does to `inbox`, `run` and `orchestrate` (DEC-0025). Through the binary and the fake
//! agent of `run`.

use minifactory_model::{Declaration, MissionId, MissionSnapshot, MissionState};
use serde_json::Value;

use crate::common::*;
use crate::run::Setup;

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];
const REASON: &str = "the reviewer ended without moving the mission";
const NEXT: &str = "minifactory show MIS-0001";
const RELEASE: &str = "minifactory mission release MIS-0001";

/// MIS-0001 with both milestones run by the coder: in review, on the fake agent.
fn in_review_setup() -> Setup {
    let setup = Setup::new();
    let dir = &setup.repo.path;
    write_file(dir, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(dir, "MIL-0001", "tests");
    run_milestone(dir, "MIL-0002", "tests");
    setup
}

fn current(repo: &Repo) -> MissionSnapshot {
    repo.store()
        .read::<MissionSnapshot>(MissionId::new(1))
        .unwrap()
        .unwrap()
        .snapshot
}

fn hold(repo: &Repo) -> Run {
    step(
        &repo.path,
        &["mission", "hold", "MIS-0001", REASON, "--next", NEXT],
    )
}

/// `run` of `role` on MIS-0001, refused on one line that names the reason and the
/// release, with the agent never started.
fn assert_run_refused(setup: &Setup, role: &str) {
    let run = setup.run(&["run", "MIS-0001", "--launch", role, "--lane", "full"]);
    let line = run.assert_one_line_refusal();
    assert!(line.contains(REASON), "{role}: {line}");
    assert!(line.contains(RELEASE), "{role}: {line}");
    assert!(!setup.ran(), "{role} was launched");
}

#[test]
fn a_held_review_mission_is_in_the_inbox_refused_by_run_and_released_to_review() {
    let setup = in_review_setup();
    let dir = &setup.repo.path;
    assert_eq!(current(&setup.repo).state, MissionState::Review);

    let held = hold(&setup.repo);
    assert!(held.stdout.contains("MIS-0001"), "{}", held.stdout);
    assert!(held.stdout.contains("held"), "{}", held.stdout);
    let snapshot = current(&setup.repo);
    assert_eq!(snapshot.state, MissionState::Held);
    let hold = snapshot.held.unwrap();
    assert_eq!(hold.from, MissionState::Review);
    assert_eq!(hold.reason, REASON);
    assert_eq!(hold.next, NEXT);

    let inbox = run(dir, &["status"]);
    assert_eq!(inbox.code, 0, "{}", inbox.stderr);
    let line = inbox
        .stdout
        .lines()
        .find(|line| line.contains("MIS-0001"))
        .unwrap_or_else(|| panic!("MIS-0001 not in the inbox: {}", inbox.stdout));
    assert_eq!(line, "waits MIS-0001 held release Ready", "{line}");
    for word in [format!("reason {REASON}"), format!("next {NEXT}")] {
        assert!(
            inbox.stdout.lines().any(|l| l == word),
            "{word}: {}",
            inbox.stdout
        );
    }

    for role in ROLES {
        assert_run_refused(&setup, role);
    }
    // Dry run too: the refusal does not depend on launching.
    let dry = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "reviewer",
        "--lane",
        "full",
        "--dry-run",
    ]);
    let line = dry.assert_one_line_refusal();
    assert!(line.contains(RELEASE), "{line}");

    let released = step(dir, &["mission", "release", "MIS-0001"]);
    assert!(released.stdout.contains("MIS-0001"), "{}", released.stdout);
    let snapshot = current(&setup.repo);
    assert_eq!(snapshot.state, MissionState::Review);
    assert_eq!(snapshot.held, None);
    let inbox = run(dir, &["status"]);
    assert!(!inbox.stdout.contains("MIS-0001"), "{}", inbox.stdout);

    let dry = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "reviewer",
        "--lane",
        "full",
        "--dry-run",
    ]);
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    assert!(
        dry.stdout.contains("MINIFACTORY_ROLE=reviewer"),
        "{}",
        dry.stdout
    );
}

#[test]
fn a_held_done_mission_is_released_to_done() {
    let setup = in_review_setup();
    let dir = &setup.repo.path;
    step_as(dir, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(current(&setup.repo).state, MissionState::Done);
    hold(&setup.repo);
    assert_eq!(current(&setup.repo).state, MissionState::Held);
    assert_eq!(current(&setup.repo).held.unwrap().from, MissionState::Done);
    step(dir, &["mission", "release", "MIS-0001"]);
    let snapshot = current(&setup.repo);
    assert_eq!(snapshot.state, MissionState::Done);
    assert_eq!(snapshot.held, None);
}

#[test]
fn a_held_ready_and_a_held_running_mission_are_released_where_they_were() {
    let setup = Setup::new();
    let dir = &setup.repo.path;
    hold(&setup.repo);
    step(dir, &["mission", "release", "MIS-0001"]);
    assert_eq!(current(&setup.repo).state, MissionState::Ready);
    write_file(dir, "tests/a.rs", "#[test] fn a() {}\n");
    step_as(dir, "coder", &["milestone", "start", "MIL-0001"]);
    assert_eq!(current(&setup.repo).state, MissionState::Running);
    hold(&setup.repo);
    step(dir, &["mission", "release", "MIS-0001"]);
    assert_eq!(current(&setup.repo).state, MissionState::Running);
    // The coder goes on where it was.
    commit_tests(dir);
    step_as(
        dir,
        "coder",
        &["milestone", "tests-written", "MIL-0001", "--files", "tests"],
    );
}

#[test]
fn a_fix_round_is_not_lost_by_a_hold() {
    let setup = in_review_setup();
    let dir = &setup.repo.path;
    step_as(
        dir,
        "reviewer",
        &["review", "not-valid", "MIS-0001", "--finding", "fix this"],
    );
    let before = current(&setup.repo);
    assert_eq!((before.state, before.round), (MissionState::Running, 1));
    hold(&setup.repo);
    step(dir, &["mission", "release", "MIS-0001"]);
    let after = current(&setup.repo);
    assert_eq!((after.state, after.round), (MissionState::Running, 1));
    let dry = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "fixer",
        "--lane",
        "full",
        "--dry-run",
    ]);
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    step_as(dir, "fixer", &["fix", "start", "FIX-0001"]);
}

#[test]
fn a_hold_is_refused_from_draft_problem_and_held_with_nothing_recorded() {
    let repo = Repo::new();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Draft", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    let problem = in_problem(&repo.store(), "In problem");
    let held = {
        let (id, milestones) = mission(&repo.store(), "Soon held", 1);
        to_review(&repo.store(), id, &milestones);
        id
    };
    step(
        &repo.path,
        &["mission", "hold", &held.to_string(), REASON, "--next", NEXT],
    );
    for (id, state) in [
        (MissionId::new(1), "draft"),
        (problem, "problem"),
        (held, "held"),
    ] {
        let before = refs(&repo.path);
        let run = run(
            &repo.path,
            &["mission", "hold", &id.to_string(), REASON, "--next", NEXT],
        );
        let line = run.assert_one_line_error();
        assert!(line.contains(&id.to_string()), "{state}: {line}");
        assert!(line.contains(state), "{state}: {line}");
        assert_eq!(refs(&repo.path), before, "{state} wrote something");
    }
}

#[test]
fn a_release_is_refused_when_the_mission_is_not_held() {
    let setup = Setup::new();
    let before = refs(&setup.repo.path);
    let run = run(&setup.repo.path, &["mission", "release", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("ready"), "{line}");
    assert_eq!(refs(&setup.repo.path), before);
}

#[test]
fn a_release_on_a_mission_that_is_not_held_says_so_in_the_three_forms() {
    // MIS-0001 is ready: `run` takes it, so that is the next step (NB-0209).
    let setup = Setup::new();
    let dir = &setup.repo.path;
    let before = refs(dir);
    let reason = "MIS-0001 is ready, not held: there is nothing to release";
    let plain = run_form(dir, "plain", &["mission", "release", "MIS-0001"]);
    let line = plain.assert_one_line_error();
    assert!(line.contains(reason), "{line}");
    assert!(line.contains("minifactory run MIS-0001"), "{line}");
    assert!(!line.contains("cannot record release"), "{line}");
    let human = run_form(dir, "human", &["mission", "release", "MIS-0001"]);
    assert_eq!(human.code, 1, "{}", human.stderr);
    assert!(
        human.stderr.contains("✗ cannot release MIS-0001"),
        "{}",
        human.stderr
    );
    assert!(human.stderr.contains(reason), "{}", human.stderr);
    assert!(
        human.stderr.contains("→ minifactory run MIS-0001"),
        "{}",
        human.stderr
    );
    let json = run_form(dir, "json", &["mission", "release", "MIS-0001"]);
    assert_eq!(json.code, 1, "{}", json.stderr);
    assert!(json.stderr.contains(reason), "{}", json.stderr);
    assert!(
        json.stderr.contains("minifactory run MIS-0001"),
        "{}",
        json.stderr
    );
    assert_eq!(refs(dir), before);
}

#[test]
fn a_release_on_a_mission_run_does_not_take_points_to_show() {
    // MIS-0002 is a draft, which `run` does not take.
    let setup = Setup::new();
    let dir = &setup.repo.path;
    mission(&setup.repo.store(), "Draft", 1);
    let before = refs(dir);
    let run = run_form(dir, "plain", &["mission", "release", "MIS-0002"]);
    let line = run.assert_one_line_error();
    assert!(
        line.contains("MIS-0002 is draft, not held: there is nothing to release"),
        "{line}"
    );
    assert!(line.contains("minifactory show MIS-0002"), "{line}");
    assert!(!line.contains("minifactory run"), "{line}");
    assert_eq!(refs(dir), before);
}

/// A repository with a done mission, MIS-0001.
fn done_and_problem() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (first, milestones) = mission(&store, "Done", 1);
    to_review(&store, first, &milestones);
    declare(&store, first, vec![Declaration::Valid]);
    repo
}

#[test]
fn a_release_on_a_done_mission_points_to_run_until_its_merge_is_done() {
    // NB-0209: `run` takes a done mission whose merge is to do, as the queue does.
    let repo = done_and_problem();
    let line = run_form(&repo.path, "plain", &["mission", "release", "MIS-0001"])
        .assert_one_line_error()
        .to_owned();
    assert!(
        line.contains("MIS-0001 is done, not held: there is nothing to release"),
        "{line}"
    );
    assert!(line.contains("minifactory run MIS-0001"), "{line}");
    // Merged: nothing is left for `run` to do, and `show` is the next step.
    repo.git(&["commit", "-q", "--allow-empty", "-m", "base"]);
    repo.git(&["branch", "minifactory/MIS-0001"]);
    let line = run_form(&repo.path, "plain", &["mission", "release", "MIS-0001"])
        .assert_one_line_error()
        .to_owned();
    assert!(line.contains("minifactory show MIS-0001"), "{line}");
    assert!(!line.contains("minifactory run"), "{line}");
}

#[test]
fn hold_and_release_are_refused_to_every_agent_role_with_nothing_recorded() {
    let setup = Setup::new();
    let repo = &setup.repo;
    let held_before = refs(&repo.path);
    for role in ROLES {
        let run = run_as(
            &repo.path,
            role,
            &["mission", "hold", "MIS-0001", REASON, "--next", NEXT],
        );
        let line = run.assert_one_line_refusal();
        assert!(line.contains("minifactory mission hold"), "{role}: {line}");
        assert!(line.contains(&format!("agent:{role}")), "{role}: {line}");
        assert_eq!(refs(&repo.path), held_before, "{role} held it");
    }
    hold(repo);
    let held_before = refs(&repo.path);
    for role in ROLES {
        let run = run_as(&repo.path, role, &["mission", "release", "MIS-0001"]);
        let line = run.assert_one_line_refusal();
        assert!(
            line.contains("minifactory mission release"),
            "{role}: {line}"
        );
        assert!(line.contains(&format!("agent:{role}")), "{role}: {line}");
        assert_eq!(refs(&repo.path), held_before, "{role} released it");
    }
    assert_eq!(current(repo).state, MissionState::Held);
}

#[test]
fn a_reason_or_a_next_command_of_more_than_one_line_is_refused_with_nothing_recorded() {
    let setup = Setup::new();
    let repo = &setup.repo;
    let before = refs(&repo.path);
    for (reason, next) in [
        ("first line\nsecond line", NEXT),
        ("first line\r\nsecond line", NEXT),
        (REASON, "minifactory show MIS-0001\nminifactory status"),
        (REASON, "minifactory show\r\nMIS-0001"),
        ("", NEXT),
        (REASON, ""),
    ] {
        let run = run(
            &repo.path,
            &["mission", "hold", "MIS-0001", reason, "--next", next],
        );
        let line = run.assert_one_line_error();
        assert!(line.contains("MIS-0001"), "{reason:?} {next:?}: {line}");
        assert_eq!(
            refs(&repo.path),
            before,
            "{reason:?} {next:?} wrote something"
        );
    }
    assert_eq!(current(repo).state, MissionState::Ready);
    // The next command is required.
    let run = run(&repo.path, &["mission", "hold", "MIS-0001", REASON]);
    assert_ne!(run.code, 0);
    assert_eq!(refs(&repo.path), before);
}

#[test]
fn orchestrate_on_a_held_mission_stops_before_any_session() {
    let setup = in_review_setup();
    hold(&setup.repo);
    let before = refs(&setup.repo.path);
    let run = setup.run(&["run", "MIS-0001"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let line = run
        .stdout
        .lines()
        .find(|line| line.contains("stopped"))
        .unwrap_or_else(|| panic!("no stop line: {}{}", run.stdout, run.stderr));
    assert!(line.contains(REASON), "{line}");
    assert!(
        run.stdout
            .lines()
            .any(|l| l.starts_with("next ") && l.contains(RELEASE)),
        "{}",
        run.stdout
    );
    let error = run.stderr.trim_end().lines().last().unwrap_or_default();
    assert!(error.contains(REASON), "{error}");
    assert!(error.contains(RELEASE), "{error}");
    assert!(!setup.ran(), "a session was launched");
    // No session was recorded and the mission is as it was held.
    assert_eq!(refs(&setup.repo.path), before);
    assert_eq!(current(&setup.repo).state, MissionState::Held);
}

#[test]
fn hold_release_and_the_inbox_item_have_their_json() {
    let setup = in_review_setup();
    let dir = &setup.repo.path;
    let held = run(
        dir,
        &[
            "mission", "hold", "MIS-0001", REASON, "--next", NEXT, "--json",
        ],
    );
    assert_eq!(held.code, 0, "{}", held.stderr);
    let held = held.json();
    assert_eq!(held["id"], "MIS-0001");
    assert_eq!(held["state"], "held");
    assert_eq!(held["mission_state"], "held");
    assert_eq!(held["reason"], REASON);
    assert_eq!(held["next"], NEXT);

    let inbox = run(dir, &["status", "--json"]).json();
    let item = inbox["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == "MIS-0001")
        .unwrap_or_else(|| panic!("MIS-0001 not in {inbox}"));
    assert_eq!(item["state"], "held");
    assert_eq!(item["waits_for"], "release");
    assert_eq!(item["reason"], REASON);
    assert_eq!(item["next"], NEXT);
    assert!(item["since"].is_number(), "{item}");

    let released = run(dir, &["mission", "release", "MIS-0001", "--json"]);
    assert_eq!(released.code, 0, "{}", released.stderr);
    let released = released.json();
    assert_eq!(released["id"], "MIS-0001");
    assert_eq!(released["state"], "review");
    assert_eq!(released["mission_state"], "review");
    assert_eq!(released["round"], Value::from(0));
}
