# Review of MIS-0043

Reviewed head: `6b015b093ca40132f1d8c32e53b23b408faae38e` (base `f251af7`).

**Verdict: valid.** No blocking finding. No chore.

## The coder's three rulings

- **Ctrl-C caught in `view::event_loop`** (so `view.rs` changes beyond visibility): accepted. `view.rs` is not limited to visibility by the Checklist, only by the milestone's sentence; the mission itself requires a new `Exit` variant, which `view.rs` must define and `event_loop` must return. Before the change `App::press` tested Ctrl-C first, before any mode, and returned `Flow::Quit`; the new check in the loop sits at the same point and `view::run` maps `Interrupt` to the same output as `Quit`. `minifactory view` alone therefore still quits on one Ctrl-C, in browse, detail, confirm and typing modes (DEC-0030 respected). Note: `app.rs` still holds its own Ctrl-C branch, now unreachable from the loop (see notes).
- **JSON counts of an unreadable project are `null`**: accepted. The mission says only that `error` is null when readable, and `null` counts do not pretend to be zeros. Verified through the binary.
- **No pty test**: accepted, NB-0143 stays open, as the mission says.

## Commands

| Command | Result |
|---|---|
| `cargo fmt --check` | no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | no output |
| `cargo test --workspace` | bin 270 passed; cli 374 passed, 1 ignored; model 252; store 201; others 1 and 2; 0 failed |
| `git diff f251af7 -- '*Cargo.toml' Cargo.lock` | empty |
| files changed outside `touches` (excluding `work/`) | none |
| `unwrap`, `panic!`, `let _ =` in the new non-test files | none |

I did not repeat the five-run check; the report claims 5 of 5 and the full workspace run passed once here.

## Checklist, covering test

| Line | Test |
|---|---|
| Location of `projects.toml` | `overview/projects_tests.rs` (XDG, HOME only, Windows APPDATA, exact paths) |
| Refusals, one line naming the file | `projects_tests.rs`; `tests/cli/overview.rs::each_refusal_of_the_file...` |
| Printed overview, counts differ | `tests/cli/overview.rs::it_prints_one_line_per_project...`; `model_tests` |
| Bad project does not stop the others | `model_tests::a_missing_path_a_path_outside...` (bad ones first, middle, last) |
| `--json` | `tests/cli/overview.rs::json_gives_one_object_per_project...` |
| Runs outside a repository | `tests/cli/overview.rs::it_runs_from_a_directory_outside_any_repository...` |
| Writes nothing | `tests/cli/overview.rs::it_writes_nothing...`; `screen_tests::every_act_key_pressed_in_an_opened_project_writes_nothing_anywhere` |
| Enter, `q` back, `q` out | `screen_tests::enter_opens_the_project_read_only...`, `the_second_project_opens_over_its_own_store` |
| Detail from the project's own store | `view/tests.rs::the_detail_is_read_from_the_repository_of_the_snapshot...`; `screen_tests::a_detail_opened_in_a_project_that_is_not_the_process_directory...` |
| Ctrl-C confirmation; `view` alone quits | `screen_tests::ctrl_c_asks_once...`; `view/tests.rs::ctrl_c_ends_the_loop_as_an_interrupt_and_q_as_a_quit`; `view/screen_tests.rs::ctrl_c_ends_the_loop` unchanged |
| Unreadable Enter, error while open | `screen_tests::enter_on_an_unreadable_project...`, `an_error_while_a_project_is_open...` |
| Signal | `screen_tests::a_signal_ends_the_overview...` |
| `board`/`show` unchanged | `tests/cli/read.rs` unchanged; `board_in_and_show_in_print_what_board_and_show_print` |
| No new dependency | diff empty |
| Report maps each line | yes |

## What I tried to break

- `minifactory view` alone on Ctrl-C: read `app.rs::press` before and after, and the loop. Same exit in every mode. No failure found.
- The printed overview from a directory outside any repository, with one non-repository directory, one missing path and one real repository, in text and `--json`: three lines, exit 0, the bad ones `unreadable` with the cause on one line, `null` counts, `git status` of the repository clean afterwards.
- Reading the screen code for a write path: `Opened::carry` refuses every act, the loop runs with `read_only = true`, `overview::model::open` only discovers the store. No write found.
- Detail read from the process directory: `detail` now takes the snapshot's `repository`; covered by a test that fails before the code commit, per the report.

## Process checks

- Tests committed before code in each milestone (commit order `4636592`, `6f1f371`, `59b9d83`, `b101a91`, `f143cba`, `7ed4add`, `0914afb`, `26645d1`).
- Two existing tests in `view/tests.rs` changed only in setup (`detail` signature); assertions kept. The `model_tests` fixture helper was rewritten after its tests commit; no assertion weakened.

## Notebook candidates

1. **question** — `view/app.rs` `press` keeps its Ctrl-C branch (`Flow::Quit`) that `event_loop` now pre-empts, so it is only reachable by a direct `press` call; a later mission could drop it or the loop's check. Not blocking: harmless duplicate, same answer.
2. **question** — `overview/screen.rs` repeats `view::run`'s panic hook and `Watch` setup (the coder's own candidate). Cheap fix in a later mission once MIS-0041 has merged.
3. **question** — `view::run`'s `Exit::Interrupt` → quit mapping and the raw-mode wiring in `overview::screen` have no test through a real terminal (NB-0143, already open).
4. **chore** — the footer of an opened project says `q quit`; `q` goes back (accepted risk of the mission, listed only so it is not lost).

## Notebook upkeep

NB-0143 stays open (no pty test). NB-0140 to NB-0142 are MIS-0041's; I propose nothing.
