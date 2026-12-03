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
