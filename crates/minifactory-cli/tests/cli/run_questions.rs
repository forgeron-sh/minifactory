//! MIS-0025: a session whose agent asked ends waiting, its role waits for the answer,
//! and the next session of the role gets the answered questions (DEC-0017).

use std::path::{Path, PathBuf};

use minifactory_model::{Ending, Session, SessionEnd, SessionId};

use crate::common::*;
use crate::run::{CODER, PROMPT, Setup};

/// An agent that touches `AGENT_MARK`, writes its environment to `AGENT_ENV`, asks
/// `AGENT_ASK1` then `AGENT_ASK2` through `AGENT_BIN`, with `--blocking false` when
/// `AGENT_NONBLOCKING1` or `AGENT_NONBLOCKING2` is set, and exits with `AGENT_EXIT`.
const ASKING: &str = r#"
if [ -n "$AGENT_MARK" ]; then : > "$AGENT_MARK"; fi
if [ -n "$AGENT_ENV" ]; then env > "$AGENT_ENV"; fi
FREE1=""; if [ -n "$AGENT_NONBLOCKING1" ]; then FREE1="--blocking false"; fi
FREE2=""; if [ -n "$AGENT_NONBLOCKING2" ]; then FREE2="--blocking false"; fi
if [ -n "$AGENT_ASK1" ]; then "$AGENT_BIN" question ask "$AGENT_ASK1" $FREE1 >/dev/null || exit 90; fi
if [ -n "$AGENT_ASK2" ]; then "$AGENT_BIN" question ask "$AGENT_ASK2" $FREE2 >/dev/null || exit 91; fi
exit "${AGENT_EXIT:-0}"
"#;

/// The setup of `run`'s tests, launching the asking agent.
fn asking() -> Setup {
    let setup = Setup::new();
    let agent = setup.repo.outside().join("asking.sh");
    std::fs::write(&agent, ASKING).unwrap();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\n",
        path(&agent)
    ));
    setup
}

fn path(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn bin() -> PathBuf {
    assert_cmd::cargo::cargo_bin("minifactory")
}

/// `run` with `args`, the agent given `envs` and the binary it asks with.
fn launch(setup: &Setup, envs: &[(&str, &str)], args: &[&str]) -> Run {
    let bin = bin();
    let mut all = vec![("AGENT_BIN", path(&bin))];
    all.extend_from_slice(envs);
    setup.run_with(&setup.repo.path, None, &all, args)
}

/// `run` of the coder on MIS-0001 whose agent asks `questions`, which must succeed.
fn ask_and_exit(setup: &Setup, questions: &[&str]) {
    let names = ["AGENT_ASK1", "AGENT_ASK2"];
    let envs: Vec<(&str, &str)> = names
        .iter()
        .copied()
        .zip(questions.iter().copied())
        .collect();
    let run = launch(setup, &envs, &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
}

/// `run`'s own JSON value: the last line, after whatever the agent printed.
fn last_json(run: &Run) -> serde_json::Value {
    serde_json::from_str(run.stdout.lines().last().unwrap()).unwrap()
}

fn session(setup: &Setup, number: u32) -> Session {
    let id: SessionId = format!("SES-{number:04}").parse().unwrap();
    setup
        .repo
        .store()
        .read::<Session>(id)
        .unwrap()
        .unwrap()
        .snapshot
}

fn end_of(session: &Session) -> Option<Ending> {
    match session.end {
        Some(SessionEnd::Ended { how, .. }) => Some(how),
        Some(SessionEnd::Lost { .. }) | None => None,
    }
}

/// The text of `show` for `id`, run as the human.
fn show(setup: &Setup, id: &str) -> String {
    let shown = run(&setup.repo.path, &["show", id]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    shown.stdout
}

// Milestone 1: the waiting end.

#[test]
fn an_agent_that_asks_and_exits_ends_waiting() {
    for code in [0, 3] {
        let setup = asking();
        let exit = code.to_string();
        let mut args = CODER.to_vec();
        args.push("--json");
        let run = launch(
            &setup,
            &[("AGENT_ASK1", "Which name?"), ("AGENT_EXIT", &exit)],
            &args,
        );
        assert_eq!(run.code, code, "{}", run.stderr);
        assert_eq!(run.stderr, "", "{code}");
        assert_eq!(
            last_json(&run)["status"],
            "waiting",
            "{code}: {}",
            run.stdout
        );
        assert_eq!(end_of(&session(&setup, 1)), Some(Ending::Waiting), "{code}");
        let shown = show(&setup, "SES-0001");
        assert!(
            shown.lines().any(|line| line == "end ended how waiting"),
            "{code}: {shown}"
        );
        let listed = run_list(&setup);
        assert!(listed.contains("SES-0001"), "{listed}");
    }
}

fn run_list(setup: &Setup) -> String {
    let listed = run(&setup.repo.path, &["list", "sessions"]);
    assert_eq!(listed.code, 0, "{}", listed.stderr);
    listed.stdout
}

#[test]
fn an_agent_that_asks_nothing_still_ends_exited() {
    let setup = asking();
    let mut args = CODER.to_vec();
    args.push("--json");
    let run = launch(&setup, &[], &args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(last_json(&run)["status"], 0, "{}", run.stdout);
    assert_eq!(
        end_of(&session(&setup, 1)),
        Some(Ending::Exited { code: 0 })
    );
    let shown = show(&setup, "SES-0001");
    assert!(
        shown
            .lines()
            .any(|line| line == "end ended how exited code 0"),
        "{shown}"
    );
    assert!(!shown.contains("waiting"), "{shown}");
}

// Milestone 2: the role waits for the answer.

/// A refused `run`: exit 1, one line naming QST-0001 and its first line, and nothing
/// written, the agent not launched.
fn refused_for_qst1(setup: &Setup, args: &[&str]) {
    forget_mark(&setup.mark);
    let before = state_of(&setup.repo.path);
    let run = launch(setup, &[], args);
    let line = run.assert_one_line_error();
    assert!(line.contains("QST-0001"), "{args:?}: {line}");
    assert!(line.contains("Which name?"), "{args:?}: {line}");
    assert!(!line.contains("over two lines"), "{args:?}: {line}");
    assert!(!line.contains("QST-0002"), "{args:?}: {line}");
    assert!(
        line.contains("minifactory answer QST-0001"),
        "{args:?}: {line}"
    );
    assert_eq!(
        state_of(&setup.repo.path),
        before,
        "{args:?} wrote something"
    );
    assert!(!setup.ran(), "{args:?} launched the agent");
}

#[test]
fn an_open_question_refuses_its_role_on_its_mission() {
    let setup = asking();
    ask_and_exit(&setup, &["Which name?\nover two lines", "Which colour?"]);
    let mut dry = CODER.to_vec();
    dry.push("--dry-run");
    refused_for_qst1(&setup, &CODER);
    refused_for_qst1(&setup, &dry);
    // Checked before the configuration is read.
    setup.config("not = [toml");
    refused_for_qst1(&setup, &CODER);
    refused_for_qst1(&setup, &dry);
}

#[test]
fn a_question_does_not_block_another_role_or_mission() {
    let setup = asking();
    let store = setup.repo.store();
    let (second, _) = mission(&store, "Second", 1);
    declare(
        &store,
        second,
        vec![minifactory_model::Declaration::Validate],
    );
    ask_and_exit(&setup, &["Which name?"]);

    forget_mark(&setup.mark);
    let run = launch(&setup, &[], &["run", "MIS-0002", "--launch", "coder"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());

    // MIS-0001 to review: the reviewer's turn, with the coder's question still open.
    write_file(&setup.repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&setup.repo.path, "MIL-0001", "tests");
    run_milestone(&setup.repo.path, "MIL-0002", "tests");
    forget_mark(&setup.mark);
    let run = launch(&setup, &[], &["run", "MIS-0001", "--launch", "reviewer"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
}

#[test]
fn an_answered_question_unblocks_its_role() {
    let setup = asking();
    ask_and_exit(&setup, &["Which name?"]);
    refused_for_qst1(&setup, &CODER);
    let answered = run(&setup.repo.path, &["answer", "QST-0001", "This one"]);
    assert_eq!(answered.code, 0, "{}", answered.stderr);
    let run = launch(&setup, &[], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
    assert_eq!(
        end_of(&session(&setup, 2)),
        Some(Ending::Exited { code: 0 })
    );
}

/// MIS-0191 milestone 2: the author answers from the record, with its reference.
#[test]
fn the_author_answering_from_the_record_unblocks_the_coder() {
    let setup = asking();
    ask_and_exit(&setup, &["Which name?"]);
    refused_for_qst1(&setup, &CODER);
    let args = [
        "question",
        "answer",
        "QST-0001",
        "This one",
        "--from-record",
        "DEC-0017",
    ];
    // Neither the coder nor the human answers from the record.
    for role in ["coder", "reviewer"] {
        let refused = run_as(&setup.repo.path, role, &args);
        assert_eq!(refused.code, 3, "{role}: {}", refused.stderr);
    }
    let answered = run_as(&setup.repo.path, "author", &args);
    assert_eq!(answered.code, 0, "{}", answered.stderr);
    let question = crate::questions::read(&setup.repo, "QST-0001");
    let answer = question.answer.expect("answered");
    assert_eq!(answer.by, minifactory_model::Answerer::Agent);
    assert_eq!(answer.reference.as_deref(), Some("DEC-0017"));
    let run = launch(&setup, &[], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
}

/// MIS-0191 milestone 2: the answer of the human carries `human`, with no reference.
#[test]
fn the_humans_answer_carries_the_answerer_human() {
    let setup = asking();
    ask_and_exit(&setup, &["Which name?"]);
    let answered = run(&setup.repo.path, &["answer", "QST-0001", "This one"]);
    assert_eq!(answered.code, 0, "{}", answered.stderr);
    let answer = crate::questions::read(&setup.repo, "QST-0001")
        .answer
        .expect("answered");
    assert_eq!(
        (answer.by, answer.reference),
        (minifactory_model::Answerer::Human, None)
    );
}

// MIS-0058 milestone 2: the answer to a coder's question resumes it mid-milestones.

#[test]
fn a_coder_asking_during_its_milestones_is_refused_then_resumed_with_the_answer() {
    let setup = asking();
    // The first session starts a milestone, as a real coder does before it asks.
    step_as(
        &setup.repo.path,
        "coder",
        &["milestone", "start", "MIL-0001"],
    );
    ask_and_exit(&setup, &["Which name?"]);
    let shown = setup.repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(shown["state"], "running");

    refused_for_qst1(&setup, &CODER);
    let answered = run(&setup.repo.path, &["answer", "QST-0001", "This one"]);
    assert_eq!(answered.code, 0, "{}", answered.stderr);

    let env_file = setup.repo.outside().join("env");
    launch_seeing(&setup, &env_file, None);
    assert!(setup.ran());
    assert_eq!(answers_seen(&env_file), ["QST-0001"]);
}

// Milestone 3: the next session gets the answers.

const ANSWERS_VAR: &str = "MINIFACTORY_ANSWERS";

/// The values of `MINIFACTORY_ANSWERS` in the environment the agent wrote to `file`.
fn answers_seen(file: &Path) -> Vec<String> {
    std::fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter_map(|line| line.strip_prefix("MINIFACTORY_ANSWERS="))
        .map(str::to_owned)
        .collect()
}

/// `run` of the coder that writes its environment to `file`, with `inherited` set as
/// `MINIFACTORY_ANSWERS` in `run`'s own environment when given.
fn launch_seeing(setup: &Setup, file: &Path, inherited: Option<&str>) {
    let mut envs = vec![("AGENT_ENV", path(file))];
    if let Some(inherited) = inherited {
        envs.push((ANSWERS_VAR, inherited));
    }
    let run = launch(setup, &envs, &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

fn dry_run(setup: &Setup, json: bool) -> Run {
    let mut args = CODER.to_vec();
    args.push("--dry-run");
    if json {
        args.push("--json");
    }
    let run = launch(setup, &[(ANSWERS_VAR, "QST-0009")], &args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    run
}

#[test]
fn the_next_session_gets_the_answers_once() {
    let setup = asking();
    let outside = setup.repo.outside();
    let first = outside.join("env-1");
    let run = launch(
        &setup,
        &[
            ("AGENT_ENV", path(&first)),
            ("AGENT_ASK1", "Which name?"),
            ("AGENT_ASK2", "Which colour?"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(answers_seen(&first).is_empty());
    for question in ["QST-0002", "QST-0001"] {
        let answered = crate::common::run(&setup.repo.path, &["answer", question, "This one"]);
        assert_eq!(answered.code, 0, "{}", answered.stderr);
    }

    // The dry run shows the variable it would set, not the inherited one.
    let dry = dry_run(&setup, false);
    assert!(
        dry.stdout
            .lines()
            .any(|line| line == "environment: MINIFACTORY_ANSWERS=QST-0001 QST-0002"),
        "{}",
        dry.stdout
    );
    assert!(!dry.stdout.contains("QST-0009"), "{}", dry.stdout);
    let dry = dry_run(&setup, true);
    assert_eq!(
        dry.json()["environment"][ANSWERS_VAR],
        "QST-0001 QST-0002",
        "{}",
        dry.stdout
    );

    // The next session gets them, whatever `run` inherited.
    let second = outside.join("env-2");
    launch_seeing(&setup, &second, Some("QST-0009"));
    assert_eq!(answers_seen(&second), ["QST-0001 QST-0002"]);

    // The one after it, whose previous session exited, gets none.
    let third = outside.join("env-3");
    launch_seeing(&setup, &third, None);
    assert!(answers_seen(&third).is_empty());
    let dry = dry_run(&setup, false);
    assert!(!dry.stdout.contains(ANSWERS_VAR), "{}", dry.stdout);
    let dry = dry_run(&setup, true);
    assert!(
        dry.json()["environment"].get(ANSWERS_VAR).is_none(),
        "{}",
        dry.stdout
    );
}

#[test]
fn an_inherited_answers_variable_never_reaches_the_agent() {
    let setup = asking();
    let seen = setup.repo.outside().join("env");
    launch_seeing(&setup, &seen, Some("QST-0009"));
    assert!(answers_seen(&seen).is_empty());
    let dry = dry_run(&setup, false);
    assert!(!dry.stdout.contains(ANSWERS_VAR), "{}", dry.stdout);
}

// MIS-0028: the answers wait for a session whose agent runs.

/// Points the config at a program that does not exist, then runs the coder: the launch
/// fails and its session ends failed.
fn failed_relaunch(setup: &Setup) {
    let missing = setup.repo.outside().join("no-such-agent");
    setup.config(&format!(
        "command = [{:?}]\nprompt = {PROMPT:?}\n",
        path(&missing)
    ));
    let run = launch(setup, &[], &CODER);
    assert_ne!(run.code, 0, "{}", run.stdout);
    assert!(run.stderr.contains("cannot launch"), "{}", run.stderr);
}

/// The config of `asking()` again, once the typo is fixed.
fn fixed_config(setup: &Setup) {
    let agent = setup.repo.outside().join("asking.sh");
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\n",
        path(&agent)
    ));
}

#[test]
fn a_failed_relaunch_keeps_the_answers_for_the_next_agent() {
    let setup = asking();
    ask_and_exit(&setup, &["Which name?"]);
    let answered = run(&setup.repo.path, &["answer", "QST-0001", "This one"]);
    assert_eq!(answered.code, 0, "{}", answered.stderr);
    failed_relaunch(&setup);
    assert_eq!(end_of(&session(&setup, 2)), Some(Ending::Failed));
    fixed_config(&setup);
    let seen = setup.repo.outside().join("env-3");
    launch_seeing(&setup, &seen, None);
    assert_eq!(answers_seen(&seen), ["QST-0001"]);

    // Once an agent ran to an exit of its own, the answers are not given again.
    let after = setup.repo.outside().join("env-4");
    launch_seeing(&setup, &after, None);
    assert!(answers_seen(&after).is_empty());
}

// MIS-0080 milestone 3: only a blocking question stops anything.

/// `run` of the coder on MIS-0001 whose agent asks two questions, each blocking or not,
/// which must succeed. Returns `run`'s own JSON status.
fn ask_two(setup: &Setup, first: (&str, bool), second: Option<(&str, bool)>) -> serde_json::Value {
    let mut envs = vec![("AGENT_ASK1", first.0)];
    if first.1 {
        envs.push(("AGENT_NONBLOCKING1", "1"));
    }
    if let Some((text, non_blocking)) = second {
        envs.push(("AGENT_ASK2", text));
        if non_blocking {
            envs.push(("AGENT_NONBLOCKING2", "1"));
        }
    }
    let mut args = CODER.to_vec();
    args.push("--json");
    let run = launch(setup, &envs, &args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    last_json(&run)["status"].clone()
}

#[test]
fn an_agent_that_asks_only_non_blocking_questions_ends_exited_and_its_role_is_not_refused() {
    let setup = asking();
    let status = ask_two(&setup, ("Which name?", true), Some(("Which colour?", true)));
    assert_eq!(status, 0);
    assert_eq!(
        end_of(&session(&setup, 1)),
        Some(Ending::Exited { code: 0 })
    );
    let shown = show(&setup, "SES-0001");
    assert!(!shown.contains("waiting"), "{shown}");
    // Both questions are recorded, open and non-blocking.
    for qst in ["QST-0001", "QST-0002"] {
        let shown = show(&setup, qst);
        assert!(
            shown
                .lines()
                .any(|line| line.starts_with(&format!("question {qst} open"))),
            "{shown}"
        );
    }
    // The role is not refused: a dry run and a run both launch it.
    let mut dry = CODER.to_vec();
    dry.push("--dry-run");
    let run = launch(&setup, &[], &dry);
    assert_eq!(run.code, 0, "{}", run.stderr);
    forget_mark(&setup.mark);
    let run = launch(&setup, &[], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
    // And the next session gets no answers: nothing it stopped on.
    let seen = setup.repo.outside().join("env");
    launch_seeing(&setup, &seen, None);
    assert!(answers_seen(&seen).is_empty());
}

#[test]
fn a_non_blocking_then_a_blocking_question_ends_waiting_and_only_the_blocking_one_refuses() {
    let setup = asking();
    let status = ask_two(
        &setup,
        ("Which name?", true),
        Some(("Which colour?", false)),
    );
    assert_eq!(status, "waiting");
    assert_eq!(end_of(&session(&setup, 1)), Some(Ending::Waiting));

    let before = state_of(&setup.repo.path);
    forget_mark(&setup.mark);
    let run = launch(&setup, &[], &CODER);
    let line = run.assert_one_line_error();
    assert!(
        line.contains("QST-0002") && line.contains("Which colour?"),
        "{line}"
    );
    assert!(!line.contains("QST-0001"), "{line}");
    assert_eq!(state_of(&setup.repo.path), before);
    assert!(!setup.ran());

    // Answering the blocking one is enough to launch; the session is told of it alone.
    let answered = run_answer(&setup, "QST-0002");
    assert_eq!(answered, 0);
    let seen = setup.repo.outside().join("env");
    launch_seeing(&setup, &seen, None);
    assert!(setup.ran());
    assert_eq!(answers_seen(&seen), ["QST-0002"]);
    let shown = show(&setup, "QST-0001");
    assert!(
        shown
            .lines()
            .any(|line| line.starts_with("question QST-0001 open")),
        "{shown}"
    );
}

#[test]
fn a_blocking_then_a_non_blocking_question_ends_waiting_and_names_the_blocking_one() {
    let setup = asking();
    let status = ask_two(
        &setup,
        ("Which name?", false),
        Some(("Which colour?", true)),
    );
    assert_eq!(status, "waiting");
    let dry = {
        let mut args = CODER.to_vec();
        args.push("--dry-run");
        launch(&setup, &[], &args)
    };
    let line = dry.assert_one_line_error();
    assert!(line.contains("QST-0001"), "{line}");
    // The human answers both: the next session is told of the blocking one only.
    assert_eq!(run_answer(&setup, "QST-0002"), 0);
    assert_eq!(run_answer(&setup, "QST-0001"), 0);
    let mut args = CODER.to_vec();
    args.push("--dry-run");
    let dry = launch(&setup, &[], &args);
    assert!(
        dry.stdout
            .lines()
            .any(|line| line == "environment: MINIFACTORY_ANSWERS=QST-0001"),
        "{}",
        dry.stdout
    );
    let seen = setup.repo.outside().join("env");
    launch_seeing(&setup, &seen, None);
    assert_eq!(answers_seen(&seen), ["QST-0001"]);
}

fn run_answer(setup: &Setup, qst: &str) -> i32 {
    run(&setup.repo.path, &["answer", qst, "This one"]).code
}

/// Removes the file the fake agent touches, so the next launch is seen; it may not exist.
fn forget_mark(mark: &std::path::Path) {
    match std::fs::remove_file(mark) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => panic!("{err}"),
        Ok(()) | Err(_) => {}
    }
}
