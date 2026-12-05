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
    use std::sync::atomic::{AtomicBool, Ordering};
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
        stop: Arc<AtomicBool>,
        _repo: Repo,
        _config: Option<tempfile::TempDir>,
    }

    /// A pseudo-terminal of 100 by 30: the controller and the slave side.
    fn pty_pair() -> (File, File) {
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
        (File::from(master), slave)
    }

    /// The output of the controller, drained from the start by a thread of its own.
    fn drain_of(master: &File) -> (Arc<Mutex<Vec<u8>>>, Arc<AtomicBool>, JoinHandle<()>) {
        let output = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let drain = {
            let (output, mut master) = (Arc::clone(&output), master.try_clone().expect("dup"));
            let stop = Arc::clone(&stop);
            thread::spawn(move || {
                let mut buffer = [0u8; 4096];
                // Polled, so `stop` is seen and the read never blocks; the read ends in
                // an error once the slave is closed everywhere.
                while !stop.load(Ordering::SeqCst) {
                    let mut fds = [rustix::event::PollFd::new(
                        &master,
                        rustix::event::PollFlags::IN,
                    )];
                    let timeout = rustix::event::Timespec {
                        tv_sec: 0,
                        tv_nsec: 10_000_000,
                    };
                    if rustix::event::poll(&mut fds, Some(&timeout)).unwrap_or(0) == 0 {
                        continue;
                    }
                    match master.read(&mut buffer) {
                        Ok(n) if n > 0 => {
                            output.lock().unwrap().extend_from_slice(&buffer[..n]);
                        }
                        _ => break,
                    }
                }
            })
        };
        (output, stop, drain)
    }

    impl Viewer {
        fn start() -> Self {
            Self::start_with(&["view"], false, "Minifactory")
        }

        /// `minifactory view --all` over a `projects.toml` that lists the repository.
        fn start_overview() -> Self {
            Self::start_with(&["view", "--all"], true, "view --all")
        }

        /// `args` on the pseudo-terminal. With `overview`, a configuration directory of
        /// its own holds a `projects.toml` listing the repository. `word` is what the first
        /// drawing contains.
        fn start_with(args: &[&str], overview: bool, word: &'static str) -> Self {
            let repo = Repo::new();
            assert_eq!(repo.run(&["init"]).code, 0);
            let config = overview.then(|| {
                let dir = tempfile::tempdir().unwrap();
                std::fs::create_dir_all(dir.path().join("minifactory")).unwrap();
                std::fs::write(
                    dir.path().join("minifactory").join("projects.toml"),
                    format!(
                        "[[projects]]\nname = \"one\"\npath = \"{}\"\n",
                        repo.path.display()
                    ),
                )
                .unwrap();
                dir
            });
            let (master, slave) = pty_pair();
            let stdio = || Stdio::from(slave.try_clone().expect("dup"));
            let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_minifactory"));
            command.args(args);
            if let Some(token) = token_of(&repo.path) {
                command.env("MINIFACTORY_TOKEN", token);
            }
            if let Some(config) = &config {
                command
                    .env("XDG_CONFIG_HOME", config.path())
                    .env("HOME", config.path());
            }
            let child = command
                .current_dir(&repo.path)
                .env_remove("MINIFACTORY_ROLE")
                .env_remove("MINIFACTORY_SESSION")
                .stdin(stdio())
                .stdout(stdio())
                .stderr(stdio())
                .spawn()
                .expect("the binary runs");
            let (output, stop, drain) = drain_of(&master);
            let viewer = Self {
                child,
                master,
                slave,
                output,
                drain,
                stop,
                _repo: repo,
                _config: config,
            };
            viewer.wait_for_the_first_drawing(word);
            viewer
        }

        fn text(&self) -> String {
            String::from_utf8_lossy(&self.output.lock().unwrap()).into_owned()
        }

        /// The alternate screen is entered, then a word of the screen is drawn: not a sleep.
        fn wait_for_the_first_drawing(&self, word: &str) {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(10) {
                let text = self.text();
                if text
                    .split_once(ENTER_SCREEN)
                    .is_some_and(|(_, screen)| screen.contains(word))
                {
                    return;
                }
                thread::sleep(Duration::from_millis(20));
            }
            panic!("no first drawing in 10 s: {:?}", self.text());
        }

        /// Waits until `word` has been drawn since the byte offset `from`.
        fn wait_for(&self, word: &str, from: usize) {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(10) {
                if self
                    .text()
                    .get(from..)
                    .is_some_and(|new| new.contains(word))
                {
                    return;
                }
                thread::sleep(Duration::from_millis(20));
            }
            panic!("{word:?} not drawn in 10 s: {:?}", self.text());
        }

        fn signal(&self, signal: Signal) {
            let pid = Pid::from_raw(i32::try_from(self.child.id()).unwrap()).unwrap();
            kill_process(pid, signal).expect("the signal is sent");
        }

        /// Closes the controller side, with the slave left open here as a tmux kill-session
        /// leaves it: no SIGHUP comes. Returns how long the child took to end, and its code.
        fn close_controller(mut self) -> (Duration, Option<i32>) {
            self.stop.store(true, Ordering::SeqCst);
            self.drain.join().unwrap();
            drop(self.master);
            let start = Instant::now();
            let result = loop {
                if let Some(status) = self.child.try_wait().unwrap() {
                    break (start.elapsed(), status.code());
                }
                if start.elapsed() > Duration::from_secs(5) {
                    self.child.kill().unwrap();
                    wait_with_deadline(&mut self.child, "close_controller", WAIT);
                    break (start.elapsed(), None);
                }
                thread::sleep(Duration::from_millis(5));
            };
            drop(self.slave);
            result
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

    /// Where a refusal test runs.
    #[derive(Clone, Copy)]
    enum Place {
        /// A git repository `init` never ran in.
        GitOnly,
        /// A directory outside any repository.
        Outside,
    }

    /// What `projects.toml` holds.
    #[derive(Clone, Copy)]
    enum Projects {
        Missing,
        Listing,
        NotToml,
    }

    /// `args` on a pseudo-terminal where no project is configured, to the end: the exit
    /// code and everything the terminal received. `XDG_CONFIG_HOME` and `HOME` are a
    /// temporary directory, so the developer's own `projects.toml` never decides.
    fn refusal(
        args: &[&str],
        place: Place,
        projects: Projects,
        form: Option<&str>,
    ) -> (i32, String) {
        let repo = Repo::new();
        let config = tempfile::tempdir().unwrap();
        let folder = config.path().join("minifactory");
        std::fs::create_dir_all(&folder).unwrap();
        match projects {
            Projects::Missing => {}
            Projects::Listing => std::fs::write(
                folder.join("projects.toml"),
                format!(
                    "[[projects]]\nname = \"one\"\npath = \"{}\"\n",
                    repo.path.display()
                ),
            )
            .unwrap(),
            Projects::NotToml => {
                std::fs::write(folder.join("projects.toml"), "[[projects\n").unwrap()
            }
        }
        let dir = match place {
            Place::GitOnly => repo.path.clone(),
            Place::Outside => repo.outside(),
        };
        let (master, slave) = pty_pair();
        let (output, _stop, drain) = drain_of(&master);
        let stdio = || Stdio::from(slave.try_clone().expect("dup"));
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_minifactory"));
        command
            .args(args)
            .current_dir(&dir)
            .env("XDG_CONFIG_HOME", config.path())
            .env("HOME", config.path())
            .env("NO_COLOR", "1")
            .env_remove("MINIFACTORY_ROLE")
            .env_remove("MINIFACTORY_SESSION")
            .env_remove("MINIFACTORY_FORM")
            .stdin(stdio())
            .stdout(stdio())
            .stderr(stdio());
        if let Some(token) = token_of(&repo.path) {
            command.env("MINIFACTORY_TOKEN", token);
        }
        if let Some(form) = form {
            command.env("MINIFACTORY_FORM", form);
        }
        let mut child = command.spawn().expect("the binary runs");
        drop(command);
        let status = wait_with_deadline(&mut child, "refusal", Duration::from_secs(10)).status;
        drop(slave);
        drain.join().unwrap();
        drop(master);
        let text = String::from_utf8_lossy(&output.lock().unwrap()).into_owned();
        (status.code().unwrap_or(-1), text)
    }

    fn lines(text: &str) -> Vec<&str> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect()
    }

    #[test]
    fn bare_after_init_opens_the_view_and_q_ends_it_with_0() {
        let mut viewer = Viewer::start_with(&[], false, "Minifactory");
        viewer.master.write_all(b"q").unwrap();
        assert_eq!(viewer.finish(), 0);
    }

    #[test]
    fn bare_and_view_in_a_repository_without_init_refuse_in_three_lines() {
        for args in [&[][..], &["view"][..]] {
            let (code, text) = refusal(args, Place::GitOnly, Projects::Missing, None);
            assert_eq!(code, 1, "{args:?}: {text:?}");
            assert_eq!(
                lines(&text),
                [
                    "✗ no project configured here",
                    "this repository has no project drive",
                    "→ minifactory init"
                ],
                "{args:?}"
            );
            assert!(!text.contains(ENTER_SCREEN), "{args:?}: {text:?}");
        }
    }

    #[test]
    fn bare_outside_any_repository_says_there_is_no_project_here() {
        let (code, text) = refusal(&[], Place::Outside, Projects::Missing, None);
        assert_eq!(code, 1, "{text:?}");
        assert_eq!(
            lines(&text),
            [
                "✗ no project here",
                "not a git repository",
                "→ cd into a project, or git init then minifactory init"
            ]
        );
        assert!(!text.contains(ENTER_SCREEN), "{text:?}");
    }

    #[test]
    fn a_listed_project_adds_the_view_all_line_and_a_missing_or_broken_file_changes_nothing_else() {
        let (code, listed) = refusal(&[], Place::GitOnly, Projects::Listing, None);
        assert_eq!(code, 1, "{listed:?}");
        assert_eq!(lines(&listed).last(), Some(&"→ minifactory view --all"));
        let (_, view) = refusal(&["view"], Place::GitOnly, Projects::Listing, None);
        assert_eq!(lines(&view), lines(&listed));
        let (_, outside) = refusal(&[], Place::Outside, Projects::Listing, None);
        assert_eq!(lines(&outside).last(), Some(&"→ minifactory view --all"));
        let (_, missing) = refusal(&[], Place::GitOnly, Projects::Missing, None);
        let (_, broken) = refusal(&[], Place::GitOnly, Projects::NotToml, None);
        assert!(!missing.contains("view --all"), "{missing:?}");
        assert_eq!(lines(&broken), lines(&missing));
        let mut without_also = lines(&listed);
        without_also.pop();
        assert_eq!(without_also, lines(&missing));
    }

    #[test]
    fn the_plain_form_of_the_refusal_is_one_line_with_also() {
        let (code, text) = refusal(&[], Place::GitOnly, Projects::Listing, Some("plain"));
        assert_eq!(code, 1, "{text:?}");
        assert_eq!(
            lines(&text),
            [
                "minifactory: no project configured here: this repository has no project drive; fix: minifactory init; also: minifactory view --all"
            ]
        );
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

    /// NB-0150: the overview's confirmation and its exit, through a real terminal.
    #[test]
    fn view_all_answers_ctrl_c_with_its_confirmation_and_a_second_one_ends_it_with_0() {
        let mut viewer = Viewer::start_overview();
        let before = viewer.text().len();
        // In raw mode Ctrl-C is the byte 3: a key, not a signal.
        viewer.master.write_all(&[3]).unwrap();
        // The terminal gets the line word by word: its last word says it is drawn.
        viewer.wait_for("stay.", before);
        // Still running: the confirmation waits for the second one.
        thread::sleep(Duration::from_millis(200));
        assert!(
            viewer.child.try_wait().unwrap().is_none(),
            "it asked, it did not quit"
        );
        viewer.master.write_all(&[3]).unwrap();
        assert_eq!(viewer.finish(), 0);
    }

    /// Any other key cancels the confirmation, and `q` then ends the overview.
    #[test]
    fn view_all_stays_after_ctrl_c_and_another_key_and_q_ends_it() {
        let mut viewer = Viewer::start_overview();
        let before = viewer.text().len();
        viewer.master.write_all(&[3]).unwrap();
        // The terminal gets the line word by word: its last word says it is drawn.
        viewer.wait_for("stay.", before);
        viewer.master.write_all(b"x").unwrap();
        thread::sleep(Duration::from_millis(200));
        assert!(viewer.child.try_wait().unwrap().is_none());
        viewer.master.write_all(b"q").unwrap();
        assert_eq!(viewer.finish(), 0);
    }

    #[test]
    fn closing_the_controller_ends_the_view_with_129_within_1s() {
        let (took, code) = Viewer::start().close_controller();
        assert_eq!(code, Some(129));
        assert!(took < Duration::from_secs(1), "{took:?}");
    }

    #[test]
    fn closing_the_controller_ends_view_all_with_129_within_1s() {
        let (took, code) = Viewer::start_overview().close_controller();
        assert_eq!(code, Some(129));
        assert!(took < Duration::from_secs(1), "{took:?}");
    }

    #[test]
    fn an_open_idle_terminal_keeps_the_view_running() {
        let mut viewer = Viewer::start();
        thread::sleep(Duration::from_secs(3));
        let running = viewer.child.try_wait().unwrap().is_none();
        viewer.child.kill().unwrap();
        wait_with_deadline(
            &mut viewer.child,
            "an_open_idle_terminal_keeps_the_view_running",
            Duration::from_secs(10),
        );
        assert!(running, "an idle terminal is not a dead one");
    }
}
