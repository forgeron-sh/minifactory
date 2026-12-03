//! MIS-0035 milestone 2: `minifactory orchestrate` with no mission, through the binary and
//! the fake agent of `orchestrate` (DEC-0021, DEC-0025).

use std::os::unix::process::CommandExt;
use std::process::Stdio;
use std::time::{Duration, Instant};

use minifactory_model::{Declaration, MilestoneId, MissionId, MissionSnapshot, MissionState};

use crate::common::*;
use crate::orchestrate::{Fx, passing};

const NEXT: &str = "minifactory show MIS-0001";

impl Fx {
    /// The next mission, from a two-milestone plan, made ready when `ready`. Returns its number.
    pub(crate) fn add_mission(&self, ready: bool) -> u32 {
        let before = self.repo.store().list::<MissionId>().unwrap().ids.len();
        let number = u32::try_from(before).unwrap() + 1;
        let outside = self.repo.outside();
        let plan = plan_file(
            &outside,
            &format!("plan-{number}"),
            &plan_text(&format!("Queued {number}"), &[]),
        );
        step(&self.repo.path, &["mission", "new", "--from", &plan]);
        if ready {
            self.validate(number);
        }
        number
    }

    pub(crate) fn validate(&self, number: u32) {
        step(
            &self.repo.path,
            &["mission", "ready", &format!("MIS-{number:04}")],
        );
    }

    pub(crate) fn mission_n(&self, number: u32) -> MissionSnapshot {
        self.repo
            .store()
            .read::<MissionSnapshot>(MissionId::new(number))
            .unwrap()
            .unwrap()
            .snapshot
    }

    pub(crate) fn queue(&self, extra: &[(&str, &str)], args: &[&str]) -> Run {
        let mut command = minifactory(&self.repo.path);
        command.envs(self.envs());
        command.envs(extra.iter().copied());
        command.arg("orchestrate").args(args);
        let output = command.timeout(WAIT).output().unwrap();
        Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    /// The missions a coder started in, in order, as the names of their worktrees.
    pub(crate) fn coders(&self) -> Vec<String> {
        self.log()
            .into_iter()
            .filter(|(what, role, ..)| what == "start" && role == "coder")
            .map(|(_, _, dir, _)| dir.rsplit('/').next().unwrap().to_owned())
            .collect()
    }
}

/// The position of the first line of `run` that holds every word.
fn position(run: &Run, words: &[&str]) -> usize {
    run.stdout
        .lines()
        .position(|line| words.iter().all(|word| line.contains(word)))
        .unwrap_or_else(|| panic!("no line with {words:?} in {}{}", run.stdout, run.stderr))
}

/// The summary line of `mission`: the one that starts with its identifier.
fn summary<'a>(run: &'a Run, mission: &str) -> &'a str {
    run.stdout
        .lines()
        .find(|line| line.starts_with(&format!("mission {mission} ")))
        .unwrap_or_else(|| panic!("no summary of {mission} in {}{}", run.stdout, run.stderr))
}

/// The last line of stderr, the failure a run that merged nothing or not all prints.
fn assert_failed(run: &Run) {
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let error = run.stderr.trim_end().lines().last().unwrap_or_default();
    assert!(error.starts_with("minifactory: orchestrate"), "{error}");
}

#[test]
fn two_ready_missions_are_merged_in_validation_order() {
    let fx = Fx::with(&passing(), false);
    fx.add_mission(false);
    // MIS-0002 is validated first, a second before MIS-0001.
    fx.validate(2);
    std::thread::sleep(Duration::from_millis(1100));
    fx.validate(1);
    let run = fx.queue(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stderr, "");
    assert_eq!(fx.mission_n(1).state, MissionState::Done);
    assert_eq!(fx.mission_n(2).state, MissionState::Done);
    assert_eq!(fx.coders(), ["MIS-0002", "MIS-0001"]);
    assert!(
        position(&run, &["merged MIS-0002 into"]) < position(&run, &["merged MIS-0001 into"]),
        "{}",
        run.stdout
    );
    assert_eq!(summary(&run, "MIS-0002"), "mission MIS-0002 merged");
    assert_eq!(summary(&run, "MIS-0001"), "mission MIS-0001 merged");
    // The summary closes the run.
    assert!(
        position(&run, &["mission MIS-0002 merged"]) > position(&run, &["merged MIS-0001 into"]),
        "{}",
        run.stdout
    );
}

// Not a tie: two validations in one second through the binary would be a flaky test. The
// tie is the unit test `a_tie_on_validation_time_goes_to_the_lower_number`.
#[test]
fn missions_validated_in_number_order_merge_in_number_order() {
    let fx = Fx::new();
    let second = fx.add_mission(true);
    assert_eq!(second, 2);
    let run = fx.queue(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    // Validated in the same second or not, MIS-0001 was validated first.
    assert_eq!(fx.coders(), ["MIS-0001", "MIS-0002"]);
}

#[test]
fn a_mission_whose_ref_the_coder_damaged_is_not_held_and_the_queue_goes_on() {
    let fx = Fx::new();
    fx.add_mission(true);
    let run = fx.queue(&[("AGENT_CODER_1", "corrupt")], &[]);
    assert_failed(&run);
    assert!(
        summary(&run, "MIS-0001").contains("not-held"),
        "{}",
        run.stdout
    );
    // MIS-0002 has its own line, whatever became of it.
    let _ = summary(&run, "MIS-0002");
}

#[test]
fn the_json_of_a_queue_with_a_damaged_mission_has_both_missions_and_not_held_first() {
    let fx = Fx::new();
    fx.add_mission(true);
    let run = fx.queue(&[("AGENT_CODER_1", "corrupt")], &["--json"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    let missions = json["missions"].as_array().unwrap();
    assert_eq!(missions.len(), 2, "{json}");
    assert_eq!(missions[0]["mission"], "MIS-0001", "{json}");
    assert_eq!(missions[0]["result"], "not_held", "{json}");
    assert_eq!(missions[1]["mission"], "MIS-0002", "{json}");
}

#[test]
fn with_json_the_run_prints_one_value() {
    let fx = Fx::new();
    fx.add_mission(true);
    let run = fx.queue(&[], &["--json"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["merged"], true, "{json}");
    let missions = json["missions"].as_array().unwrap();
    assert_eq!(missions.len(), 2, "{json}");
    assert_eq!(missions[0]["mission"], "MIS-0001");
    assert_eq!(missions[0]["result"], "merged");
    assert!(json.get("error").is_none(), "{json}");
}

#[test]
fn a_mission_whose_coder_does_not_move_it_is_held_and_the_next_is_merged() {
    let fx = Fx::new();
    fx.add_mission(true);
    let run = fx.queue(&[("AGENT_CODER_1", "none")], &[]);
    assert_failed(&run);
    let held = fx.mission_n(1);
    assert_eq!(held.state, MissionState::Held);
    let hold = held.held.unwrap();
    assert_eq!(hold.from, MissionState::Ready);
    assert_eq!(hold.reason, "the coder ended without moving the mission");
    assert_eq!(hold.next, NEXT);
    assert_eq!(fx.mission_n(2).state, MissionState::Done);
    assert_eq!(fx.coders(), ["MIS-0001", "MIS-0002"]);
    let line = summary(&run, "MIS-0001");
    assert!(
        line.contains("held the coder ended without moving"),
        "{line}"
    );
    assert_eq!(summary(&run, "MIS-0002"), "mission MIS-0002 merged");
    let inbox = fx.repo.run(&["status"]);
    assert!(
        inbox
            .stdout
            .lines()
            .any(|line| line.starts_with("waits MIS-0001 held ")),
        "MIS-0001 is not in the inbox: {}",
        inbox.stdout
    );
    let reason = inbox
        .stdout
        .lines()
        .find(|line| line.starts_with("reason "))
        .unwrap_or_else(|| panic!("no reason in the inbox: {}", inbox.stdout));
    assert!(
        reason.contains("the coder ended without moving"),
        "{reason}"
    );
    assert!(
        inbox
            .stdout
            .lines()
            .any(|line| line == format!("next {NEXT}")),
        "{}",
        inbox.stdout
    );
}

#[test]
fn a_mission_whose_agent_asks_is_left_waiting_not_held_and_the_next_is_merged() {
    let fx = Fx::new();
    fx.add_mission(true);
    let run = fx.queue(&[("AGENT_CODER_1", "ask")], &[]);
    assert_failed(&run);
    let waiting = fx.mission_n(1);
    assert_eq!(waiting.state, MissionState::Ready);
    assert_eq!(waiting.held, None);
    assert_eq!(fx.mission_n(2).state, MissionState::Done);
    let line = summary(&run, "MIS-0001");
    assert!(line.contains("waiting QST-0001 Which name?"), "{line}");
    assert!(!run.stdout.contains("held"), "{}", run.stdout);
    // The inbox shows the question, and no hold.
    let inbox = fx.repo.run(&["status"]);
    assert!(inbox.stdout.contains("QST-0001"), "{}", inbox.stdout);
    assert!(!inbox.stdout.contains("held"), "{}", inbox.stdout);
}

#[test]
fn a_mission_in_problem_is_left_alone_and_the_next_is_merged() {
    let fx = Fx::new();
    fx.add_mission(true);
    fx.verdicts(&["notvalid", "notvalid", "notvalid", "notvalid"]);
    let run = fx.queue(&[], &[]);
    assert_failed(&run);
    assert_eq!(fx.mission_n(1).state, MissionState::Problem);
    assert_eq!(fx.mission_n(1).held, None);
    // The reviewer's verdicts are used up by the first mission: the second is valid.
    assert_eq!(fx.mission_n(2).state, MissionState::Done);
    assert_eq!(summary(&run, "MIS-0001"), "mission MIS-0001 problem");
}

#[test]
fn a_merge_that_is_refused_holds_the_mission_as_done() {
    let fx = Fx::with(&crate::orchestrate::check("broken", "exit 1"), true);
    let run = fx.queue(&[], &[]);
    assert_failed(&run);
    let held = fx.mission_n(1);
    assert_eq!(held.state, MissionState::Held);
    assert_eq!(held.held.unwrap().from, MissionState::Done);
}

#[test]
fn an_interrupt_ends_the_run_with_nothing_held_and_no_later_mission_started() {
    let fx = Fx::new();
    fx.add_mission(true);
    let trap = fx.state.join("trap");
    let mut command = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"));
    command
        .current_dir(&fx.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(fx.envs())
        .env("AGENT_CODER_1", "hang")
        .arg("orchestrate")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Its own group, as a foreground program of a terminal has.
        .process_group(0);
    let child = command.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !trap.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(trap.exists(), "the session never started");
    let sent = std::process::Command::new("kill")
        .args(["-INT", "--", &format!("-{}", child.id())])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = wait_with_deadline(
        child,
        "an_interrupt_ends_the_run_with_nothing_held_and_no_later_mission_started",
        WAIT,
    );
    let run = Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    };
    assert_failed(&run);
    assert_eq!(fx.coders(), ["MIS-0001"]);
    assert_eq!(fx.launched(), ["coder"]);
    for number in [1, 2] {
        let mission = fx.mission_n(number);
        assert_eq!(mission.state, MissionState::Ready, "MIS-{number:04}");
        assert_eq!(mission.held, None);
    }
    assert!(
        summary(&run, "MIS-0001").contains("interrupted"),
        "{}",
        run.stdout
    );
    assert_eq!(summary(&run, "MIS-0002"), "mission MIS-0002 not-reached");
    assert!(!fx.repo.run(&["status"]).stdout.contains("held"));
}

#[test]
fn a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted() {
    // The helper signals the group the moment the coder's `run` is gone, as the coder that
    // moved nothing ends: the orchestrator is then deciding to hold it. Before the hold is
    // written the signal stops it; once it is written, the summary says both. In neither
    // case does the second mission start.
    for signal in ["INT", "TERM", "HUP"] {
        let fx = Fx::new();
        fx.add_mission(true);
        let output = output_with_deadline(
            std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
                .current_dir(&fx.repo.path)
                .env_remove("MINIFACTORY_ROLE")
                .env_remove("MINIFACTORY_SESSION")
                .envs(fx.envs())
                .env("AGENT_CODER_1", "none")
                .env("AGENT_SIGNAL_ROLE", "coder")
                .env("AGENT_SIGNAL", signal)
                .arg("orchestrate")
                .process_group(0),
            "a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted",
            WAIT,
        );
        let run = Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        };
        let what = format!("{signal} as the coder ends");
        assert_failed(&run);
        assert_eq!(fx.coders(), ["MIS-0001"], "{what}");
        let second = fx.mission_n(2);
        assert_eq!(second.state, MissionState::Ready, "{what}");
        assert_eq!(second.held, None, "{what}");
        let first = fx.mission_n(1);
        let line = summary(&run, "MIS-0001");
        let second_line = summary(&run, "MIS-0002");
        if first.held.is_some() {
            // The hold was written before the signal was seen. Three outcomes are right.
            // The signal is seen in the same step (`held then-interrupted`): the second
            // mission is not reached. Or the signal is seen after `run_queue` records the
            // hold (`then.push(watch.raised())`) and before the next turn reads it again
            // (`interrupted = interrupted || watch.raised()`): the line is a plain `held`
            // and the loop stops before the second mission, which is not reached. Or neither
            // read sees it: the second mission's turn comes and its first step is stopped,
            // so it is `interrupted`, with no coder. Under load the middle one happens.
            if line.contains("held then-interrupted") {
                assert_eq!(second_line, "mission MIS-0002 not-reached", "{what}");
            } else {
                assert!(line.starts_with("mission MIS-0001 held "), "{what}: {line}");
                assert!(
                    second_line == "mission MIS-0002 not-reached"
                        || second_line == "mission MIS-0002 interrupted",
                    "{what}: {second_line}"
                );
            }
        } else {
            assert_eq!(first.state, MissionState::Ready, "{what}");
            assert!(line.contains("interrupted"), "{what}: {line}");
            assert!(!line.contains("held"), "{what}: {line}");
            assert_eq!(second_line, "mission MIS-0002 not-reached", "{what}");
        }
    }
}

#[test]
fn held_and_draft_missions_are_not_taken() {
    let fx = Fx::new();
    // MIS-0001 is ready and held by the human; MIS-0002 stays a draft; MIS-0003 is ready.
    step(
        &fx.repo.path,
        &[
            "mission",
            "hold",
            "MIS-0001",
            "by hand",
            "--next",
            "mission release MIS-0001",
        ],
    );
    fx.add_mission(false);
    fx.add_mission(true);
    let run = fx.queue(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(fx.coders(), ["MIS-0003"]);
    assert_eq!(fx.mission_n(1).state, MissionState::Held);
    assert_eq!(fx.mission_n(2).state, MissionState::Draft);
    assert_eq!(fx.mission_n(3).state, MissionState::Done);
    assert!(!run.stdout.contains("MIS-0001"), "{}", run.stdout);
    assert!(!run.stdout.contains("MIS-0002"), "{}", run.stdout);
}

#[test]
fn an_empty_queue_prints_nothing_to_orchestrate_and_exits_0() {
    // A draft mission only.
    let fx = Fx::with(&passing(), false);
    let run = fx.queue(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "queue empty\n");
    assert_eq!(run.stderr, "");
    assert!(fx.launched().is_empty());
}

#[test]
fn orchestrate_takes_no_mission() {
    let fx = Fx::new();
    fx.add_mission(true);
    let run = fx.queue(&[], &["MIS-0002"]);
    run.assert_usage_error();
    assert!(fx.coders().is_empty());
    assert_eq!(fx.mission_n(1).state, MissionState::Ready);
    assert_eq!(fx.mission_n(2).state, MissionState::Ready);
}

// MIS-0061 milestone 2: the queue is read again after each mission.

#[test]
fn a_mission_validated_while_the_run_goes_is_carried_too() {
    let fx = Fx::new();
    fx.add_mission(false);
    // The coder of MIS-0001 waits for the file `go`, so the run is on its first mission.
    let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&fx.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(fx.envs())
        .env("AGENT_CODER_1", "gate")
        .arg("orchestrate")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    while fx.coders().is_empty() {
        assert!(Instant::now() < deadline, "the coder did not start");
        std::thread::sleep(Duration::from_millis(20));
    }
    fx.validate(2);
    std::fs::write(fx.state.join("go"), "").unwrap();
    let output = wait_with_deadline(
        child,
        "a_mission_validated_while_the_run_goes_is_carried_too",
        WAIT,
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{stdout}{stderr}");
    assert_eq!(fx.coders(), ["MIS-0001", "MIS-0002"]);
    assert_eq!(fx.mission_n(1).state, MissionState::Done);
    assert_eq!(fx.mission_n(2).state, MissionState::Done);
    assert!(stdout.contains("mission MIS-0002 merged"), "{stdout}");
}

#[test]
fn a_mission_a_stop_left_ready_is_not_carried_again() {
    // The coder damages the mission's ref: the hold cannot be written, the mission stays
    // as it is, and the run must not take it again.
    let fx = Fx::new();
    let run = fx.queue(&[("AGENT_CODER_1", "corrupt")], &[]);
    assert_failed(&run);
    assert_eq!(fx.coders(), ["MIS-0001"]);
}

// MIS-0056 milestone 3: a done mission whose branch is merged is not carried again.

/// `minifactory view --all` for the one project of `fx`, as its line.
fn overview_line(fx: &Fx) -> String {
    let projects = fx.xdg.join("minifactory/projects.toml");
    std::fs::write(
        &projects,
        format!(
            "[[projects]]\nname = \"fx\"\npath = \"{}\"\n",
            fx.repo.path.display()
        ),
    )
    .unwrap();
    let mut command = minifactory(&fx.repo.outside());
    command.envs(fx.envs()).args(["view", "--all"]);
    let output = command.timeout(WAIT).output().unwrap();
    assert!(output.status.success(), "{:?}", output);
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn two_merged_missions_are_not_carried_again_and_overview_counts_none_queued() {
    let fx = Fx::with(&passing(), false);
    fx.add_mission(false);
    fx.validate(1);
    fx.validate(2);
    assert!(overview_line(&fx).contains("queued 2"));
    let run = fx.queue(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let coders = fx.coders();
    let again = fx.queue(&[], &[]);
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
    assert_eq!(again.stdout, "queue empty\n");
    assert!(!again.stdout.contains("carrying"), "{}", again.stdout);
    assert_eq!(fx.coders(), coders, "nothing was launched again");
    assert!(
        overview_line(&fx).contains("queued 0"),
        "{}",
        overview_line(&fx)
    );
}

#[test]
fn a_done_mission_whose_branch_has_a_commit_the_base_lacks_is_queued_and_merged() {
    let fx = Fx::with(&passing(), false);
    let number = fx.add_mission(false);
    assert_eq!(number, 2);
    let store = fx.repo.store();
    let milestones = vec![MilestoneId::new(3), MilestoneId::new(4)];
    to_review(&store, MissionId::new(2), &milestones);
    declare(&store, MissionId::new(2), vec![Declaration::Valid]);
    let added = fx.repo.run(&["worktree", "MIS-0002"]);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let wt = fx
        .repo
        .path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0002");
    write_file(&wt, "work.txt", "work\n");
    git(&wt, &["add", "work.txt"]);
    git(&wt, &["commit", "-q", "-m", "work"]);
    assert!(
        overview_line(&fx).contains("queued 1"),
        "{}",
        overview_line(&fx)
    );
    let run = fx.queue(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert!(run.stdout.contains("carrying MIS-0002"), "{}", run.stdout);
    assert!(
        run.stdout.contains("merged MIS-0002 into"),
        "{}",
        run.stdout
    );
    assert!(fx.repo.path.join("work.txt").is_file());
    assert!(
        overview_line(&fx).contains("queued 0"),
        "{}",
        overview_line(&fx)
    );
}
