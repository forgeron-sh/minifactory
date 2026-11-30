+++
id = "MIS-0059"
title = "A session leaves a log the human can follow, and merge removes a worktree that holds a read-only drive"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0013", "DEC-0035", "DEC-0038", "DEC-0022"]
context = ["CLAUDE.md", "work/decisions/DEC-0038-a-session-leaves-a-log-the-human-can-follow.md", "work/decisions/DEC-0035-every-writing-command-checks-the-role-marker.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/watch.rs", "crates/minifactory-cli/src/view/model.rs", "crates/minifactory-store/src/worktree.rs", "crates/minifactory-store/src/drive.rs", "docs/getting-started.md"]
touches = [
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/run/watch.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/logs/tests.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/view/model.rs",
  "crates/minifactory-cli/src/view/draw.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "crates/minifactory-cli/src/view/draw_tests.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/logs.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/merge.rs",
  "crates/minifactory-store/src/worktree.rs",
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/tests/store/worktree.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Two things found by the first run with real agents (2026-11-30, a demo project on macOS).

1. **No live view of a session.** `orchestrate` printed nothing while an agent worked. DEC-0038 (accepted) settles what to build: `run` copies what the agent writes to a local log per session, `minifactory logs` prints and follows it, `view` shows its last lines. Read DEC-0038 in full: it is the specification.

2. **`merge` could not remove a mission's worktree.** After a valid review, `orchestrate` merged MIS-0002 and then printed `MIS-0002 worktree kept: cannot remove the worktree of MIS-0002: git worktree refused: error: failed to delete '…/.minifactory/worktrees/MIS-0002': Permission denied`. In that worktree, `.minifactory/drives/DRV-0002/` and everything under it had no write permission: a drive restored with `read_only` (`write_files` and `make_read_only` in `crates/minifactory-store/src/drive.rs`). `git worktree remove` cannot delete files in a folder its owner cannot write. `remove_mission_worktree` in `crates/minifactory-store/src/worktree.rs` must make the drives under the worktree's `.minifactory/drives/` writable again (reuse `make_writable` of `drive.rs`, made `pub(crate)`) before it calls `git worktree remove`, and only there: never a file outside that folder. The check for uncommitted changes stays before it, unchanged.

## Milestones

1. **The worktree with a read-only drive is removed.** A store test in `tests/store/worktree.rs`: a mission worktree whose `.minifactory/drives/<DRV>/` is read-only (made so by the same function the store uses) is removed by `remove_mission_worktree`, and its branch kept. A CLI test in `tests/cli/merge.rs`, if the existing helpers allow it without new fixtures, that `merge` prints `worktree removed` in that case. Note: tests that run as root pass whatever the permissions; say in the report whether the test environment is root, and if it is, keep the test and state that it proves nothing there.

2. **`run` writes the session log.** In `run.rs` (or `run/watch.rs`, where the child is waited on), the agent's stdout and stderr are piped instead of inherited, and a copier writes each chunk, as read, both to the log and to `run`'s own stdout or stderr. The log path is `<git common dir>/minifactory/sessions/<SES-ID>.log`, its folder created if needed; the session's identifier is the one `run` already records. Requirements:
   - The child's output reaches `run`'s stdout and stderr as before, in order per stream; a test of `run` that reads the agent's output today still passes unchanged.
   - Every byte the child writes is in the log once the session ends, including when it is stopped by `--timeout` (exit 124) and when it exits non-zero.
   - The copy never blocks the child: both streams are drained concurrently (two threads, or one per stream), so a child filling one pipe is not stuck.
   - A failure to create or write the log is one warning line on stderr naming the path, and the session goes on with output still forwarded; it never fails `run`.
   - The detached-descendant sweep (DEC-0036) and the process-group handling are unchanged. If piping instead of inheriting changes whether the child sees a terminal, say it in the report.
   A CLI test in `tests/cli/run.rs` with a stand-in agent that writes known lines to stdout and stderr: after `run`, the log of the new session holds them all and `run`'s own output still does.

3. **`minifactory logs`.** New subcommand `logs <ID>` in `cli.rs`, a read command in `Command::writes` (DEC-0035), its code in a new `src/logs.rs` with unit tests in `src/logs/tests.rs`:
   - `<ID>` is a session (`SES-NNNN`) or a mission (`MIS-NNNN`); a mission means its latest session by start. Any other kind is refused with a fix line.
   - Prints the last `-n <N>` lines (default 10) of the log. A log with fewer lines prints them all; a last line without a newline is printed too.
   - `-f` then keeps printing what is appended, polling about every 500 ms, until the session has an end recorded, then prints what remains and exits 0. Ctrl-C exits too.
   - A session with no log (launched before this mission, or on another machine): one line saying so, with `minifactory board <MIS>` as fix, exit 1. A mission with no session: same, naming the mission.
   - `--json` gives `{ "session": "SES-…", "path": "…", "lines": [ … ] }` without `-f`; `--json` with `-f` is refused.
   CLI tests in a new `tests/cli/logs.rs`, registered in `tests/cli/main.rs`: last lines of a session, of a mission, `-n`, missing log, `-f` on an ended session returns at once.

4. **`view` shows the last lines of a running session.** In the detail of a mission or session that has a running session, below what it shows today, the last lines of that session's log (as many as fit, at most 10), read again on each refresh. No log: nothing shown, no error. Tests in the existing view test files, on the model and the drawing, following their style.

5. **The guide.** In `docs/getting-started.md`: a row for `minifactory logs` in the table of section 5; in section 3, after the Claude Code example, a short paragraph: the log, where it is, that it is never pushed, and the option `--output-format stream-json --verbose` for a live log, with its trade-off (`orchestrate` prints JSON lines) and one example line to read it with `jq`, marked as not run while writing. In the same section, one short paragraph that the agent CLI loads the user's own settings and hooks, which apply to the agents too, and that for Claude Code `"--setting-sources", "project,local"` in `command` leaves the user's settings out; add that argument to the example. These two were verified on a real machine on 2026-11-30: the hook problem and the flag's effect.

## Checklist

- [ ] No unwrap, panic or `let _ =` on a fallible result outside tests; exhaustive matches on project enums.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- [ ] `report.md` in this folder, saying what was checked on which OS.

## Out of scope

- Removing or rotating logs (DEC-0038 leaves it to a later decision).
- Reading or pretty-printing any vendor's format.
- The resume of a coder on a running mission (MIS-0058).
