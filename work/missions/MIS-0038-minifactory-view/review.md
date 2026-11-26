# MIS-0038 review 1

**Reviewed head:** `899d615` (branch `claude/mis-0038-view`), full lane.
**Verdict: valid.** No blocking finding, no chore. Notes below; none blocks.

## Commands at `899d615`

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | 191 unit, 356 `tests/cli` (1 ignored, as before), 247 model, 195 and 3 small ones in the other crates; 0 failed |
| `cargo test -p minifactory-cli view` x5 | 5 of 5: 25 unit + 16 end-to-end pass each time; 13, 13, 13, 13, 14 s |
| `cargo metadata` licences, all targets (215 packages) | no GPL/AGPL/LGPL and none without a licence, except `r-efi` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`, UEFI targets only, already in the lock before this mission; MIT can be chosen) |
| Cargo.lock diff | adds 52 packages; the new direct ones are `ratatui` 0.30 (default features off, `crossterm` feature) and `crossterm` 0.29, each with its reason in `Cargo.toml`. The rest is their tree (ratatui-*, palette, strum, mio, signal-hook-mio, winapi, ...). All MIT, Apache-2.0, Zlib or Unlicense combinations |

## Checklist

| Line | Covering test (read) | Judgement |
| --- | --- | --- |
| Waiting = `inbox --json`, Queued = queue, in order | `waiting_is_the_inbox_in_its_order_and_its_words`, `queued_is_the_queue_of_orchestrate_in_its_order_with_state_round_and_turn` | covered. Both go through `inbox::gather` and `queue_of`, the commands' own readings |
| Running, Recently done | `running_lists_...`, `age_and_silence_follow_the_clock_given`, `recently_done_has_the_done_mission_and_at_most_ten_newest_first` | covered |
| Enter shows `board` / `show`; Esc back | `enter_opens_the_detail_of_a_question_...`, `enter_on_a_mission_shows_the_text_of_board`, `the_detail_of_a_mission_is_...` | covered |
| Up, down, Tab | `down_then_tab_move_the_mark`, `the_selection_moves_within_a_section_and_wraps`, `tab_moves_...`, `tab_skips_empty_sections_...` | covered |
| Question between two reads | `a_question_asked_between_two_reads_appears_on_the_next_one`, `the_loop_reads_again_when_the_wait_runs_out_and_on_r` | covered |
| Terminal restored: `q`, Ctrl-C, store error, panic | `the_terminal_is_restored_after_a_result_an_error_and_a_panic`, `leave_writes_what_puts_the_terminal_back`, `ctrl_c_ends_the_loop`, `an_error_from_the_store_ends_the_loop_with_that_error`; panic hook read in `view.rs::run` | covered. See "Terminal" below |
| No terminal refuses, exit 1 | `tests/cli/view.rs::view_without_a_terminal_refuses_in_one_line_...`, `view_refuses_before_it_reads_the_store` | covered |
| Writes nothing | `a_scripted_session_of_keys_writes_nothing_to_the_store` | covered; passes on the stub too (a guard, as the report says). The code path only reads |
| `inbox`, `orchestrate` unchanged | existing tests, no assertion touched: the diff of `tests/` is `main.rs` (module line) and the new `view.rs` | covered |
| Only `ratatui`, `crossterm` new, with reasons | `Cargo.toml` diff | covered |
| fmt, clippy, tests, view x5 | commands above | covered |
| Report maps each line | `report.md` table | covered |

## Judging the coder's rulings

1. **Detail through `read::board` and `read::show`, tests change the process directory under a lock.** Accepted. `read.rs` is not in `touches`, and reuse is what the mission asks for. Safety under parallel tests: every test that changes the directory goes through `Fixture::here`, which takes the static `CWD` mutex (poison tolerated) and restores the directory before the fixture's tempdir drops. In the unit binary nothing else calls `init::open` or `current_dir`: the other `Command::new` sites pass an explicit directory or do not depend on it. The suite passed 6 times (once in the workspace run, five in the loop). Weak point, a note: if the closure panics, the directory is not restored (no guard), and the later tests inherit a deleted directory. It only makes an already failing run noisier.
2. **A done mission shows in Queued and in Recently done.** Accepted. `queue::carried` keeps a `done` mission whose merge is not made in the orchestrator's queue; the view mirrors the queue, as the mission says ("uses the same readings"). Not a defect.
3. **Per-milestone `contract.md` not written.** Process note, not a finding: the mission does not ask for it, the `implement-mission` skill does. The report says so itself.
4. Other rulings (selection wrap, Tab skipping empty sections, store error ends the view, header, scroll): consistent with DEC-0027 and the checklist; none touches a mission line.

## Terminal restored: read and attempted

- `scoped` enters raw mode and the alternate screen, runs the body under `catch_unwind`, always runs `leave` and `disable_raw_mode`, then returns the error, resumes the panic, or reports a restore failure. Ctrl-C is a key in raw mode and maps to `Quit` (`app.rs::action`), so it takes the normal return.
- The panic hook disables raw mode and writes `leave` before calling the previous hook, so the message lands on the normal screen. `Cargo.toml` has no `panic = "abort"` (`panic = "deny"` in the workspace lints is a clippy level), so the hook and unwinding both work.
- Attempt: the loop with a failing reader and with a panicking body, in `the_terminal_is_restored_...`: both leave the sequence written. Not attempted: a signal other than Ctrl-C (SIGTERM, SIGHUP); outside the mission's list.

## Full lane

1. **Scratch crate, threads and clones.** The invariants here are "the view equals the commands" and "no write". Both are checked by the repository's own tests on a real store built with the CLI's fixtures; a scratch crate outside the repository cannot reach `pub(crate)` readings, and the CLI has no public library API (`no library targets`). Not done; the binary was exercised through the pty run in the report and the end-to-end tests.
2. **New tests against the code before the change** (worktree outside the repository, own build directory).
   - At `87db32a` (milestone 1 tests, model declared empty): compiles alone; 9 view unit tests fail, 3 pass. The 3 are guards that hold on an empty model.
   - At `f9217ab` (milestone 2 tests, inert stub): compiles alone; 11 unit tests fail, 14 pass; end-to-end `view_without_a_terminal_refuses_...` and `view_refuses_before_it_reads_the_store` fail (exit 0 on the stub); the other 14 `view`-filtered end-to-end tests are pre-existing ones.
   - The tests that pass on the stub are the guards the report names (`ctrl_c_ends_the_loop`, the no-write test). They are honest guards, not proofs of a fix.
3. **Changed existing tests.** None existed at the base is changed. Between the test commit and the code commit, `tab_skips_empty_sections_...` swapped its fixture from a done mission to a draft (a done mission is also queued) and `drawn()` widened the test backend from 110x36 to 200x40. Same kind of assertion, setup only. Weakening: none.
4. **Public API and bypass.** `Input` and the reader closure of `event_loop` are open by design (tests substitute them); the only path to the store is `model::read`, which only lists and reads. No write call in `view/**` (`grep` for `append`, `.write`, `create(` in the four non-test files: none). `detail` calls `read::board` and `read::show`, both read-only.
5. **Concurrency tests five times.** Done: 5 of 5, 13 to 14 s per run.

## Process checks

- Tests committed before code, per milestone: `87db32a` then `90d0968`; `f9217ab` then `a976019`. Yes.
- Every touched file is inside `touches` (`Cargo.toml` untouched, `Cargo.lock`, `cli.rs`, `main.rs`, `view.rs`, `view/**`, `inbox.rs`, `orchestrate.rs`, `run.rs`, `tests/cli/view.rs`, `tests/cli/main.rs`), plus the mission's own folder. Yes.
- No dependency beyond `ratatui`, `crossterm` and their tree. Yes.
- CLAUDE.md code rules: grep finds no `unwrap`, `expect`, `panic!`, `let _ =` or `#[allow]` in `model.rs`, `app.rs`, `draw.rs`, `view.rs`; `disable_raw_mode().ok()` and `leave(..).ok()` in the panic hook discard a failure on purpose, in a hook that cannot return it, and `scoped` reports the restore failure on the normal path. `#[allow]` is not used.
- Contract per milestone: missing (see ruling 3).

## Notebook candidates

- **`crates/minifactory-cli/src/view/model.rs`, `read()`:** `inbox::gather` returns `strays` (entities that could not be read) and `inbox` prints them; the view drops them, so a store with an unreadable entity shows fewer waiting items in the view than `inbox` prints lines for. Kind: `question`. Cheap to fix: show a footer count. Not blocking: the mission's checklist compares the items of `inbox --json`, not its strays.
- **`crates/minifactory-cli/src/view/tests.rs`, `Fixture::here`:** the directory is not restored if the closure panics. Kind: `improvement`. Cheap: a drop guard. Also needs a `&Store` variant of `read::board` and `read::show` to remove the need (the coder's own candidate; `read.rs` is outside this mission's `touches`).
- **`crates/minifactory-cli/src/view/model.rs`, `read()` and `finished()`:** the store is listed and read up to three times per refresh. Accepted risk of the mission (NB-0099); no new note.
- **`crates/minifactory-cli/src/view.rs`:** SIGTERM and SIGHUP are not handled, so a terminal killed that way keeps the alternate screen until the shell resets it. Kind: `question`, outside the mission's list of exits.

## Notebook upkeep

No open note on the files this mission touched was provided to me in the launch message; I propose nothing. NB-0099 stays open.
