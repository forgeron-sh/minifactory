//! MIS-0061 milestone 1: `minifactory run <MIS-ID>...` carries missions, and
//! `run <MIS-ID> --step` takes one phase (DEC-0040), through the binary and the fake agent
//! of `orchestrate`.

use minifactory_model::MissionState;

use crate::common::*;
use crate::orchestrate::{Fx, passing};

const NEXT_STEP: &str = "next minifactory run MIS-0001 --step";

/// The lines of `run` that start with `next`.
fn next_lines(run: &Run) -> Vec<&str> {
    run.stdout
        .lines()
        .filter(|line| line.starts_with("next "))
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
            .contains("next minifactory mission resolve MIS-0001 done|abandoned"),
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
            .contains("next minifactory mission resolve MIS-0001 done|abandoned"),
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
    assert!(run.stdout.contains("minifactory show MIS-0001"));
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
        run.stdout.contains("minifactory run MIS-0001 --step"),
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
    // A malformed identifier is a usage error (DEC-0053).
    assert_eq!(run.code, 2, "{}{}", run.stdout, run.stderr);
    assert!(fx.launched().is_empty());
    assert_eq!(fx.mission().state, MissionState::Ready);
}

const HOLD_REASON: &str = "the merge stopped on a check";
const RELEASE: &str = "minifactory mission release MIS-0001";
const RERUN: &str = "minifactory run MIS-0001";

/// A mission the human held, and `run` of it with `args` in the form `env` asks for.
fn run_held(env: &[(&str, &str)], args: &[&str]) -> (Fx, Run) {
    let fx = Fx::new();
    step(
        &fx.repo.path,
        &["mission", "hold", "MIS-0001", HOLD_REASON, "--next", RERUN],
    );
    let before = fx.sessions().len();
    let run = fx.run_mission(env, args);
    assert_eq!(fx.sessions().len(), before, "a session was launched");
    assert_eq!(fx.mission().state, MissionState::Held, "the hold was left");
    (fx, run)
}

/// The three commands that meet a held mission: `run`, `run --step` and the launch of a
/// role by hand.
fn held_commands() -> [&'static [&'static str]; 3] {
    [&[], &["--step"], &["--launch", "coder"]]
}

#[test]
fn a_held_mission_says_it_is_held_before_the_reason_in_the_human_form() {
    for args in held_commands() {
        let (_, run) = run_held(&[("MINIFACTORY_FORM", "human"), ("NO_COLOR", "1")], args);
        assert_ne!(run.code, 0, "{args:?}: {}{}", run.stdout, run.stderr);
        let held = format!("MIS-0001 is held: {HOLD_REASON}");
        let lines: Vec<&str> = run.stderr.lines().collect();
        let at = lines
            .iter()
            .position(|line| line.trim() == held)
            .unwrap_or_else(|| panic!("{args:?}: no `{held}` line: {}", run.stderr));
        let next = lines.get(at + 1).unwrap_or(&"").trim();
        assert!(
            next.starts_with(&format!("→ {RELEASE}")) && next.contains(RERUN),
            "{args:?}: {next}"
        );
    }
}

#[test]
fn a_held_mission_has_held_as_the_first_word_after_its_identifier_in_the_plain_form() {
    for args in held_commands() {
        let (_, run) = run_held(&[("MINIFACTORY_FORM", "plain")], args);
        assert_ne!(run.code, 0, "{args:?}: {}{}", run.stdout, run.stderr);
        let held = format!("MIS-0001 held: {HOLD_REASON}");
        let error = run.stderr.trim_end().lines().last().unwrap_or_default();
        assert!(error.contains(&held), "{args:?}: {error}");
        assert!(
            error.contains(&format!("fix: {RELEASE}")) && error.contains(RERUN),
            "{args:?}: {error}"
        );
        // `run` and `run --step` also say it on stdout, as a stop.
        if !args.contains(&"--launch") {
            assert!(
                run.stdout.contains(&format!("stopped {held}")),
                "{args:?}: {}",
                run.stdout
            );
            let next = run
                .stdout
                .lines()
                .find(|line| line.starts_with(&format!("next {RELEASE}")))
                .unwrap_or_else(|| panic!("{args:?}: no next line: {}", run.stdout));
            assert!(next.contains(RERUN), "{args:?}: {next}");
        }
    }
}

#[test]
fn a_held_mission_says_it_is_held_first_in_the_json_form() {
    for args in held_commands() {
        let mut with_json = args.to_vec();
        with_json.push("--json");
        let (_, run) = run_held(&[], &with_json);
        assert_ne!(run.code, 0, "{args:?}: {}{}", run.stdout, run.stderr);
        let held = format!("MIS-0001 held: {HOLD_REASON}");
        let text = format!("{}{}", run.stdout, run.stderr);
        assert!(text.contains(&held), "{args:?}: {text}");
        assert!(
            text.contains(RELEASE) && text.contains(RERUN),
            "{args:?}: {text}"
        );
        assert!(
            !text.contains("it is held"),
            "{args:?}: the old wording: {text}"
        );
    }
}

/// What a terminal shows of `text` written to it: each erase (`ESC [ n A ESC [ J`) takes
/// back the last `n` rows, as the live screen draws in place.
fn visible_rows(text: &str) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut rest = text.replace("\r\n", "\n");
    while !rest.is_empty() {
        let erase = rest
            .find("\u{1b}[")
            .filter(|at| rest[*at..].contains("A\u{1b}[J"));
        let (head, tail) = match erase {
            Some(at) => (rest[..at].to_owned(), Some(rest[at + 2..].to_owned())),
            None => (rest.clone(), None),
        };
        rows.extend(head.lines().map(str::to_owned));
        match tail {
            Some(after) => {
                let count: usize = after
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect::<String>()
                    .parse()
                    .unwrap_or(0);
                let keep = rows.len().saturating_sub(count);
                rows.truncate(keep);
                rest = after
                    .split_once("A\u{1b}[J")
                    .map_or_else(String::new, |(_, after)| after.to_owned());
            }
            None => break,
        }
    }
    rows
}

/// How many rows of `rows` are the title line of `id`: its identifier, two spaces, the title.
fn title_rows(rows: &[String], id: &str, title: &str) -> usize {
    rows.iter()
        .filter(|row| row.trim_end() == format!("{id}  {title}"))
        .count()
}

/// NB-0221: a run that carries two missions shows each title line once.
#[test]
fn carrying_two_missions_prints_each_title_line_once() {
    // The plain form has no screen: each mission is announced once and no title repeats.
    let fx = Fx::with(&passing(), false);
    fx.add_mission(false);
    fx.validate(1);
    fx.validate(2);
    let titles = [
        ("MIS-0001", fx.mission_n(1).mission.title.clone()),
        ("MIS-0002", fx.mission_n(2).mission.title.clone()),
    ];
    let run = fx.run_mission_ids_with(&[("MINIFACTORY_FORM", "plain")], &["MIS-0001", "MIS-0002"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let rows: Vec<String> = run.stdout.lines().map(str::to_owned).collect();
    for (id, title) in &titles {
        assert_eq!(
            rows.iter()
                .filter(|row| **row == format!("carrying {id}"))
                .count(),
            1,
            "{}",
            run.stdout
        );
        assert!(title_rows(&rows, id, title) <= 1, "{}", run.stdout);
    }

    // The human form on a terminal draws the screen in place: after each erase, one title
    // line is left for each mission. A terminal is made by `script`; without it, the
    // plain half above is all this test can check.
    let probe = std::process::Command::new("script")
        .arg("--version")
        .output();
    if probe.is_err() {
        eprintln!("`script` is not installed: the human form was not checked");
        return;
    }
    let fx = Fx::with(&passing(), false);
    fx.add_mission(false);
    fx.validate(1);
    fx.validate(2);
    let bin = assert_cmd::cargo::cargo_bin("minifactory");
    let mut command = std::process::Command::new("script");
    command
        .current_dir(&fx.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(fx.envs())
        .env("MINIFACTORY_FORM", "human")
        .env("TERM", "xterm")
        .env("NO_COLOR", "1")
        .args([
            "-qec",
            &format!(
                "stty cols 100 rows 40; {} run MIS-0001 MIS-0002",
                bin.display()
            ),
            "/dev/null",
        ]);
    let output = command.output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    let rows = visible_rows(&text);
    assert!(
        rows.iter().any(|row| row.contains("merged MIS-0002")),
        "{rows:#?}"
    );
    for (id, title) in &titles {
        assert_eq!(title_rows(&rows, id, title), 1, "{rows:#?}");
    }
}
