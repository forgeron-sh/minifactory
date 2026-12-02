//! MIS-0038 milestone 2: `view` needs a terminal and refuses without one.

use crate::common::*;

/// The test's stdout is a pipe, as it is for any script: the view cannot take the screen.
#[test]
fn view_without_a_terminal_refuses_in_one_line_naming_the_commands_that_work() {
    let repo = Repo::new();
    for args in [&["view"][..], &["--json", "view"][..]] {
        let run = repo.run(args);
        let line = run.assert_one_line_error();
        assert!(line.contains("minifactory status"), "{line}");
        assert!(line.contains("minifactory list missions"), "{line}");
        assert!(
            !run.stdout.contains("\x1b["),
            "no escape sequence reaches a pipe: {:?}",
            run.stdout
        );
    }
}

#[test]
fn view_refuses_before_it_reads_the_store() {
    // Outside any repository the refusal is still the terminal's, not the store's.
    let repo = Repo::new();
    let run = run(&repo.outside(), &["view"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("minifactory status"), "{line}");
}

/// MIS-0040 milestone 2: `--read-only` is a flag of `view`, and the help says what it does.
#[test]
fn view_read_only_is_accepted_and_still_needs_a_terminal() {
    let repo = Repo::new();
    let run = repo.run(&["view", "--read-only"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("minifactory status"), "{line}");
    let help = repo.run(&["view", "--help"]);
    assert!(help.stdout.contains("--read-only"), "{}", help.stdout);
}

#[cfg(unix)]
mod pty {
    //! MIS-0041 milestone 3: `view` on a pseudo-terminal. The acts are unit-tested; this
    //! covers the wiring: raw mode, the alternate screen, the keys and the signals.

    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::process::{Child, Stdio};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    use rustix::process::{Pid, Signal, kill_process};
    use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
    use rustix::termios::{LocalModes, Winsize, tcgetattr, tcsetwinsize};

    use crate::common::*;

    const ENTER_SCREEN: &str = "\x1b[?1049h";
    const LEAVE_SCREEN: &str = "\x1b[?1049l";
    const SHOW_CURSOR: &str = "\x1b[?25h";

    /// `view` running on a pseudo-terminal of 100 by 30, its output drained from the start.
    struct Viewer {
        child: Child,
        master: File,
        slave: File,
        output: Arc<Mutex<Vec<u8>>>,
        drain: JoinHandle<()>,
        _repo: Repo,
    }

    impl Viewer {
        fn start() -> Self {
            let repo = Repo::new();
            assert_eq!(repo.run(&["init"]).code, 0);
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
            let child = std::process::Command::new(env!("CARGO_BIN_EXE_minifactory"))
                .arg("view")
                .current_dir(&repo.path)
                .env_remove("MINIFACTORY_ROLE")
                .env_remove("MINIFACTORY_SESSION")
                .stdin(stdio())
                .stdout(stdio())
                .stderr(stdio())
                .spawn()
                .expect("the binary runs");
            let master = File::from(master);
            let output = Arc::new(Mutex::new(Vec::new()));
            let drain = {
                let (output, mut master) = (Arc::clone(&output), master.try_clone().expect("dup"));
                thread::spawn(move || {
                    let mut buffer = [0u8; 4096];
                    // The read ends in an error once the slave is closed everywhere.
                    while let Ok(n) = master.read(&mut buffer) {
                        if n == 0 {
                            break;
                        }
                        output.lock().unwrap().extend_from_slice(&buffer[..n]);
                    }
                })
            };
            let viewer = Self {
                child,
                master,
                slave,
                output,
                drain,
                _repo: repo,
            };
            viewer.wait_for_the_first_drawing();
            viewer
        }

        fn text(&self) -> String {
            String::from_utf8_lossy(&self.output.lock().unwrap()).into_owned()
        }

        /// The alternate screen is entered, then a word of the screen is drawn: not a sleep.
        fn wait_for_the_first_drawing(&self) {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(10) {
                let text = self.text();
                if text
                    .split_once(ENTER_SCREEN)
                    .is_some_and(|(_, screen)| screen.contains("Minifactory"))
                {
                    return;
                }
                thread::sleep(Duration::from_millis(20));
            }
            panic!("no first drawing in 10 s: {:?}", self.text());
        }

        fn signal(&self, signal: Signal) {
            let pid = Pid::from_raw(i32::try_from(self.child.id()).unwrap()).unwrap();
            kill_process(pid, signal).expect("the signal is sent");
        }

        /// Waits for the exit, then checks what the terminal was left in. Returns the code.
        fn finish(mut self) -> i32 {
            let start = Instant::now();
            let status = loop {
                if let Some(status) = self.child.try_wait().unwrap() {
                    break status;
                }
                assert!(start.elapsed() < Duration::from_secs(10), "no exit in 10 s");
                thread::sleep(Duration::from_millis(20));
            };
            let modes = tcgetattr(&self.slave).unwrap().local_modes;
            drop(self.slave);
            drop(self.master);
            self.drain.join().unwrap();
            let text = String::from_utf8_lossy(&self.output.lock().unwrap()).into_owned();
            assert_eq!(text.matches(ENTER_SCREEN).count(), 1, "{text:?}");
            let entered = text.find(ENTER_SCREEN).unwrap();
            let left = text.rfind(LEAVE_SCREEN).expect("the screen is left");
            let shown = text.rfind(SHOW_CURSOR).expect("the cursor is shown");
            assert!(entered < left && left < shown, "{text:?}");
            assert!(
                modes.contains(LocalModes::ICANON | LocalModes::ECHO),
                "{modes:?}"
            );
            status.code().unwrap_or(-1)
        }
    }

    #[test]
    fn q_ends_the_view_with_0() {
        let mut viewer = Viewer::start();
        viewer.master.write_all(b"q").unwrap();
        assert_eq!(viewer.finish(), 0);
    }

    #[test]
    fn term_ends_the_view_with_143() {
        let viewer = Viewer::start();
        viewer.signal(Signal::TERM);
        assert_eq!(viewer.finish(), 143);
    }

    #[test]
    fn hup_ends_the_view_with_129() {
        let viewer = Viewer::start();
        viewer.signal(Signal::HUP);
        assert_eq!(viewer.finish(), 129);
    }

    #[test]
    fn int_ends_the_view_with_130() {
        let viewer = Viewer::start();
        viewer.signal(Signal::INT);
        assert_eq!(viewer.finish(), 130);
    }
}
