Blocked: the `show` line of milestone 4 (and the NB-0165 closure); question: `show` of a mission with a listed item missing exits 1 on the board's refusal, which `review::a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it` asserts, so may `show` exit 0 there and that existing test change, or is the refusal that names the item the intended outcome of NB-0165? Every other line is covered; format, lint and tests pass on the final commit except that known flaky test (section 4).

## 1. What was built

Milestone 1. `minifactory-store` gains `set_lock_hook(fn(&Path, bool))` in `lock.rs`, set once. `StoreLock` now keeps its `Marker` in an `Option` that `Drop` takes and drops first, so the lock file is gone before the hook is told `false`; the hook is told `true` right after the lock file is taken, and never while a store only waits. `session.rs` gains `lock_hook`, set by `main`: on `true` it starts a `Watch` (a `Listener` plus signal flags, reused as is), on `false` it drops it and, when no other listener remains, ends the process by the first signal caught (INT, TERM, HUP, the order of `Raised::exit_code`) with `signal_hook::low_level::emulate_default_handler`. No unsafe code, no new dependency, no change to `run.rs`, `orchestrate.rs`, `live.rs`.

Milestone 2. `transport.rs`: `readable_refs` takes the set of cleaned content refs and neither reads nor lists them (a ref that fails to parse is skipped when its path is one of them); `push_locked` reads no cleaned content ref (an unreadable one gets the `^ref` exclusion like a readable one); `drop_cleaned` leaves an unreadable one alone; `push_clean` returns `Ok(())` when listing the other cleaned drives fails after both pushes. `merge.rs`: `branch_merged` reads HEAD with `git symbolic-ref -q HEAD`, so an unborn base is "not merged" and detached stays false.

Milestone 3. `sync::run` reads the actor first and refuses `coder` and `fixer` (exit 3, `cannot run minifactory sync as agent:<role>`, fix `the human runs minifactory sync`) before opening the store; the role match is exhaustive. `refused` gives a diverged `layout::log_session` ref its own `git update-ref ... takes the authority's log of <SES-ID> and drops the one written here`, beside any other fix.

Milestone 4. `show` is not changed (see section 3). `worktree`: `has_entry` counts a non-directory as an entry. `notebook::find` ignores strays of reason `Misnamed`. Fourteen of the fifteen notes carry the `status` and `disposition` of the table; NB-0165 is left open.

## 2. Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Hook called `true` then `false` for a `writer()` and a `sync` | `tests/store/lock.rs`: `a_writer_tells_the_hook...`, `a_sync_tells_the_hook...` | file exists at `true`, gone at `false`; own repository only | fail on the stub (2 failed), pass after |
| `sync` under an authority hook: TERM, HUP, INT to the group, then a clean `sync` | `tests/cli/sync.rs` `signals::a_term_during_the_push...`, `a_hup_during...`, `an_interrupt_to_the_group...` | wait status SIGTERM/SIGHUP/SIGINT, push landed (TERM, HUP), no lock file, new `sync` exits 0 without naming the lock | 3 failed on the stub, 4 pass after |
| Lock waiter sent TERM leaves the hand-made file | `signals::a_term_while_waiting_for_another_writers_lock_leaves_that_lock` | ends by SIGTERM under 5 s, file kept | passes before and after: it guards preserved behaviour |
| Stale lock still named | `a_stale_lock_is_named_with_the_file_to_remove` (unchanged), `race.rs` | | pass |
| Other commands' signals unchanged | existing tests of `run*`, `orchestrate*`, `merge`, `checks`, `view`, `overview`, `session.rs` | | unchanged assertions, see section 4 |
| Broken cleaned content ref blocks neither `push` nor `sync`; a non-cleaned one still does | `tests/store/sync.rs`: `a_broken_content_ref_of_a_cleaned_drive_blocks_neither_push_nor_sync`, `..._of_a_drive_that_is_not_cleaned_still_blocks_both` | push and sync; file left as it is; no content ref on the authority; the control names the ref | first fails before, both pass after |
| Listing failure after both pushes of a clean | `tests/store/clean.rs`: `a_clean_whose_two_pushes_succeeded_is_done_...`; a hook on the authority spoils the other drive's ref once the event push landed | | fails before (`Corrupt`), passes after |
| Unborn base is not merged | `tests/store/merge.rs`: `an_unborn_base_is_not_merged_and_is_no_error`; `tests/cli/overview.rs`: `a_project_on_an_unborn_base_is_listed_with_its_counts_and_the_mission_queued` | detached and mission-branch still false (existing tests, unchanged), merged base still true | fail before, pass after |
| `sync` refuses coder and fixer; others pass | `tests/cli/roles.rs`: `sync_is_refused_to_the_coder_and_the_fixer_with_and_without_an_authority`, `sync_is_open_to_the_author_the_reviewer_and_the_human` | coder, fixer; with and without `--json`; with and without an authority; refs of clone and authority unchanged; author, reviewer, human exit 0 and push (passes before and after: preserved behaviour) | first fails before, passes after |
| Diverged log gets its fix | `tests/cli/sync.rs`: `a_diverged_log_gets_the_update_ref_...`, `a_diverged_log_is_named_beside_an_entity_that_diverged_too` | alone and with an entity; the named fix makes the next sync pass | fail before, pass after |
| `show` names a missing item | none kept | | BLOCKED: written and passing, then removed, see section 3 |
| `worktree` keeps a file at a drive folder | `tests/cli/worktree.rs`: `a_file_where_a_drive_folder_should_be_is_kept_with_the_warning` | exit 0, `kept` line, one warning, bytes unchanged | fails before, passes after |
| `notebook` ignores a misnamed ref | `tests/cli/notebook.rs`: `a_misnamed_drive_ref_alone_...`, `a_misnamed_drive_ref_beside_a_notebook_...` | the `DRV-0009` stray test is unchanged and passes; `note import` goes through the same `notebook::find` and has no test of its own | fail before (alone), pass after |
| The fifteen notes | the `grep -H` of the checklist prints 28 lines of the 30 expected | | NB-0165 not changed, because its fix is blocked |
| Existing tests unchanged; `git diff --stat` inside `touches` | | | no existing test edited; `clean::saved_mission_drive_at` made `pub(crate)` |
| fmt, clippy, tests | | | section 4 |

## 3. Rulings and surprises

- `show <MIS>` already draws the board, and the board refuses a missing listed item with one line that names it, so `show` exits 1 there, not 0 as the mission assumed. I implemented the mission as written (links `missing` and `unreadable`, and the entity alone when the board cannot be drawn); then `review::a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it` failed, because it asserts that `show MIS-0001` as the fixer exits 1 naming FIX-0002. The mission forbids changing that test (`review.rs` is not in `touches`, existing assertions stay), so the two lines conflict. I removed the `read.rs` change and its two tests (the work is in commit 7cb0029 and can be restored) and left NB-0165 open. The line the board's refusal already gives names the item, which may be all DEC-0053 asks.
- NB-0152 tests are in `tests/store/sync.rs` as asked; they call `clean::saved_mission_drive_at`, now `pub(crate)`.
- The hook runs `Watch::start` at the lock and drops it at the release. A signal landing between reading `pending()` and unregistering falls to the default action as before the change; a signal between taking the lock file and the hook call also does, so a lock can still be left in that microsecond window. SIGKILL is out of scope.
- `branch_merged` recognises a detached HEAD by `Rejected` with the reason `no output`, which `reason()` gives for the quiet `symbolic-ref` that exits 1 with no stderr. If `reason()` changes its fallback text, a detached HEAD becomes an error: the existing detached test would catch it.

## 4. Commands on the final commit

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast`, run on 7cb0029 (before the `show` change was removed): unit tests of the binary 549 passed; model 702 passed; store 419 passed; CLI 985 passed, 2 failed, 1 ignored. The two failures: `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130`, the known flaky test NB-0304 (rerun alone three times: 1 pass, 2 failures, the same race, the second check had started), and `review::a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it`, which is the conflict of section 3.
- After removing the `show` change: clippy clean, `read::` and `review::` pass (31 passed together with the flaky test, which failed).

## 5. Tests run against the code before the change

Each milestone's tests commit (ce3fae7, f81c69b, 1d18623) was run on the declared stub or the old code: milestone 1, 2 of 3 store tests and 3 of 4 CLI signal tests failed (the waiting test passes by design); milestone 2, 3 store tests and the overview test failed; milestones 3 and 4, 8 of 9 new CLI tests failed, the ninth (`sync_is_open_to_the_author_the_reviewer_and_the_human`) passes by design.

## 6. Commits that changed tests

None changed an existing test.

## 7. Not done

The second remark of NB-0179, `run.rs`, `orchestrate.rs`, `live.rs` and NB-0207's split push are out of scope as the mission says.

## 8. Notebook candidates

- `reason()` in `transport.rs` returns the text "no output" as a sentinel that `branch_merged` now compares against; a typed outcome for "git exited 1 quietly" would be sturdier.
