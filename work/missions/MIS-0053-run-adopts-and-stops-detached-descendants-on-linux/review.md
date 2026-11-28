# MIS-0053 review

Reviewed head: `0dbbb1fa75a5c1301dcb545f9d3623c532e4a8ba` of `claude/mis-0053-coder` (base `c92ea7d0b73d02c4b5af41a99c47ca43be744288`). Lane full, difficulty high.

**Verdict: valid, chores pending.** No blocking finding.

Chores (the coder completes them, the orchestrator checks them):

1. Checklist line "The report maps each checklist line to the test or command that proves it, with its output": `report.md` names a test per line but gives no output for most lines (lines 1 to 8 and 10). Add the observed output (the test's `ok`, or the `say` line it checks).
2. `report.md` says "Final commit: see the push message". Write the hash.

At this head, on Linux, a timed session runs under a child subreaper that is cleared by every path. After the group is stopped, every adopted child outside the process's own group gets TERM, the grace and then KILL, and is reaped by its own pid only. A descendant detached by `setsid` or `set -m` is gone when `spawn_and_wait` returns, and `minifactory run --timeout 1` leaves none behind.

## Commands (at `0dbbb1f`)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 305 + 413 (1 ignored, not touched) + 270 + 247 + 1 + 2 passed, 0 failed.
- `session::tests::children` five times in a row: 16 passed each time, 4.11 s, 4.11 s, 4.11 s, 4.11 s, 4.09 s.
- `cargo test -p minifactory-cli --test cli run_detached`: 2 passed, 1.11 s.
- `cargo check -p minifactory-cli --target x86_64-pc-windows-gnu --offline`: fails in this container with "attempting to make an HTTP request, but --offline was specified". The Windows dependencies are not cached here, so this is the environment and not the code. Without `--offline` (target added with `rustup`): `Finished`. CI runs the same check without `--offline`.
- `git diff --stat c92ea7d 0dbbb1f`: `cli.rs` (+3/-1, only the `--timeout` doc comment), `session.rs`, `tests/cli/main.rs` (only the declaration), `tests/cli/run_detached.rs` (new), plus `report.md` and `notes/notes.md`. No `Cargo.toml`, `Cargo.lock`, `run.rs` or `tests/cli/run.rs` change.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| `/proc/<pid>/stat` parsed: plain name, name holding `) (` and spaces, `None` for empty, cut before 22, not a number | `proc_stat_reads_state_parent_group_and_start_of_a_plain_name`, `proc_stat_reads_after_the_last_parenthesis_of_a_name_that_holds_some`, `proc_stat_gives_none_for_text_it_cannot_read` (I counted the fields of the literal texts: field 22 is where the test says, and the cut text ends at field 21) | pass; the first two fail on the stub of `1b9a2c0` |
| Subreaper while timed, not untimed, cleared after in time and after a timeout | `a_timed_session_that_exits_in_time_runs_under_a_subreaper_cleared_after`, `a_timed_session_that_times_out_runs_under_a_subreaper_cleared_after`, `an_untimed_session_never_runs_under_a_subreaper` | pass; the two timed ones FAIL at `1d3afe0` (milestone 1 code) |
| Failed set: one `subreaper` line, still `TimedOut` with the group stopped | `a_subreaper_that_cannot_be_set_is_one_warning_line_and_the_session_is_stopped_as_before` (the line carries `{err}`; the test checks the count and `subreaper`) | pass; FAILS at `1d3afe0` |
| `setsid` and `set -m` descendants gone at once, judged by start time | `a_descendant_that_called_setsid_is_gone_when_the_timeout_returns`, `a_descendant_in_a_group_of_its_own_is_gone_when_the_timeout_returns` | pass; both FAIL at `2c4b05d` |
| TERM ignored: 3 s to under 8 s; nested detached | `a_detached_descendant_that_ignores_term_is_killed_after_the_grace`, `a_detached_descendant_of_a_detached_descendant_is_gone_too` | pass; both FAIL at `2c4b05d` |
| Orphan inside the group: under 2.5 s | `a_group_with_a_member_orphaned_inside_it_is_not_waited_the_whole_grace` | pass; FAILS at `2c4b05d`, where the subreaper is set and nothing reaps during the grace, which is the regression the Review focus names |
| Other thread's child keeps its status | `a_child_of_the_caller_in_its_own_group_keeps_its_exit_status` (`TimedOut wait=Ok(true)`) | pass; with `waitpid(None, ..)` put in `reaped`, the test hangs (killed at 60 s) where the real code passes in 3.1 s |
| No deadline: `setsid` descendant still running | `without_a_deadline_a_detached_descendant_is_left_running` | pass (passes on the old code by design) |
| `run --timeout 1` with a `setsid` descendant: non-zero, one timeout line, gone within 5 s | `run_detached::the_timeout_stops_a_descendant_that_left_the_group` | pass; FAILS with `session.rs` and `cli.rs` of `c92ea7d`: `the detached process 17273 is left: Some(("17273", 'S', "54983"))` |
| Help names macOS and Windows; `cli.rs` diff only that comment | `run_detached::the_help_of_the_timeout_says_where_a_detached_descendant_outlives_it`; `git diff` of `cli.rs` | pass; FAILS on the old `cli.rs` |
| Existing tests unchanged, nothing outside `touches` | workspace green; the only change to existing test code is `child` delegating to `child_with` for stderr; no assertion changed | pass |
| Windows check; `cfg(target_os = "linux")` | the check above; `Subreaper`, `adopted`, `reaped`, `reap_zombies`, `reap_left`, `stop_adopted`, `sweep`, the closure body and every call site are under `cfg(target_os = "linux")`; `ProcStat`/`parse_proc_stat` under `any(linux, test)` | pass (see note 3 for a non-Linux test build) |
| fmt, clippy, tests, code rules | above; every `unwrap`/`panic!` added is in tests; no `#[allow]`, no `let _ =` on a fallible result | pass |
| Report maps lines with output | `report.md` | chore 1 |

## What I tried to break

All in a throwaway worktree, with its own build directory, using extra `children` cases and not committed:

- **Wait on any child (focus 1).** The code calls `waitpid(Some(pid), ..)` only. Adopted pids are filtered by parent and by `group != getpgrp()`, so a `git` in `run`'s group is never taken. A wait-any mutation is caught by test (f), which hangs. Holds.
- **Sweep ending while a group member is still exiting (focus 2).** Leader ignores TERM and starts a `setsid` descendant: gone, 5.05 s (grace for the group, then grace for the descendant). Leader that, *on* TERM, starts a `setsid` descendant and then exits: gone, 1.09 s, three runs. Holds. When I made the quiet wait zero, all 16 tests still passed, and so did the leader-ignores-TERM case, five runs. The zombie leader is itself found as adopted, so the rescan after reaping it sees the descendant. The quiet-wait branch has no test that reaches it (note 2).
- **Zombies lengthening the group's grace (focus 3).** Test (e) fails at `2c4b05d` and passes at the head. Holds.
- **Subreaper without a timeout, or left set (focus 4).** `Subreaper::new(own_group)`, where `own_group = deadline.is_some()`. It is created after the two early `?` returns and dropped at the end of the function. Covered by the three milestone 2 tests. Holds.
- **Zombie or reused pid fooling a test (focus 5).** The `children` oracle reads `/proc/<pid>/stat` at once and compares the start time, so a zombie (still in `/proc`, same start) is not gone. An unwritten record file counts as not gone. The binary oracle accepts `Z`/`X` only after `run` has exited, as the mission says. Holds.
- **Many detached processes.** Eight `setsid sleep 30` plus one recorded: gone, 1.05 s, no child left in `/proc`. Holds.
- **Non-Linux unix build.** `cargo clippy -p minifactory-cli --all-targets --target x86_64-unknown-freebsd` stands in for macOS, which is not installed. It gives 3 new warnings: unused imports in `run_detached.rs:4,6` and `fail_next_subreaper` never used. The same command at `c92ea7d` gives none (note 3).

## Process

- Tests before code, per milestone: `1b9a2c0` → `0fb3065`, `1d3afe0` → `724b0e3`, `2c4b05d` → `0f4631b`, `062bc2a` → `0599649`. Each tests commit builds alone (`cargo test --no-run`: `Finished` for all four). `1b9a2c0` adds a stub `parse_proc_stat` returning `None`.
- Every touched file is in `touches`. No dependency was added and no assertion was weakened.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0053 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "0dbbb1f"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The subreaper is process-wide while a timed session runs, so any orphan of any child of `run` becomes `run`'s child during that time, not only the session's descendants. An example is a helper the push thread's `git` leaves behind: an ssh `ControlPersist` master, or `git-credential-cache--daemon`. If such a helper left `run`'s group, the sweep stops it at a timeout. If it stayed in the group, it becomes a zombie of `run` when it dies, and nobody reaps it. The mission accepts telling children apart by group alone, and DEC-0036 sets the subreaper "before it spawns a session". This note only says which other children the group test also takes.

A later mission could check whether `run`'s push path can leave a detached helper behind (ssh config, credential helper), and, if so, exclude descendants of the push thread's children. Small to investigate.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0053 review 1, note 2"
file = "crates/minifactory-cli/src/session.rs"
commit = "0dbbb1f"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`sweep` waits up to one grace when the group is not empty and no adopted child is found, for a member that is still exiting before its children are handed over. No test reaches that branch. With the wait made zero, all 16 `children` tests and a leader-ignores-TERM attack still pass, because a zombie leader is itself found as adopted and the rescan catches the descendant. Milestone 3 describes the behaviour, but no checklist line names a test for it, so a later edit could drop it unnoticed.

A later mission could add a test where a group member outside `run`'s children holds a detached child at KILL time. Small, but hard to make deterministic.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0053 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/run_detached.rs"
commit = "0dbbb1f"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

On a unix target other than Linux, the test build warns three times. `run_detached.rs` imports `Duration`, `Instant`, `CODER` and `PROMPT`, used only by the Linux test. `session.rs:253` `fail_next_subreaper` is used only by Linux tests. So `cargo clippy --all-targets -- -D warnings` fails on macOS. Shown with `--target x86_64-unknown-freebsd` as a stand-in, clean at `c92ea7d`. This does not block, because macOS compilation is an accepted risk of the mission and CI runs clippy on Linux only.

Cheap: put the imports inside the Linux test or under `cfg(target_os = "linux")`, and put `fail_next_subreaper` and its thread-local under `cfg(all(test, target_os = "linux"))`. A few lines.
```

## Notebook upkeep

- NB-0049 (a detached descendant escapes the timeout): propose `fixed` by `0f4631b`, on Linux. macOS and Windows stay an accepted risk, as DEC-0036 says.
- NB-0161 (`spawn_and_wait` maps errors through a closure): stays `open`. The closure is still there and the mission did not touch it.
