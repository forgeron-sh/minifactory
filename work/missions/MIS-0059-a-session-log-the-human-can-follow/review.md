# Review of MIS-0059, round 1

- Reviewed head: `79136b9` (base `bce1b8e`), lane full.
- Verdict: **valid**. No blocking finding, no chore.

## Commands at the reviewed head

- `cargo fmt --all -- --check`: no change.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: 345 + 494 (1 ignored) + 278 + 277 + 1 + 2 passed, 0 failed. Same counts as the report.
- The test environment is root (`id -u` = 0).

## Checklist

| Line | Covering test | Fails before? |
| --- | --- | --- |
| M1 store: read-only drive removed, branch kept | `store/worktree.rs::a_remove_deletes_a_worktree_that_holds_a_read_only_drive_and_keeps_the_branch` | As uid 65534 at `c2a45e6`: fails, `failed to delete '…/MIS-0030': Permission denied`. As uid 65534 at head: passes. As root: passes at both. The coder's claim holds. |
| M1 CLI: `merge` prints `worktree removed` | `cli/merge.rs::a_mission_worktree_holding_a_read_only_drive_is_removed_by_the_merge` | As uid 65534: fails against the binary of `c2a45e6`, passes against head (all 29 `merge::` tests pass as uid 65534). |
| M2 output still reaches `run`'s stdout/stderr | `cli/run.rs::the_session_log_holds_what_the_agent_wrote_and_run_still_prints_it`; existing `the_session_inherits_stdin_stdout_and_stderr` unchanged | yes (3 `session_log` tests fail against the old binary) |
| M2 every byte in the log, non-zero exit and exit 124 | `…_is_whole_when_the_agent_exits_non_zero`, `…_keeps_what_was_written_before_a_timeout` | yes |
| M2 both streams drained concurrently | `logs::tests::a_child_that_fills_both_pipes_is_not_blocked_and_all_is_kept` | yes, at `44bc07a` |
| M2 unwritable log is one warning, never fails `run` | `logs::tests::a_log_that_cannot_be_written_does_not_stop_the_session` | no (passes on the stub; the report says so). I checked the line by hand, below. |
| M2 sweep and process group unchanged | `session.rs` not in the diff; existing timeout and detached-descendant tests pass | n/a |
| M3 `logs`: session, mission, `-n`, missing log, mission with no session, `-f` on ended session, `-f` follows, `--json`, `--json -f` refused, read command | `cli/logs.rs` (12 tests) | 12 of 12 fail against the old binary |
| M4 view detail, refresh, no log | `view/tests.rs` (3 new), `view/draw_tests.rs` (2 new) | 5 of 5 fail at `01a9c6c` |
| M5 guide | read of the diff | n/a |
| No unwrap/panic/`let _ =`; exhaustive matches | read of the diff: `resolve` matches `EntityId` without `_`; `Command::writes` lists `Logs` | n/a |
| fmt, clippy, tests | above | n/a |
| `report.md` says OS | yes: Linux, root | n/a |

## Points the coder asked me to judge

1. **Root.** I confirmed it, see M1 above.
2. **Terminal.** Nothing in `run` depends on whether the agent's stdout or stderr is a terminal: the only switch, `own_group` in `session.rs`, depends on the deadline. stdin stays inherited. One effect the report does not mention, and it helps: a session in its own group (with `--timeout`) that writes now goes to a pipe, so `tostop` can no longer stop it for writing to the terminal.
3. **`view` trims in `draw.rs`.** Acceptable: `draw_tests::on_a_short_screen_the_detail_shows_as_many_of_the_newest_lines_as_fit` covers it. The wrapped-line case is note 4.

## What I tried to break

All from a scratch copy of the CLI tests at head, outside the repository, with its own build directory, using the real binary.

- **Both pipes full.** An agent writes 200,000 lines to stderr, then 200,000 to stdout. It is not stuck (115 ms); `run`'s stdout, stderr and the log each hold all 200,000 lines of their stream.
- **Bytes lost on timeout (exit 124).** An agent that loops printing as fast as it can, `--timeout 1`, one run on stdout and one on stderr. Exit 124. Byte for byte, what `run` forwarded equals the log: 12,029,400 bytes on stdout, 6,500,919 bytes on stderr. Nothing lost.
- **Both streams at timeout.** The same with both streams at once: no byte lost in total, but the log interleaves by chunk, so a line can be cut by a piece of the other stream (note 2).
- **DEC-0036 sweep.** An agent that starts a `setsid` loop writing to stdout every 0.1 s, then sleeps, with `--timeout 1`. `run` exits 124 after 1.1 s, the detached loop is gone, and the log holds the agent's line. The sweep closes the pipe as it should.
- **Background descendant on a normal exit.** An agent that runs `(sleep 4; echo late) &` and exits 0. Note 1.
- **Unwritable log.** `.git/minifactory/sessions` made a file: one line, `minifactory: cannot write the session log …/SES-0001.log: File exists (os error 17)`, exit 0, agent output still forwarded.
- Concurrency tests, five times in a row (`fills_both_pipes`, plus `follow` and `session_log` in `tests/cli`): all pass, 3.51 to 3.58 s each run.

## Process

- Tests were committed before code in every milestone: `c2a45e6` before `3197a93`, `44bc07a` before `ddb7fc3`, `729ffd7` before `742af21`, `01a9c6c` before `3e8a713`. Each tests commit compiles alone (all four built).
- Every changed file is in `touches`, plus `report.md`.
- No dependency added. No line removed from any existing test: the test diffs only add.
- `make_writable` is now `pub(crate)`, as the mission asks. It is called only on `<worktree>/.minifactory/drives`, after the uncommitted-changes check, which did not change.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0059 review 1, note 1"
file = "crates/minifactory-cli/src/logs.rs"
commit = "79136b9"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

An agent that leaves a background process holding its stdout when it exits normally (an agent that starts a dev server or a watcher in the background) now delays `run` by the 2-second drain. After that, what the process writes reaches neither `run`'s stdout nor the log. Once `run` exits, the process writes into a pipe with no reader, so it gets EPIPE or SIGPIPE, which can kill it. Before this mission it wrote to the caller's terminal. Reproduced with an agent `(sleep 4; echo late) & exit 0`: the old binary returned in 32 ms and `late` reached its stdout; the new one returns in 2.04 s, and `late` reaches neither its stdout nor the log. This does not block: the mission's lines are about the child, and the report states the trade-off.

A later mission could hand the read ends to the descendant on exit, or document that background processes of an agent lose their output. Small either way.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0059 review 1, note 2"
file = "crates/minifactory-cli/src/logs.rs"
commit = "79136b9"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The log interleaves stdout and stderr by chunk, in arrival order, as DEC-0038 says. A line of one stream can therefore be cut by a chunk of the other. With an agent that loops on both streams under `--timeout 1`, no byte is lost, but counting `tick ` in the log gives 5 fewer than in `run`'s stdout plus stderr, because some were split. For `--output-format stream-json`, a stderr write that lands inside a JSON line breaks the `jq` example of the guide on that line.

The guide could say that `jq` may need `-R 'fromjson?'`. Prefixing by stream would change DEC-0038.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0059 review 1, note 3"
file = "crates/minifactory-cli/src/logs.rs"
commit = "79136b9"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`logs -f` stops only when the session has an end recorded. A `run` killed by SIGKILL, or a machine that crashed, never records one, so `-f` on that session polls until Ctrl-C. This is what milestone 3 says, read literally. The heartbeat could tell a lost session apart (DEC-0034).

A later mission could stop `-f` when the heartbeat is stale. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0059 review 1, note 4"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "79136b9"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`draw_detail` keeps as many log lines as the body's height minus the detail's line count, and counts a wrapped line as one. On a narrow screen the newest log line can fall below the bottom, and the detail has to be scrolled. The coder states this; the fix needs `Detail` in `app.rs`, which was outside the touches.

A later mission could count wrapped lines by width. Small.
```

The coder's two candidates also stand: `orchestrate` sessions get a log through `run`; a `DRIVES` constant would replace the `"drives"` literal in `worktree.rs`.

## Notebook upkeep

Open notes on files this mission touched: NB-0095 and NB-0169 (`run.rs`), NB-0151 (`view/draw.rs`). This mission does not change what they describe, so all three stay open.
