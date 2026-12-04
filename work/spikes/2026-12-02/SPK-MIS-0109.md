# SPK-MIS-0109: a view whose terminal goes away

Spike on `spike-0109-local` (base 73763d5). Prototype commit on that branch only. Debug build, Linux, tmux 3.x, strace present.

## 1. The orphan (reproduced)

`minifactory view` in a tmux session (scratch git repo, `minifactory init`, `XDG_CONFIG_HOME` and `HOME` in a scratch folder), then `tmux kill-session`.

- The view is not always orphaned: when the process is a direct child of the pane's shell and tmux hangs up the foreground group, it gets SIGHUP and ends (code 129, tested). It is orphaned when the pane command is `bash -c "<view>; ..."` (the shell dies, the view stays), and when HUP is ignored (`trap '' HUP`, nohup). Both left a view running, reparented to pid 1, stdin/out/err = `/dev/pts/N (deleted)`.
- CPU of the orphan, 10 s, `/proc/<pid>/stat` utime+stime deltas (CLK_TCK 100): `view` 972 ticks = 97 %; `view --all` 994 ticks = 99 % (debug build; NB-0302 says 30-75 % on the original machine). One orphan left from my first try had 22 CPU minutes in 22 minutes.
- strace (`strace -p`): nothing but `read(0, "", 1024) = 0`, one every ~57 us, no `poll`/`epoll_wait`, no `write`, no `rt_sigreturn`. So the process is in a tight read loop and never goes back to its own code.
- SIGTERM: still alive after 5 s (R state, still 97 %). SIGHUP: still alive after 5 s. SIGKILL: ends at once. Both signals were caught (`SigCgt` has bits for HUP, INT, TERM; `SigPnd` 0): the handlers ran, the flag was set, nobody looked at it.

Same for `view --all` (TERM and HUP ignored for 5 s, KILL ends it).

## 2. Why TERM is ignored

The signal handlers only set an `AtomicBool` (signal-hook `flag::register`); the view ends when its own code reads the flag. `Keys::next` reads it before each `event::poll(slice)` and `event::read()`. But crossterm 0.29 (`event/source/unix/mio.rs`, `try_read`) never returns once the tty returns EOF: mio reports the fd readable (level-triggered, hang-up), then the inner `loop { match self.tty_fd.read(..) { Ok(read_count) => { if read_count > 0 {..} } ..}; if let Some(event) = self.parser.next() {return} }` gets `Ok(0)`, has no event, and loops again on the same read, forever. `Ok(0)` is neither handled nor reported: not an error, not an event, not `None`. So `event::poll` itself does not return (it is crossterm's `poll` that is stuck, even with a 250 ms timeout: the timeout is only checked in the outer loop). `Keys` never regains control, the `raised` closure is never called again, and the flag set by TERM is never seen. That is the answer to "what does crossterm report": nothing, it spins. NB-0302's remedy "treat a zero-byte read as a hang-up in `Keys`" cannot be done as worded: `Keys` never sees the zero-byte read. The hang-up must be detected before calling crossterm.

## 3. Prototype fix (commit on the branch)

- `Keys::next` first asks the terminal itself, `rustix::event::poll` on fd 0 with `POLLIN`: `POLLHUP`/`POLLERR`/`POLLNVAL` in `revents` means gone; then calls crossterm only when it is not (zero-timeout `event::poll` for events crossterm already queued, then a poll of fd 0 for the slice). Skipped when stdin is not a terminal (crossterm then reads /dev/tty, and a pipe at EOF must not end the view).
- New `Next::Hangup`; both loops (`event_loop`, `overview_loop`) return a new `Exit::Hangup`. Not `Exit::Signal(129)`: a real SIGHUP still takes the old path and restores the screen (test `hup_ends_the_view_with_129` failed when I reused `Signal(129)`, as the early exit skipped "the screen is left").
- Ending: a dead terminal cannot be written to. Without care the exit was code 1 (`main::print` maps the failed write of the result to FAILURE, and `scoped` fails with "cannot restore the terminal") or 101 (ratatui's `Terminal` drop does `eprintln!("Failed to show the cursor")`, which panics on a dead stderr). Prototype: `forget_if_gone(terminal, &exit)` forgets the terminal and calls `std::process::exit(129)`. Crude; see "Corrections".
- `rustix` gets the `event` feature in `crates/minifactory-cli/Cargo.toml` (no new crate; Cargo.lock unchanged).

Measured (tmux `kill-session`, debug build):

| | before | after |
|---|---|---|
| `view`: time to exit | never (97 % CPU, TERM/HUP ignored) | 8-11 ms |
| `view --all`: time to exit | never (99 %) | 7-10 ms |
| CPU before exit | 972-994 ticks per 10 s | 0 ticks |
| exit code (python pty, master closed, slave kept open) | n/a | 129, 0.5 ms after close |
| live idle terminal, 30 s, no key | running | still running after 32 s; 5 ticks (view) and 8 ticks (`--all`) in 30 s = 0.2 %, `q` then ends it with 0 |

Redraw races not covered: if the terminal goes away during a `terminal.draw` (every 2 s, or on a key), the write fails with EIO and the view ends through the `cannot draw the screen` error (code 1, not 129). Window is microseconds; mention it, do not chase it.

## 4. The pty test plan works, with one change to the harness

Added to the `pty` module of `crates/minifactory-cli/tests/cli/view.rs`: `closing_the_controller_ends_the_view_with_129_within_1s`, `..._ends_view_all_with_129_within_1s`, `an_open_idle_terminal_keeps_the_view_running` (3 s, then `kill`). All pass with the fix; the two close tests fail without it (they would hang until the 5 s cap of my helper). Whole package: 623 unit + 988 integration tests pass, `cargo clippy -p minifactory-cli --all-targets -- -D warnings` clean, `cargo fmt` applied.

What the harness needed: `Viewer` keeps a second handle on the controller in a drain thread that blocks in `read`, so dropping `viewer.master` does not close the controller. I made the drain thread `poll` the master (10 ms) and honour a `stop` flag; `close_controller()` sets the flag, joins the thread, drops the master and keeps the slave open in the test (the child has no controlling terminal: no SIGHUP, exactly as the orphan). The child must be started as today (`NOCTTY`, no setsid). `OpenptFlags` has no `NONBLOCK`, so polling is the way; `rustix::event` in the tests comes from the `event` feature added for the binary.

The test does not need 1 s of slack: exits were ~1 ms after close.

## Verdict

The mission will have the effect it claims, if corrected. A view whose terminal is gone ends in about 10 ms with code 129, and an idle live terminal is untouched. The root cause is not where NB-0302 and the mission put it.

## How the reviewer measures

1. Build; in a scratch repo (`minifactory init`, `XDG_CONFIG_HOME` scratch), `tmux new-session -d "bash -c '<bin> view; sleep 60'"`, find the pid, `tmux kill-session`; the pid must be gone within 1 s (`/proc/<pid>` absent or zombie), for `view` and `view --all`. Before the change: still there, `strace -p` shows `read(0,"",1024)=0` in a loop, `/proc/<pid>/stat` fields 14+15 grow ~100 ticks/s.
2. The pty tests: close tests must fail on the base commit (a hang until the harness cap) and pass after.
3. Idle: `view` in a live tmux for 30 s, no key: alive, under 1 % CPU. Then `q`: code 0.
4. Always `ps` afterwards; `kill -9` any leftover.

## Corrections the mission needs

- Objective/milestone 1: crossterm does not report the zero-byte read at all (it spins inside `poll`/`read`), so "a read of end-of-file ... ends the loop" is wrong. Say: the hang-up is read from the terminal's file descriptor (`poll(2)` `POLLHUP`) before crossterm is called, and a hang-up is a new `Next` value.
- `touches` must add: `crates/minifactory-cli/Cargo.toml` (rustix `event` feature, needed for `poll`), `crates/minifactory-cli/src/overview.rs` and `crates/minifactory-cli/src/overview/screen.rs` (`view --all` has its own loop and its own `Terminal`; the milestone 2 requirement for `view --all` cannot be met inside `view.rs`), and `crates/minifactory-cli/src/overview/screen_tests.rs` (an exhaustive `match` on `Next` in `clone_key` stops compiling with the new variant). Or move the shared ending into `view.rs` and keep the overview change to one line per loop.
- Add the ending to the mission: on a dead terminal the view must not try to restore it and must not print (the two traps above: exit 1 from the failed write of the result and from `scoped`, exit 101 from ratatui's `eprintln!` in `Terminal::drop`). The code must be 129 and not a panic; a test must check 129 exactly (the 101 shows only when stderr is also the dead terminal, as in the pty test and in tmux). The prototype's `process::exit(129)` is a shortcut; a better ending lets `run` return `Output::with_code(129)` but needs `main::print` (outside touches) to keep the code when stdout is dead, or `scoped` to skip the restore on a hang-up.
- Say the test harness change: the drain thread must be stoppable (poll + flag), otherwise the controller cannot be closed; the `Viewer` drain at present holds a dup of the master.
- "Zero-byte read" in the notes for the coder (`read(0, "", 1024) = 0`): this is what the kernel returns, not what the code sees; and the report question "whether crossterm reports it as an error, an event or nothing": nothing, it loops.
- The "TERM on a closed terminal" first test is answered by the pty close test alone only if the harness can send TERM to a view that is still spinning; once the fix is in, there is no spinning view to test. Acceptable as the mission says, but the explanation of the TERM cause should be in the report from code reading (section 2 above), not a test.
- Platform note: `poll` on a pty slave whose master is closed gives `POLLHUP` on Linux (tested). On macOS this was not tested (no machine): keep the accepted risk, the mission cannot show it passes there.
- Orphans also occur with HUP ignored (nohup); the fix covers that too (`POLLHUP` does not depend on the signal).
