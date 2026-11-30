//! MIS-0061 milestone 1: `minifactory run <MIS-ID>...` carries missions, and
//! `run <MIS-ID> --step` takes one phase (DEC-0040), through the binary and the fake agent
//! of `orchestrate`.

use minifactory_model::MissionState;

use crate::common::*;
use crate::orchestrate::{Fx, passing};

const NEXT_STEP: &str = "next: minifactory run MIS-0001 --step";

/// The lines of `run` that start with `next:`.
fn next_lines(run: &Run) -> Vec<&str> {
    run.stdout
        .lines()
        .filter(|line| line.starts_with("next:"))
        .collect()
}

#[test]
fn step_goes_coder_then_reviewer_then_merge() {
    let fx = Fx::new();
    let before = fx.base_tip();

    // The coder's phase: one session, then the reviewer is next.
    let run = fx.run_mission(&[], &["--step"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(next_lines(&run), [NEXT_STEP], "{}", run.stdout);
    assert_eq!(fx.launched(), ["coder"]);
    assert_eq!(fx.mission().state, MissionState::Review);
    assert_eq!(fx.base_tip(), before);

    // The reviewer's phase: one session, then the merge is next.
    let run = fx.run_mission(&[], &["--step"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(next_lines(&run), [NEXT_STEP], "{}", run.stdout);
    assert_eq!(fx.launched(), ["coder", "reviewer"]);
    assert_eq!(fx.mission().state, MissionState::Done);
    assert_eq!(fx.base_tip(), before, "the merge is a phase of its own");

    // The merge: no session, the base moves, and nothing comes after.
    let run = fx.run_mission(&[], &["--step"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout.contains("merged MIS-0001 into"),
        "{}",
        run.stdout
    );
    assert_eq!(next_lines(&run), Vec::<&str>::new(), "{}", run.stdout);
    assert_eq!(fx.launched(), ["coder", "reviewer"]);
    assert_ne!(fx.base_tip(), before, "the base did not advance");
}

#[test]
fn step_on_a_fix_round_launches_the_fixer() {
    let fx = Fx::new();
    fx.verdicts(&["notvalid", "valid"]);
    for _ in 0..3 {
        let run = fx.run_mission(&[], &["--step"]);
        assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
        assert_eq!(next_lines(&run), [NEXT_STEP], "{}", run.stdout);
    }
    assert_eq!(fx.launched(), ["coder", "reviewer", "fixer"]);
    assert_eq!(fx.mission().state, MissionState::Review);
}

#[test]
fn step_resumes_a_coder_whose_milestones_are_under_way() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "half")], &["--step"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(next_lines(&run), [NEXT_STEP], "{}", run.stdout);
    assert_eq!(fx.mission().state, MissionState::Running);
    assert_eq!(fx.mission().round, 0);

    // The same command resumes the coder, and the mission goes to review.
    let run = fx.run_mission(&[("AGENT_CODER", "rest")], &["--step"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(next_lines(&run), [NEXT_STEP], "{}", run.stdout);
    assert_eq!(fx.launched(), ["coder", "coder"]);
    assert_eq!(fx.mission().state, MissionState::Review);
}

#[test]
fn step_names_the_humans_command_when_the_next_phase_is_theirs() {
    let fx = Fx::new();
    fx.verdicts(&["notvalid", "notvalid", "notvalid", "notvalid"]);
    // The coder, then a review and a fix for each of the three rounds, then the last review.
    let mut last = fx.run_mission(&[], &["--step"]);
    for _ in 0..7 {
        assert_eq!(next_lines(&last), [NEXT_STEP], "{}", last.stdout);
        last = fx.run_mission(&[], &["--step"]);
    }
    // The review that ended the last round put the mission in problem: its phase ran, so
    // the exit is 0, and the next command is the human's.
    assert_eq!(last.code, 0, "{}{}", last.stdout, last.stderr);
    assert_eq!(fx.mission().state, MissionState::Problem);
    assert!(
        last.stdout
            .contains("next: minifactory mission resolve MIS-0001 done|abandoned"),
        "{}",
        last.stdout
    );
    assert!(!last.stdout.contains("--step"), "{}", last.stdout);
    // Taking the step again finds nothing for an agent: a stop, exit 1, the same command.
    let again = fx.run_mission(&[], &["--step"]);
    assert_eq!(again.code, 1, "{}{}", again.stdout, again.stderr);
    assert!(
        again
            .stdout
            .contains("next: minifactory mission resolve MIS-0001 done|abandoned"),
        "{}",
        again.stdout
    );
}

#[test]
fn step_with_json_prints_one_value_with_the_next_phase() {
    let fx = Fx::new();
    let run = fx.run_mission(&[], &["--step", "--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["mission"], "MIS-0001");
    assert_eq!(json["merged"], false);
    assert_eq!(json["next"], "minifactory run MIS-0001 --step", "{json}");
    assert_eq!(json["stop"], serde_json::Value::Null, "{json}");
}

#[test]
fn step_stops_when_the_session_does_not_move_the_mission() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "none")], &["--step"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout
            .contains("the coder ended without moving the mission"),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("minifactory board MIS-0001"));
    assert_eq!(fx.launched(), ["coder"]);
}

#[test]
fn step_on_a_draft_launches_nothing_and_names_the_humans_command() {
    let fx = Fx::with(&passing(), false);
    let run = fx.run_mission(&[], &["--step"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout.contains("minifactory mission ready MIS-0001"),
        "{}",
        run.stdout
    );
    assert!(fx.launched().is_empty());
}

#[test]
fn step_takes_exactly_one_mission() {
    let fx = Fx::new();
    fx.add_mission(true);
    let two = fx.run_mission_ids(&["MIS-0001", "MIS-0002", "--step"]);
    assert_eq!(two.code, 2, "{}{}", two.stdout, two.stderr);
    assert!(two.stderr.contains("--step"), "{}", two.stderr);
    let none = fx.run_mission_ids(&["--step"]);
    assert_eq!(none.code, 2, "{}{}", none.stdout, none.stderr);
    assert!(fx.launched().is_empty());
}

#[test]
fn run_takes_several_missions_in_the_order_given() {
    let fx = Fx::with(&passing(), false);
    fx.add_mission(false);
    fx.validate(1);
    fx.validate(2);
    // The order given, not the numbers: MIS-0002 first.
    let run = fx.run_mission_ids(&["MIS-0002", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(fx.coders(), ["MIS-0002", "MIS-0001"]);
    assert_eq!(fx.mission_n(1).state, MissionState::Done);
    assert_eq!(fx.mission_n(2).state, MissionState::Done);
    let first = run.stdout.find("merged MIS-0002 into").unwrap();
    let second = run.stdout.find("merged MIS-0001 into").unwrap();
    assert!(first < second, "{}", run.stdout);
}

#[test]
fn a_stop_on_one_mission_ends_the_run_and_the_next_is_not_launched() {
    let fx = Fx::with(&passing(), false);
    fx.add_mission(false);
    fx.validate(1);
    fx.validate(2);
    let run = fx.run_mission_ids_with(&[("AGENT_CODER_1", "none")], &["MIS-0001", "MIS-0002"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout
            .contains("the coder ended without moving the mission"),
        "{}",
        run.stdout
    );
    assert_eq!(fx.coders(), ["MIS-0001"]);
    assert_eq!(fx.mission_n(2).state, MissionState::Ready);
}

#[test]
fn run_with_several_missions_with_json_prints_one_value() {
    let fx = Fx::with(&passing(), false);
    fx.add_mission(false);
    fx.validate(1);
    fx.validate(2);
    let run = fx.run_mission_ids(&["MIS-0001", "MIS-0002", "--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["merged"], true, "{json}");
    assert_eq!(json["missions"].as_array().unwrap().len(), 2, "{json}");
    assert_eq!(json["missions"][1]["mission"], "MIS-0002", "{json}");
}

#[test]
fn dry_run_prints_the_next_phase_and_launches_nothing() {
    let fx = Fx::new();
    let run = fx.run_mission(&[], &["--dry-run"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(run.stdout.contains("command: /bin/sh"), "{}", run.stdout);
    assert!(run.stdout.contains("coder"), "{}", run.stdout);
    // Run from the main tree, a dry run does not say the worktree is missing.
    assert_eq!(run.stderr, "");
    assert!(fx.launched().is_empty());
    assert!(fx.sessions().is_empty());
    assert_eq!(fx.mission().state, MissionState::Ready);
    // `--step` does the same.
    let step = fx.run_mission(&[], &["--step", "--dry-run"]);
    assert_eq!(step.stdout, run.stdout);
}

#[test]
fn dry_run_of_a_done_mission_prints_the_merge() {
    let fx = Fx::new();
    fx.run_mission(&[], &["--step"]);
    fx.run_mission(&[], &["--step"]);
    let before = fx.base_tip();
    let run = fx.run_mission(&[], &["--dry-run"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout.contains("minifactory merge MIS-0001"),
        "{}",
        run.stdout
    );
    assert_eq!(fx.base_tip(), before);
}

#[test]
fn dry_run_of_a_mission_nobody_can_run_says_why() {
    let fx = Fx::with(&passing(), false);
    let run = fx.run_mission(&[], &["--dry-run"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout.contains("minifactory mission ready MIS-0001"),
        "{}",
        run.stdout
    );
}

#[test]
fn the_old_forms_are_refused() {
    let fx = Fx::new();
    // `run <MIS-ID> <role>`: the role is no mission.
    let run = fx.run_mission_ids(&["MIS-0001", "coder"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert!(fx.launched().is_empty());
    assert_eq!(fx.mission().state, MissionState::Ready);
}
