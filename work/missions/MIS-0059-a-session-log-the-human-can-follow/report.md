# MIS-0059 report

Complete: 5 of 5 milestones; fmt, clippy (`--workspace --all-targets -D warnings`) and `cargo test --workspace` pass on the commit that adds this report's parent (counts below). Checked on Linux (x86_64, kernel 6.18), running as root. Nothing was run on macOS.

## What was built

- **Milestone 1.** `remove_mission_worktree` makes `.minifactory/drives/` of the worktree writable (`make_writable` of `drive.rs`, now `pub(crate)`) after the uncommitted-changes check and before `git worktree remove`. It acts only under that folder, and not when `drives` is itself a link (`make_writable` ignores a non-folder).
- **Milestone 2.** `src/logs.rs`: `capture` pipes the agent's stdout and stderr, one thread per stream, each chunk written to the log (one shared handle, arrival order) and to `run`'s own stdout or stderr, flushed. `run` calls it just before the spawn and `finish` right after the wait, before the end of the session is recorded. A log that cannot be created or written is one `minifactory: cannot write the session log <path>: <cause>` line and the copy goes on.
- **Milestone 3.** `minifactory logs <SES|MIS> [-n N] [-f] [--json]`, a read command; `tail` reads from the end of the file in chunks.
- **Milestone 4.** `view::model::detail` appends the last 10 lines of the log of the latest running session of the item (session or mission); `draw_detail` keeps as many of the newest as the body height allows.
- **Milestone 5.** `docs/getting-started.md`: example gets `"--setting-sources", "project,local"`; two paragraphs in section 3 (settings and hooks; the log, its place, never pushed, `stream-json --verbose` and its trade-off, one `jq` line marked not run); a row for `logs` in section 5. Section 6 is untouched (MIS-0058).

## Rulings

- **`session.rs` is outside `touches`.** The child is spawned there from a `Command` taken by value. Instead of changing it, `run` makes two OS pipes (`std::io::pipe`), gives the write ends to the `Command` as stdout and stderr, and keeps the read ends. `spawn_and_wait_with` drops the command when it returns, which closes the parent's write ends, so the copiers see the end of the stream. The signal handling, the process group and the sweep of DEC-0036 are unchanged.
- **A pipe held by a descendant.** `finish` waits at most 2 seconds for a copier whose pipe a detached descendant still holds, then leaves it. Cost if wrong: bytes such a descendant writes after that are lost from the log.
- **Terminal.** Piping changes what the agent sees: stdout and stderr are no longer a terminal (stdin still is). An agent that colours or buffers by `isatty` now does not colour and may buffer by block. This is why the guide says `-p` fills the log at the end.
- **"As many as fit" in `view`.** `Detail` (in `app.rs`, outside `touches`) holds text only, so the model adds the 10 lines and `draw` trims the oldest by the count of lines of the screen. A wrapped line counts once, so a very narrow screen can push the last log line past the bottom; the detail scrolls.
- **`logs -f` and the end.** It reads the session's end first, then the file, so what was written before the end is printed. Ctrl-C ends it with the default action (code 130).
- **A session or mission id of another kind** is refused with a fix line naming `SES-0001`/`MIS-0001`.

## Checklist

| Line | Proof | Evidence |
| --- | --- | --- |
| M1 store: read-only drive removed, branch kept | `store/worktree.rs::a_remove_deletes_a_worktree_that_holds_a_read_only_drive_and_keeps_the_branch` | as uid 65534: fails before (`failed to delete … Permission denied`), passes after. As root it passes before and after: **the test environment is root, so the run in this report proves nothing for M1; the non-root run does.** |
| M1 CLI: `merge` prints `worktree removed` | `cli/merge.rs::a_mission_worktree_holding_a_read_only_drive_is_removed_by_the_merge` | passes as root and as uid 65534 with the fix; not run as non-root on the old code |
| M2 output reaches `run`'s stdout and stderr | `cli/run.rs::the_session_log_holds_what_the_agent_wrote_and_run_still_prints_it`; `the_session_inherits_stdin_stdout_and_stderr` unchanged and passing | |
| M2 every byte in the log, also at timeout and non-zero | `…_is_whole_when_the_agent_exits_non_zero`, `…_keeps_what_was_written_before_a_timeout` (exit 124) | the three `session_log` tests fail without the change in `run.rs` |
| M2 never blocks the child | `logs::tests::a_child_that_fills_both_pipes_is_not_blocked_and_all_is_kept` (1 MB on each stream) | |
| M2 failure to write the log is a warning, never fails | `logs::tests::a_log_that_cannot_be_written_does_not_stop_the_session` | passes before the code too (stub did nothing): it guards the behaviour; the warning line is not asserted (it goes to the test process's stderr) |
| M2 sweep and group unchanged; terminal | `session.rs` untouched; `run_detached`, timeout tests pass | see "Terminal" above |
| M3 session, mission (latest by start), `-n`, last line without newline | `cli/logs.rs` (11 tests) | all fail against the empty command, pass after |
| M3 missing log / mission with no session: one line, `board`, exit 1 | `a_session_with_no_log_says_so_and_names_board`, `a_mission_with_no_session_says_so_and_names_board` | |
| M3 `-f` on an ended session returns at once; `-f` follows then exits 0 | `follow_on_an_ended_session…`, `follow_prints_what_is_appended_then_what_remains_when_the_session_ends` | |
| M3 `--json`; `--json -f` refused; read command | `json_gives_the_session_the_path_and_the_lines`, `json_with_follow_is_refused`, `logs_is_a_read_command_an_agent_may_run` | the last passes against the stub too: guards `Command::writes` |
| M4 view detail, no log shows nothing, refresh rereads | `view/tests.rs` (5 tests), `view/draw_tests.rs` (2) | fail before, pass after |
| M5 guide | `git diff docs/getting-started.md` | not run: `view` and the `jq` line; the flags are those of the mission's note |
| No unwrap/panic/`let _ =`; exhaustive matches | read of the diff | `thread.join().ok()` and `.ok()` on the pipe-less fallback are explicit and commented |
| fmt, clippy, tests | below | |

## Commands on the final commit

- `cargo fmt --all`: no change. `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: 345 + 494 (1 ignored) + 278 + 277 + 1 + 2 passed, 0 failed.
- `cargo test -p minifactory-cli --test cli race`, three times: 6 passed each.

## Notebook candidates

- `run` and `orchestrate` each call the spawn separately; `orchestrate` (`orchestrate.rs:760`) still lets the agent inherit stdout and writes no log. DEC-0038 names `run`; a session started by `orchestrate` has no log. Not changed (outside `touches`).
- A `DRIVES` constant for `.minifactory/drives` would remove the literal in `worktree.rs`.
