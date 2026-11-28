+++
id = "MIS-0053"
title = "run adopts and stops the detached descendants of a timed out session on Linux"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0036"]
context = ["CLAUDE.md", "work/decisions/DEC-0036-detached-descendants-are-caught-by-a-subreaper-on-linux.md", "work/notebook/NB-0049-a-detached-descendant-escapes-the-timeout.md", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-cli/src/cli.rs"]
touches = [
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/tests/cli/run_detached.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
]
drives = []
+++

## Objective

With `--timeout`, `run` starts the session in a process group of its own and, at the deadline, `stop_group` in `crates/minifactory-cli/src/session.rs` sends TERM to that group, waits `GRACE` (2 seconds), then sends KILL. A descendant that calls `setsid` or `setpgid` leaves the group and outlives the timeout (NB-0049). DEC-0036 (accepted) settles it on Linux: the process sets itself as a child subreaper before it spawns a timed session, so a detached descendant whose parents are gone becomes its child; after the group is stopped, it gives each such child TERM, the grace, then KILL, and reaps them until none is left. After this mission, on Linux, `minifactory run --timeout N` leaves no descendant of the session running and no zombie of its own, whether the descendant stayed in the group or left it; without `--timeout`, and on macOS and Windows, nothing changes, and `run --help` says so for `--timeout`. The work is in `spawn_and_wait` of `session.rs` (exists), which `run` calls through `spawn_and_wait_with`; `run.rs` is unchanged.

## Scope

**Out of scope.**
- Any edit to `run.rs`, `checks.rs`, `orchestrate.rs`, `tests/cli/run.rs` or `tests/cli/common.rs`: missions running in parallel edit `run.rs` and `tests/cli/run.rs`, and the change needs neither.
- A cgroup, or any mechanism on macOS or Windows: DEC-0036 chose the subreaper on Linux only.
- A signal that `run` catches (INT, TERM, HUP) and passes to the session: it still reaches the group only. DEC-0036 is about the timeout.
- Stopping the detached descendants of a timed session that ends on its own before its deadline: a session that ends in time is not stopped today, and DEC-0036 stops only at the deadline. They keep running.
- A test through `orchestrate`: it launches each session through the `run` binary with `--timeout` (DEC-0036, Consequences), so the binary test of `run` covers it. The help of `orchestrate --timeout` is unchanged.
- Any new crate, feature or `Cargo.toml` change: `rustix` 1.1.6 with `process` has everything (verified, see Notes).

**Accepted risks.**
- macOS is not compiled in this mission: its target is not installed and cannot be fetched offline. The Windows target is installed and is checked; for macOS the reviewer checks that every use of the subreaper and of `/proc` is under `cfg(target_os = "linux")`.
- A timeout takes up to one more grace (2 seconds) when a detached descendant ignores TERM: DEC-0036 orders TERM, the grace, then KILL for them after the group.
- A descendant that, in every grace, starts a new detached child before it is killed keeps the sweep going one grace per generation. The threat is an agent's tool shell started detached by accident, not a hostile agent.
- A descendant handed to a daemon manager, or to a subreaper that is no descendant of the session, is not caught (DEC-0036, Consequences).
- `checks` (and `merge`, through `checks`) also call `spawn_and_wait` with a deadline, so their timed checks get the same subreaper and sweep. They run one check at a time, as `run` runs one session; restricting the change to `run` would need an edit of `run.rs`.
- A detached descendant adopted during a timed session that ended in time, and that dies before the process exits, stays a zombie until the process exits. Bounded by the life of `run` or `checks`.
- A failure to set the subreaper cannot be caused on a real kernel: it is reached through a test-only switch, as `fail_next_poll` reaches a failed poll.

**Review focus.**
- A wait on any child (`waitpid` with no pid, `rustix::process::wait`) that takes the exit status of a `git` the push thread of `run` spawned and waits for (milestone 3).
- A sweep that ends while a member of the session's group is still exiting, before its detached children are reparented, and so misses them (milestone 3).
- The group's grace made longer because group members that died after their parent are now zombies of the process, which nobody reaps during the grace (milestone 3).
- The subreaper set without a timeout, or still set after `spawn_and_wait` returns (milestone 2).
- A test that passes on the old code, or that takes a reused pid or a zombie for a stopped process (milestones 3 and 4).

## Milestones

1. **A process's parent, group and start time read from `/proc`, tests first.** A pure function in `session.rs`, compiled on Linux and in tests, takes the text of `/proc/<pid>/stat` and gives the process's state, parent pid, process group and start time (fields 3, 4, 5 and 22), reading after the last `)` so that a command name holding spaces or parentheses is no field; text it cannot read gives `None`, not a panic. The pattern is `parse_sig_ign` (exists): pure, tested on literal text. Unit tests in `session.rs`, written first: a plain name (`1234 (sleep) S 1 1234 1234 ...`), a name `a) (b c` that holds `) (` and spaces, an empty text, a text cut before field 22, and a field that is not a number each give the stated result. Leaves every use of the function to milestone 3.

2. **The subreaper is set for a timed session only and cleared at its end, tests first.** On Linux, `spawn_and_wait` sets the process as a child subreaper (`rustix::process::set_child_subreaper`) before it spawns a session with a deadline, and clears it before it returns, by every path (`Exited`, `Interrupted`, `TimedOut`, `NotWaited`); without a deadline it never touches it. When setting it fails, one line goes to stderr through `output::warn_now` (exists) that names the subreaper and the cause, and the session runs and is stopped as today. A test-only thread-local switch, as `FAIL_NEXT_POLL` (exists), makes the next set fail. Tests in the `children` module of `session.rs` (exists: each runs in a child of the test binary, so the process-wide attribute reaches no other test), written first: in `tick`, `rustix::process::child_subreaper()` is `Some` for a timed session and `None` for an untimed one, and it is `None` after `spawn_and_wait` returns, both for a session that exits in time and one that times out; with the switch on, the child's stderr is exactly one line containing `subreaper`, and the session ends `TimedOut` with its group stopped. On other unix targets the code compiles to nothing new. Leaves the sweep to milestone 3.

3. **After a timeout, the detached descendants are stopped and reaped, tests first.** On Linux, once `stop_group` has stopped the group, while the subreaper is set, `spawn_and_wait` finds the adopted children: the processes whose parent (milestone 1) is this process and whose group is not this process's group (`getpgrp`), found by reading `/proc/<pid>/stat` for every numeric entry of `/proc`. It gives each TERM, the grace, then KILL, through `stop` (exists, reuse), and reaps each with `waitpid` on its own pid only; it scans again until a scan finds no adopted child and the session's group is empty, or until the group stays non-empty with no adopted child for one grace. During the group's grace, adopted children that exited are reaped, so a group whose processes all ended is seen empty before the grace ends, as today. A process that vanished between the scan and the signal is no error. Tests in the `children` module, written first, each with a deadline of 1 second, each detached process writing its pid and start time to a file before the agent goes on, with its stdio on `/dev/null`: (a) `setsid sh -c '...; exec sleep 30' &` is gone when `spawn_and_wait` returns: its `/proc/<pid>/stat` is absent or holds another start time, read at once, so a zombie fails; (b) the same with `set -m`, which puts the background job in a group of its own (the `setpgid` case); (c) a detached process with TERM ignored is gone, and the call took at least 3 seconds and less than 8; (d) a detached process that starts a second detached process and waits: both are gone; (e) a group member left behind by its exited subshell (`(sleep 30 &)`) and ended by TERM: the call takes less than 2.5 seconds; (f) a `sleep 3` spawned with `std::process::Command` by another thread during the session, in this process's group, whose `wait()` returns `Ok` with a success status after `spawn_and_wait` returned; (g) without a deadline, a `setsid` descendant of a session that exits is still running after `spawn_and_wait` returns (the test then kills it). (a) to (d) fail on the code before this milestone; (f) fails for a wait on any child. Leaves the binary test and the help to milestone 4.

4. **`run --timeout` stops a detached descendant, and its help says where, tests first.** The doc comment of `run`'s `--timeout` in `cli.rs` (exists, that one comment and nothing else of `cli.rs`) adds that on Linux a descendant that leaves the group is stopped too, and that on macOS and Windows such a descendant can outlive the timeout. A new file `tests/cli/run_detached.rs`, declared in `tests/cli/main.rs` under `#[cfg(test)] #[cfg(unix)]` like `held`, with `Setup::new`, `Setup::config`, `Setup::run_with` and `CODER` (exist in `tests/cli/run.rs`, used, not edited) and an agent script of its own written outside the repository: on Linux, `minifactory run` with `--timeout 1` whose agent starts `setsid sh -c '...; exec sleep 300' &` with its stdio on `/dev/null`, records its pid and start time, then waits: `run` exits non-zero with its one `timed out after 1 second` stderr line, and within 5 seconds after it the process's `/proc/<pid>/stat` is absent, holds another start time, or shows state `Z` or `X`. On every unix target, `minifactory run --help` contains `macOS` and `Windows`. The first test fails before milestone 3. `cargo check -p minifactory-cli --target x86_64-pc-windows-gnu --offline` passes.

## Checklist

- [ ] The text of `/proc/<pid>/stat` gives state, parent, group and start time for a plain name and for a name holding `) (` and spaces, and `None` for an empty text, a text cut before field 22 and a field that is not a number. Shown by unit tests in `session.rs` (milestone 1).
- [ ] On Linux, while a timed session runs, the process is a child subreaper; while an untimed one runs, it is not; after `spawn_and_wait` returns, from a session that exited in time and from one that timed out, it is not. Shown by tests of the `children` module of `session.rs` that read `child_subreaper()` (milestone 2).
- [ ] When setting the subreaper fails, stderr holds exactly one line naming `subreaper` and the cause, and the session still times out with its group stopped. Shown by a `children` test with the test-only switch (milestone 2).
- [ ] On Linux, at the timeout, a descendant that left the group, by `setsid` and by `set -m` (its own group), is stopped and reaped before `spawn_and_wait` returns: its `/proc` entry is absent or holds another start time, read at once. Shown by `children` tests (a) and (b) that fail before the change (milestone 3).
- [ ] On Linux, at the timeout, a detached descendant that ignores TERM is killed after the grace (the call takes at least 3 and less than 8 seconds with a 1-second deadline), and a detached descendant of a detached descendant is stopped too. Shown by `children` tests (c) and (d) (milestone 3).
- [ ] A group whose processes all end on TERM, one of them orphaned inside the group, is not waited the whole grace: the call takes less than 2.5 seconds. Shown by `children` test (e) (milestone 3).
- [ ] A child of the process in its own group, spawned by another thread during the session, keeps its exit status for its own `wait()`: the sweep waits on no pid but adopted ones. Shown by `children` test (f) (milestone 3).
- [ ] Without a deadline, nothing changes: a `setsid` descendant of a session that exits is still running when `spawn_and_wait` returns. Shown by `children` test (g) (milestone 3).
- [ ] On Linux, `minifactory run --timeout 1` with an agent that starts a `setsid` descendant exits non-zero with its one timeout line, and the descendant is gone within 5 seconds, judged by pid and start time. Shown by a binary test in `tests/cli/run_detached.rs` that fails before milestone 3 (milestone 4).
- [ ] `minifactory run --help` names macOS and Windows for `--timeout`, shown by a binary test in `tests/cli/run_detached.rs`; `git diff` of `cli.rs` touches only that doc comment (milestone 4).
- [ ] The existing tests of `session.rs` and the timeout tests of `tests/cli/run.rs` pass unchanged; `git diff --stat` shows no change outside `touches`, and none to `Cargo.toml` or `Cargo.lock`.
- [ ] `cargo check -p minifactory-cli --target x86_64-pc-windows-gnu --offline` passes, and every use of the subreaper and of `/proc` added by this mission is under `cfg(target_os = "linux")` (or `test` for the pure function).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0036 is the rule; NB-0049 the note it settles. `session.rs` holds `spawn_and_wait`, `stop_group`, `stop`, `GRACE`, `FAIL_NEXT_POLL` and the `children` test module whose pattern milestones 2 and 3 follow. `tests/cli/run.rs` holds `Setup`, `CODER`, the fake agent and `the_timeout_kills_the_session_and_its_children_and_leaves_no_process` with its `alive` helper, the pattern of milestone 4; use it, do not edit it. `cli.rs` holds the help of `--timeout`.

**Choices made by the author.**
- The rustix check, done while writing: `Cargo.lock` has `rustix` 1.1.6; the CLI depends on it on unix with `process` (and `system`). In that source, `set_child_subreaper(Option<Pid>)` and `child_subreaper()` are in `process/prctl.rs`, built on Linux with `process`; `waitpid(Option<Pid>, WaitOptions)`, `WaitOptions::NOHANG`, `getpgrp`, `getpid` and `Pid::from_raw` are safe and present. A probe crate with `#![forbid(unsafe_code)]` and those features set, read and cleared the subreaper, and `waitpid` on a pid that is no child gave `ECHILD`. No new crate, feature or unsafe code. `child_subreaper()` gives `Some(Pid(1))` when set: test `is_some()`, not the value.
- No wait on any child. `run`'s push thread spawns `git` (`minifactory-store/src/transport.rs`) and waits for it with `std`; a wait on any child could take that status, and the push would fail with `ECHILD`. Adopted children are told from it by their group: `git` stays in `run`'s group, the session and everything detached from it do not. Waiting on an adopted child's own pid is safe from pid reuse, because a pid that is still this process's child, alive or zombie, cannot be given to another process.
- The scan reads `/proc/<pid>/stat` for each numeric entry of `/proc`, not `/proc/self/task/*/children`, which exists only with a kernel option and lists children per thread.
- The subreaper is set for a timed session only and cleared at its end, as DEC-0036 says ("before it spawns a session with a timeout"): a process that runs untimed sessions after a timed one adopts nothing.
- The sweep comes after the group's stop, not with it: DEC-0036 orders it so, and a detached descendant is only adopted once its parents in the group are gone.
- The test oracle: a pid alone could be reused, and a zombie still has its `/proc` entry. Each detached process records its pid and its start time (field 22, unchanged by `exec`). In the `children` tests, the process that ran the session is the one that must have reaped, so the entry is read at once and a zombie fails. In the binary test, `run` has exited and the system reaps what it left, so state `Z` or `X` counts as gone and the check polls for 5 seconds, as the existing timeout test does.
- The detached processes in tests send their stdio to `/dev/null`, so that one left behind by a failing build does not hold the pipe a test reads and hang it; their sleeps are 30 seconds in `children` tests.
- The failure warning is testable only through a test switch; the line goes through `output::warn_now`, so `run.rs` needs no change.
- The binary test is in a new file, so that `tests/cli/run.rs`, which a parallel mission edits, stays untouched; the only edit to `tests/cli/main.rs` is its declaration. The `cli.rs` hunk is the help line of `run --timeout` only; another mission edits `cli.rs` elsewhere.
- Difficulty `high`: small in size, but new process semantics, a shared process-wide attribute, a push thread whose children must not be reaped, and an oracle that a zombie or a reused pid can fool. Model `sonnet`: the coder runs on `sonnet` at every difficulty (`work/FLOW.md`, DEC-0008); the reviewer of a `high` mission runs on `opus`.

**Existing code to reuse.** `stop`, `sent`, `GRACE`, `POLL`, `stop_group`, the `children` module (`child`, `output_of`, `sh`, `child_entry`) and `FAIL_NEXT_POLL` in `session.rs`; `output::warn_now`; `Setup`, `CODER` and the `alive` pattern in `tests/cli/run.rs`.

**Stop conditions.** Stop and say so in the report when:
- the change needs an edit of `run.rs`, `checks.rs`, `tests/cli/run.rs`, `Cargo.toml` or `Cargo.lock`, or unsafe code;
- an existing test of `session.rs` or of `tests/cli/run.rs` must change to pass;
- telling adopted children from the push thread's children needs more than the process group.

**Notebook.** This mission settles NB-0049.
