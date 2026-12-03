//! MIS-0073: the screen `run` draws on a terminal opens with the phases the mission
//! already went through. Through a pseudo-terminal and the fake agent of `orchestrate`.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::Stdio;
use std::thread;

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{Winsize, tcsetwinsize};

use crate::common::{HUMAN_ACTOR, WAIT, wait_with_deadline};
use crate::orchestrate::Fx;

/// What `minifactory run MIS-0001 <args>` drew on a terminal of 100 columns, and its code.
fn on_a_terminal(fx: &Fx, args: &[&str]) -> (String, i32) {
    on_a_terminal_with(fx, &[], args)
}

/// [`on_a_terminal`] with more variables in the environment of the run.
fn on_a_terminal_with(fx: &Fx, envs: &[(&str, &str)], args: &[&str]) -> (String, i32) {
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)
        .expect("a pseudo-terminal opens");
    grantpt(&master).expect("grantpt");
    unlockpt(&master).expect("unlockpt");
    let name = ptsname(&master, Vec::new()).expect("ptsname");
    tcsetwinsize(
        &master,
        Winsize {
            ws_row: 30,
            ws_col: 100,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .expect("window size");
    let slave = OpenOptions::new()
        .read(true)
        .write(true)
        .open(Path::new(std::ffi::OsStr::from_bytes(name.to_bytes())))
        .expect("the slave opens");
    let stdio = || Stdio::from(slave.try_clone().expect("dup"));
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_minifactory"));
    command
        .current_dir(&fx.repo.path)
        .envs(fx.envs())
        .envs(envs.iter().copied())
        .env("TERM", "xterm")
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .env_remove("NO_COLOR")
        .arg("run")
        .arg("MIS-0001")
        .args(args)
        .stdin(stdio())
        .stdout(stdio())
        .stderr(stdio());
    let mut child = command.spawn().expect("the binary runs");
    drop(command);
    let mut master = File::from(master);
    let drain = thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut buffer = [0u8; 4096];
        // The read ends in an error once the slave is closed everywhere.
        while let Ok(n) = master.read(&mut buffer) {
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(&buffer[..n]);
        }
        bytes
    });
    let code = wait_with_deadline(&mut child, "on_a_terminal", WAIT)
        .status
        .code()
        .unwrap_or(-1);
    drop(slave);
    let bytes = drain.join().expect("the drain ends");
    (String::from_utf8_lossy(&bytes).into_owned(), code)
}

/// `text` without its escape sequences.
fn visible(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // `ESC [ … letter`
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn a_run_after_a_step_opens_with_the_coder_that_is_done() {
    let fx = Fx::new();
    let step = fx.run_mission(&[], &["--step"]);
    assert_eq!(step.code, 0, "{}", step.stderr);
    let (text, code) = on_a_terminal(&fx, &[]);
    assert_eq!(code, 0, "{}", visible(&text));
    // The first frame: what is drawn before the first erase of the drawing.
    let first = text.split("\u{1b}[J").next().unwrap();
    let first = visible(first);
    let coder = first
        .lines()
        .find(|line| line.contains("coder"))
        .unwrap_or_else(|| panic!("no coder line in the first frame: {first}"));
    assert!(coder.contains("✓") && coder.contains("SES-0001"), "{coder}");
    // The last frame has every phase once, in order, and the coder is not drawn twice.
    let last = visible(text.rsplit("\u{1b}[J").next().unwrap());
    let marks: Vec<&str> = last
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with(['✓', '✗', '●', '○']))
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter(|word| *word != "merged")
        .collect();
    assert_eq!(marks, ["coder", "reviewer", "checks", "merge"], "{last}");
}

#[test]
fn a_run_from_the_start_has_no_history_and_every_phase_once() {
    let fx = Fx::new();
    let (text, code) = on_a_terminal(&fx, &[]);
    assert_eq!(code, 0, "{}", visible(&text));
    let last = visible(text.rsplit("\u{1b}[J").next().unwrap());
    let marks: Vec<&str> = last
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with(['✓', '✗', '●', '○']))
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter(|word| *word != "merged")
        .collect();
    assert_eq!(marks, ["coder", "reviewer", "checks", "merge"], "{last}");
}

/// A coder session left with no end and a heartbeat 10 000 seconds old: what a killed agent
/// or a lost host leaves.
fn leave_a_stale_coder(fx: &Fx) {
    use minifactory_model::{MissionId, Role, Session, SessionId, Timestamp};
    use minifactory_store::Record;

    let store = fx.repo.store();
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let old = Timestamp::from_unix_seconds(now - 10_000);
    let stale = Session::start(id, MissionId::new(1), Role::Coder, "dead-box", old, 300).unwrap();
    store
        .append::<Session>(id, None, &Record::Created(stale), HUMAN_ACTOR)
        .unwrap();
}

#[test]
fn a_stale_session_opens_the_screen_as_lost_and_is_drawn_once() {
    let fx = Fx::new();
    leave_a_stale_coder(&fx);
    let (text, code) = on_a_terminal(&fx, &[]);
    assert_eq!(code, 0, "{}", visible(&text));
    let first = visible(text.split("\u{1b}[J").next().unwrap());
    let lost = first
        .lines()
        .find(|line| line.contains("SES-0001"))
        .unwrap_or_else(|| panic!("no SES-0001 line in the first frame: {first}"));
    assert!(lost.contains('✗') && lost.contains("lost"), "{lost}");
    // The launch records it lost during the call: the last frame still has it once, then
    // the new coder.
    let last = visible(text.rsplit("\u{1b}[J").next().unwrap());
    let sessions: Vec<&str> = last
        .lines()
        .filter(|line| line.contains("SES-"))
        .filter_map(|line| line.split_whitespace().nth(2))
        .collect();
    assert_eq!(sessions, ["SES-0001", "SES-0002", "SES-0003"], "{last}");
    assert!(last.contains("lost"), "{last}");
}

/// The frames of a drawing: what is drawn between two erasures, with the escape sequences
/// taken out.
fn frames(text: &str) -> Vec<String> {
    text.split("\u{1b}[J").map(visible).collect()
}

/// A coder left running with a fresh heartbeat on this machine: `run --launch coder` is
/// refused, and no session of the coder is recorded.
fn leave_a_running_coder(fx: &Fx) {
    use minifactory_model::{MissionId, Role, Session, SessionId, Timestamp};
    use minifactory_store::Record;

    let store = fx.repo.store();
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let started = Timestamp::from_unix_seconds(now);
    let running = Session::start(
        id,
        MissionId::new(1),
        Role::Coder,
        "elsewhere",
        started,
        3_000,
    )
    .unwrap();
    store
        .append::<Session>(id, None, &Record::Created(running), HUMAN_ACTOR)
        .unwrap();
}

#[test]
fn a_launch_refused_after_the_plan_never_shows_the_coder_as_running() {
    let fx = Fx::new();
    leave_a_running_coder(&fx);
    let (text, code) = on_a_terminal(&fx, &[]);
    assert_eq!(code, 1, "{}", visible(&text));
    assert!(
        visible(&text).contains("launched no coder session"),
        "{}",
        visible(&text)
    );
    assert!(
        !visible(&text).contains("● coder"),
        "the refused coder was drawn as running: {}",
        visible(&text)
    );
}

/// A coder that asks a question and ends waiting, run once without a terminal.
fn leave_a_waiting_coder(fx: &Fx) {
    let run = fx.run_mission(&[("AGENT_CODER", "ask")], &[]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_stop_before_any_launch_draws_the_history_and_the_stop() {
    let fx = Fx::new();
    leave_a_waiting_coder(&fx);
    let (text, code) = on_a_terminal(&fx, &[]);
    assert_eq!(code, 1, "{}", visible(&text));
    let seen = visible(&text);
    let coder = seen
        .lines()
        .find(|line| line.contains("coder") && line.contains("SES-0001"))
        .unwrap_or_else(|| panic!("no ended coder phase drawn: {seen}"));
    assert!(coder.contains('✗') && coder.contains("waiting"), "{coder}");
    assert!(seen.contains("MIS-0001  Orchestrated"), "{seen}");
    assert!(
        !seen.contains("● coder"),
        "the refused coder was drawn as running: {seen}"
    );
    let stop = seen
        .lines()
        .position(|line| line.starts_with("✗ run MIS-0001 stopped"))
        .unwrap_or_else(|| panic!("no stop line: {seen}"));
    let phase = seen.lines().position(|line| line == coder).unwrap();
    assert!(phase < stop, "the stop comes after the screen: {seen}");
}

/// The lines of what was drawn, without carriage returns, and the place of the stop's own
/// line, `✗ run MIS-0001 stopped`.
fn stop_in(text: &str) -> (Vec<String>, usize) {
    let seen = visible(text).replace('\r', "");
    let lines: Vec<String> = seen.lines().map(str::to_owned).collect();
    let stop = lines
        .iter()
        .position(|line| line.starts_with("✗ run MIS-0001 stopped"))
        .unwrap_or_else(|| panic!("no stop line: {seen}"));
    (lines, stop)
}

#[test]
fn a_stop_has_one_blank_line_before_its_cross_line() {
    let fx = Fx::new();
    leave_a_waiting_coder(&fx);
    let (text, _) = on_a_terminal(&fx, &[]);
    let (lines, stop) = stop_in(&text);
    assert_eq!(lines[stop - 1], "", "{lines:?}");
    assert_ne!(lines[stop - 2], "", "one blank line, not two: {lines:?}");
}

#[test]
fn a_stop_after_a_session_has_one_blank_line_before_its_cross_line() {
    let fx = Fx::new();
    // The coder ends by a signal of its own: a stop after a drawn phase.
    let (text, code) = on_a_terminal_with(&fx, &[("AGENT_CODER", "signal")], &[]);
    assert_eq!(code, 1, "{}", visible(&text));
    let (lines, stop) = stop_in(&text);
    assert_eq!(lines[stop - 1], "", "{lines:?}");
    assert_ne!(lines[stop - 2], "", "one blank line, not two: {lines:?}");
}

#[test]
fn a_stop_of_a_draft_draws_the_mission_and_the_stop() {
    let fx = Fx::with(&crate::orchestrate::passing(), false);
    let (text, code) = on_a_terminal(&fx, &[]);
    assert_eq!(code, 1, "{}", visible(&text));
    let (lines, stop) = stop_in(&text);
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("MIS-0001  Orchestrated")),
        "{lines:?}"
    );
    assert_eq!(lines[stop - 1], "", "{lines:?}");
}

#[test]
fn two_missions_show_each_title_line_once_in_each_frame() {
    let fx = Fx::new();
    fx.add_mission(true);
    let (text, code) = on_a_terminal(&fx, &["MIS-0002"]);
    assert_eq!(code, 0, "{}", visible(&text));
    let mut seen = [0, 0];
    for frame in frames(&text) {
        for (index, title) in ["MIS-0001  Orchestrated", "MIS-0002  Queued 2"]
            .iter()
            .enumerate()
        {
            let count = frame.lines().filter(|line| line.starts_with(title)).count();
            assert!(
                count <= 1,
                "{title} drawn {count} times in one frame: {frame}"
            );
            seen[index] += count;
        }
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}: {}", visible(&text));
}
