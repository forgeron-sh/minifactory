# Review of MIS-0029, first review

**Reviewed head:** 120175d (code at f95ae05; 120175d adds only `report.md`).
**Verdict:** valid.
**Blocking findings:** none.
**Chores:** none.

## The coder's two rulings

- **An interrupted check that exits 0 gives exit 1.** Upheld. The checklist says "the check's exit code as `run` computes it", but the Review focus says an interrupt must not leave `checks` exiting 0, and the Objective says the exit code tells whether every check passed. The mission contradicts itself, and the coder chose the reading that keeps 0 for "every check passed". I ran it: a check that traps INT and exits 0 gives `interrupted`, no later check (marker absent), exit 1. Side effect, a note: its JSON entry says `"code":1` for a check that actually exited 0.
- **Any `spawn_and_wait` error is `not started`.** Acceptable. The mission's stop condition forbids a change to `session.rs`, and the mission defines `not started` as "could not be spawned", so the coder's reading fits the mission. A wait or stop error after a successful spawn would be reported as `not started`. That is a rare I/O failure, and the cost is named in the report. Note only.

## Commands at 120175d

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | 108 + 268 + 236 + 150 + 1 + 2 = 765 passed, 0 failed |
| `cargo test -p minifactory-cli --test cli checks::` x5 | 14 passed each time; 2.4 to 2.8 s per run |
| `git ls-files .minifactory/checks.toml` | names the file |
| `./target/debug/minifactory checks` in this repository | exit 0: `fmt passed (0.6s)`, `clippy passed (0.3s)`, `test passed (127.3s)` |

## Checklist

All tests are in `crates/minifactory-cli/tests/cli/checks.rs` (e2e) or `src/checks/tests.rs` (unit). I read each one.

| Line | Covering test |
| --- | --- |
| Three checks parse in order with timeouts | `three_checks_are_read_in_file_order_with_their_timeouts` |
| Each refusal, one line naming the file | one unit test per case, the names `../x`, `a/b`, `A`, `-x` and 41 characters included |
| Three passing checks, exit 0 | `three_passing_checks_exit_0_with_a_line_each_in_order` |
| Second exits 3, third never starts | `a_failing_check_stops_the_run_and_shows_its_log` (marker file) |
| 25 lines, last 20 | `a_failing_check_shows_exactly_the_last_20_lines_of_its_log` |
| Timeout 1 s, child sleeping 30 s | `a_check_past_its_timeout_is_stopped_with_its_children` |
| INT to `checks` alone | `an_interrupt_during_a_check_ends_the_run_with_the_checks_code` |
| Program does not exist | `a_program_that_does_not_exist_is_not_started` |
| Missing and refused file, no log | `a_missing_file_says_how_to_add_it_and_runs_nothing`, `a_refused_file_runs_nothing_and_writes_no_log` |
| Log overwritten by the next run | `the_log_is_overwritten_by_the_next_run` |
| `--json`, passing and failing | `json_for_a_passing_run`, `json_for_a_failing_run_lists_only_the_checks_that_ran`, `json_for_a_timeout_has_no_code` |
| Subdirectory | `from_a_subdirectory_the_checks_run_in_the_root` |
| Own `checks.toml`, tracked and passing | the commands above, run by me |
| `run`'s tests unchanged | no existing test touched; the suite passes |
| fmt, clippy, tests, five runs | the commands above |
| Report maps each line | yes |

## What I tried to break

- **Names that escape the log directory, and a malformed file that runs some checks.** The unit tests refuse `../x`, `a/b`, `A`, `-x`, an empty name and 41 characters. The whole file is parsed before `run_all` starts. A refused file wrote no log. Not broken.
- **Floating-point timeout** (`1.5`): refused with one line naming the file. Not broken.
- **Interrupt during a check that exits 0 on INT, with a timeout:** `interrupted`, no later check, exit 1. Not broken.
- **Outside a git repository, in a bare repository, with the file missing:** each gives one error line and exit 1. Not broken.
- **A failed check whose log has no final newline:** the partial line is shown. Not broken.
- **A check past its timeout, with a child:** the test checks the child's pid is gone. Not broken.

## Process checks

- **Tests before code.** Each tests commit compiles alone (`d3dd000`, `97bebfb`). Run at `97bebfb` in a separate worktree with its own target directory, 14 of 14 e2e tests fail. At `d3dd000`, 12 of 12 unit tests fail.
- **`touches`.** All eight changed files are inside `touches`, apart from `report.md`.
- **Dependencies.** None added. The `Cargo.toml` and `Cargo.lock` files did not change.
- **Existing assertions.** None weakened. `tests/cli/main.rs` gains one `mod` line.
- **Code rules.** No `unwrap`, `panic` or `allow` in `checks.rs`. The `match` statements on `Verdict` are exhaustive, apart from the `Some(..) | None` arms in `report`, which name every variant.
- **Public API bypass (full lane, step 4).** `run_all` takes `&[Check]`, and `Check` has public fields, so a caller can build a check with a name like `../x` without `parse`. Only an orchestrator written to bypass `parse` does that. Note.

## Notebook candidates

```markdown
+++
id = "NB-0100"
status = "open"
source = "MIS-0029 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "120175d"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`wait_until` tries the session first and polls again 20 ms later. If an INT, TERM or HUP arrives after the last `try_wait` and the session then ends within that window, the signal is caught and the flag is never read, so the session counts as `Exited` and the signal is lost. In `checks`, the next check would then start although the user pressed Ctrl-C. Not reproduced: the window is at most one poll per check, and the code is shared with `run`.

A later mission could read the flags once more after the session ends (a few lines in `session.rs`, which `run` also uses).
```

```markdown
+++
id = "NB-0101"
status = "open"
source = "MIS-0029 review 1, note 2"
file = "crates/minifactory-cli/src/checks.rs"
commit = "120175d"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Two reporting inaccuracies, both from the coder's rulings. An interrupted check that exited 0 shows `"code":1` in the JSON, the code of `checks` and not the check's. A wait or stop error after a successful spawn is reported as `not started`, because `session::spawn_and_wait` does not tell a spawn error from a wait error. Reproduced for the first with a check that traps INT and exits 0: `{"code":1,...,"result":"interrupted"}`.

A later mission could split the error in `session.rs` and give `Interrupted` the real code next to the exit code (small).
```

```markdown
+++
id = "NB-0102"
status = "open"
source = "MIS-0029 review 1, note 3"
file = "crates/minifactory-cli/src/checks.rs"
commit = "120175d"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`run_all` is public and takes `Check` values with public fields, so a caller that builds a check without `parse` can use a name such as `../x` and write its log outside `.minifactory/checks/`. The mission's orchestrator is expected to go through `parse`. Not exercised.

When the orchestrator mission uses `run_all`, it could make `Check` constructible only through `parse` (small).
```

```markdown
+++
id = "NB-0103"
status = "open"
source = "MIS-0029 review 1, note 4"
file = ".gitignore"
commit = "120175d"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

In a repository where `minifactory init` was not run, `.minifactory/checks/` is not excluded. After `minifactory checks` in this repository, `git status` shows it as untracked, and a `git add -f .minifactory` would add the logs. The coder reported it. `.gitignore` is outside this mission's `touches`.

Add `/.minifactory/checks/` to this repository's `.gitignore` (one line, in a mission that touches it).
```

## Notebook upkeep

No open note concerns the files this mission touched (all of `checks.rs`, `checks/tests.rs`, `tests/cli/checks.rs` are new; the others only gain a `mod` line and a command).
