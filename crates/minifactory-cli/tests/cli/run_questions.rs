//! MIS-0025: a session whose agent asked ends waiting, its role waits for the answer,
//! and the next session of the role gets the answered questions (DEC-0017).

use std::path::{Path, PathBuf};

use minifactory_model::{Ending, Session, SessionEnd, SessionId};

use crate::common::*;
use crate::run::{CODER, PROMPT, Setup};

/// An agent that touches `AGENT_MARK`, writes its environment to `AGENT_ENV`, asks
/// `AGENT_ASK1` then `AGENT_ASK2` through `AGENT_BIN`, and exits with `AGENT_EXIT`.
const ASKING: &str = r#"
if [ -n "$AGENT_MARK" ]; then : > "$AGENT_MARK"; fi
if [ -n "$AGENT_ENV" ]; then env > "$AGENT_ENV"; fi
if [ -n "$AGENT_ASK1" ]; then "$AGENT_BIN" question ask "$AGENT_ASK1" >/dev/null || exit 90; fi
if [ -n "$AGENT_ASK2" ]; then "$AGENT_BIN" question ask "$AGENT_ASK2" >/dev/null || exit 91; fi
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
        assert!(shown.contains("  ended "), "{code}: {shown}");
        assert!(shown.contains("  waiting for an answer"), "{code}: {shown}");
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
    assert!(shown.contains("  exited 0"), "{shown}");
    assert!(!shown.contains("waiting"), "{shown}");
}
