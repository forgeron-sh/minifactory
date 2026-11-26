+++
id = "MIS-0029"
title = "checks: the repository names its checks in .minifactory/checks.toml, and minifactory checks runs them"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0021", "DEC-0022", "DEC-0023"]
context = ["CLAUDE.md", "work/decisions/DEC-0023-the-repository-names-its-checks.md", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/output.rs", "crates/minifactory-cli/tests/cli/run.rs"]
touches = ["crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/checks.rs", "crates/minifactory-cli/src/checks/tests.rs", "crates/minifactory-cli/tests/cli/checks.rs", "crates/minifactory-cli/tests/cli/main.rs", ".minifactory/checks.toml"]
drives = []
+++

## Objective

DEC-0023 makes a repository name its checks in `.minifactory/checks.toml`, a tracked file. The orchestrator runs these checks before any merge (DEC-0021, DEC-0022), and a human or a reviewer runs the same list with `minifactory checks`. Today Minifactory knows no check: this repository's checks are written in `CLAUDE.md` and in the CI file, which only agents and the CI read.

After this mission:
- `minifactory checks` reads the file at the root of the current worktree and runs each check in order, in that root.
- It stops at the first check that does not pass, and its exit code says whether every check passed.
- The way a check is run and its result reported is the one the orchestrator will reuse.
- This repository has its own `checks.toml`.

This is the first orchestrator mission. The orchestrator itself, the worktrees of DEC-0022 and the merge come in later missions.

## Scope

**Out of scope.**
- The orchestrator, the mission worktrees, the merge and the inbox item of a failed check (DEC-0022, DEC-0023): later missions build them on this one.
- Copying a check's output into a mission's drive: the orchestrator's mission.
- Running the checks somewhere other than the root of the current worktree (no `--dir`): the orchestrator gets its worktree through the function this mission writes, not through the command line.
- Calling `minifactory checks` from the CI file: the CI keeps its own steps (DEC-0023 lets the two disagree).
- A shell: `command` is a program and its arguments (DEC-0023). Pipes or `&&` are written as `["sh", "-c", "..."]` by the repository if it wants them.
- Running the checks in parallel, or going on after a failure.

**Accepted risks.**
- `/.minifactory/` is in `info/exclude` (the store adds it, `crates/minifactory-store/src/config.rs`). So `git add .` does not pick up `checks.toml`, and it must be added once with `git add -f`; once tracked, git follows its changes. Accepted: changing the exclusion touches every drive folder, and the message for a missing file says how to track it.
- A check's output is kept in a local file and overwritten at the next run: the history of check outputs is not kept.

**Review focus.**
- A check name that would write its log outside `.minifactory/checks/`, for example `../x`, `a/b` or an empty name: milestone 1.
- A malformed file that runs some checks before it is refused: milestone 1, since the whole file is read and validated before any check starts.
- A check that hangs past its `timeout_seconds`, and its children, left running after `checks` exits: milestone 2.
- An interrupt (Ctrl-C) during a check that leaves the next check running, or `checks` exiting 0: milestone 2.

## Milestones

1. **The file and its rules, tests first.** A new module `crates/minifactory-cli/src/checks.rs`, declared in `main.rs` (exists), parses the text of `checks.toml` into an ordered list of checks, with no I/O. It uses `toml` and `serde`, which the binary already depends on.

   The format is a TOML array of tables `[[check]]`, each with:
   - `name`: 1 to 40 characters from `a-z`, `0-9` and `-`, not starting with `-`;
   - `command`: a non-empty array of strings, the program first;
   - `timeout_seconds`: optional, an integer from 1 to 86400.

   The whole file is refused, with one error line that names the file and the reason, when it has:
   - any other key, at the top level or in a check;
   - no check;
   - two checks with the same name;
   - a name outside the rule above;
   - an empty `command`;
   - a `timeout_seconds` of 0, negative, or above 86400;
   - text that is not TOML.

   Unit tests in `checks/tests.rs`, written first, cover one accepted file of three checks (order kept, timeouts read) and each refusal above. The name tests include `../x`, `a/b`, `A`, `-x` and a name of 41 characters. Leaves running to milestone 2.

2. **`minifactory checks` runs them, end to end, tests first.** A new command `checks`, in `cli.rs` and `main.rs` (exist), with the global `--json`. It works from the root of the current worktree, given by `Store::discover` and `workdir` (exist, reuse). Outside a git worktree, or in a bare repository, it fails with one error line.

   When the file is missing, the command fails with one line:
   - that the file is missing;
   - that the orchestrator merges nothing without it;
   - how to add it with `git add -f .minifactory/checks.toml`.

   No check runs when the file is missing or refused. Otherwise the checks run in order, each started in the root with `session::spawn_and_wait` (exists, reuse): it gives the timeout, the stop of the check's process group, and the interrupt passed on, as `run` uses them. The deadline is the check's `timeout_seconds`, or none. The check's stdout and stderr both go to `.minifactory/checks/<name>.log`, created or overwritten. The directory is created when missing.

   Each check ends with one result:
   - `passed` (exit 0);
   - `failed` with its exit code;
   - `timed out`;
   - `interrupted`;
   - `not started` (the program could not be spawned), with the cause.

   The first result other than `passed` stops the run: no later check starts.

   The text output has one line per check that ran, with its name, its result and its duration. On a check that did not pass, the output adds the last 20 lines of its log and the log's path.

   `--json` prints one value: `passed` (a boolean), and `checks`, one entry per check that ran, with `name`, `result`, `code` (when there is one), `seconds` and `log`.

   Exit codes:
   - 0 when every check passed;
   - for `interrupted`, the check's exit code as `run` computes it (`session::exit_code`, exists);
   - 1 otherwise.

   End-to-end tests in a new file `tests/cli/checks.rs`, written first, under `#[cfg(unix)]` as `run`'s are, with checks written as `["sh", "-c", "..."]`. They cover:
   - three passing checks, with exit 0 and three lines in order;
   - a second check exiting 3: exit 1, `failed` with code 3, its last log lines printed, and the third check not started (it would create a marker file);
   - a check of 25 output lines that fails: exactly its last 20 lines are shown;
   - `timeout_seconds = 1` on a check that starts a child that sleeps 30 s: `checks` exits within 5 s with `timed out`, and the child is no longer running (its pid, written to a file, is checked);
   - an INT sent to `checks` alone, as `an_interrupt_to_run_under_a_timeout_reaches_the_session` in `tests/cli/run.rs` does, during a check with a `timeout_seconds` (so in a group of its own) that traps INT and exits 130: `interrupted`, no later check, exit code 130;
   - a program that does not exist: `not started`, exit 1;
   - a missing file and a refused file: the error line, and no log written;
   - the `--json` value of a passing and of a failing run;
   - run from a subdirectory of the worktree: the checks run in the root.

   This repository gets `.minifactory/checks.toml`, tracked with `git add -f`, with three checks in this order, each with no timeout:
   - `fmt`: `cargo fmt --all -- --check`;
   - `clippy`: `cargo clippy --workspace --all-targets -- -D warnings`;
   - `test`: `cargo test --workspace`.

## Checklist

- [ ] `checks.toml` with three valid checks parses into those checks in file order, with their timeouts, shown by a unit test that fails before the code.
- [ ] Each refused file in milestone 1's list (unknown key at the top level or in a check, no check, duplicate name, bad name among `../x`, `a/b`, `A`, `-x`, 41 characters, an empty command, a timeout of 0, a negative timeout, a timeout above 86400, text that is not TOML) is refused with one line naming the file, shown by a unit test per case.
- [ ] With three passing checks, `minifactory checks` exits 0 and prints one line per check in file order, shown by an end-to-end test that fails before the change.
- [ ] When the second of three checks exits 3, the command exits 1, reports `failed` with code 3, shows the last lines of its log and the log's path, and never starts the third, shown by an end-to-end test (the third would write a marker file).
- [ ] A failing check of 25 output lines shows exactly its last 20, shown by an end-to-end test.
- [ ] A check whose `timeout_seconds` is 1 and whose child sleeps 30 s ends `timed out` within 5 s, with the child no longer running, shown by an end-to-end test.
- [ ] An INT sent to `checks` alone during a check that has a `timeout_seconds` gives `interrupted`, no later check, and the check's exit code as `run` computes it, shown by an end-to-end test.
- [ ] A program that does not exist gives `not started` and exit 1, shown by an end-to-end test.
- [ ] A missing `checks.toml` fails with the line naming the file, the merge it blocks and `git add -f`, and a refused file fails with its error line. In both cases no check runs and no log is written, shown by end-to-end tests.
- [ ] Each check's stdout and stderr are in `.minifactory/checks/<name>.log` after the run, overwritten by the next run, shown by an end-to-end test that runs twice.
- [ ] `--json` gives `passed` and one entry per check that ran, with `name`, `result`, `code`, `seconds` and `log`, for a passing and a failing run, shown by end-to-end tests.
- [ ] Run from a subdirectory, the checks run in the worktree's root, shown by an end-to-end test.
- [ ] This repository's `.minifactory/checks.toml` is tracked by git (`git ls-files .minifactory/checks.toml` names it) and `minifactory checks` passes in this repository at the reviewed head, shown by the reviewer running both.
- [ ] Preserved behaviour: the existing tests of `run` pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `checks` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0023 is the format and the behaviour.
- `session.rs` holds `spawn_and_wait`, `ignored_signals` and `exit_code`, to reuse unchanged. `run.rs` shows how `run` calls them: deadline, ignored signals, ending. `checks` does not touch `run.rs`.
- `output.rs` is how a command prints text, JSON, a failure and its exit code.
- `tests/cli/run.rs` shows the end-to-end tests with a fake program and a signal sent to the binary.

**Choices made by the author.**
- The log goes to a file rather than the terminal, so `spawn_and_wait` is reused as it is, and the orchestrator later has a file to copy into the drive. The file sits under `.minifactory/`, which git ignores locally.
- Names restricted to `a-z`, `0-9` and `-`: a name becomes a file name.
- The whole file is validated before the first check, so a typo in the last check does not cost a full test run.
- Twenty lines of log on a failure: enough for a compiler or test error, short enough for the rule on command output.
- No new dependency.

**Stop conditions.**
- If `spawn_and_wait` cannot run a check whose output goes to a file without a change to `session.rs`, stop and say so in the report: `session.rs` is outside `touches`.
- If a change is needed outside `touches`, stop and say so.

**Parallel work.** MIS-0027 and MIS-0028 change `run.rs`, the store and the model's sessions; this mission touches none of them. `tests/cli/main.rs` gains one `mod` line here and may gain one in MIS-0027; the merge keeps both.
