Complete: 10 of 10 checklist lines covered; format, lint and tests pass on the commit named in the last section (see "Commands").

One existing test was replaced, not left unchanged: see "Commits that changed tests" and "Assumptions that turned out false".

## What was built

**Milestone 1.** `Store::push_one<I: NumberedId>(remote, id)` in `transport.rs`. It reads the ref's value with `head_of` under the store lock, releases the lock, then runs `git push --atomic --porcelain --end-of-options <remote> <oid>:<ref>`, no `+`. An absent ref is `StoreError::Missing`; a ref gix cannot read is an error that names it (a `Git` error is rewrapped as `Corrupt` with the ref's name, since the message gix gives need not name it). No git runs in either case. It sends nothing else, deletes nothing, runs no `ls-remote`.

**Milestone 2.** `run/push.rs`: the closure given to `Pusher::spawn` now takes `full: bool`. `Pusher::request_save` sets a `saved` flag next to `requested`; the thread takes the flag when a push starts, so a save request coalesced with plain ones gives one full push, and a save request made during a push in progress is kept for the next one. `Recorder::pusher` (run.rs) calls `Store::push` when `full`, otherwise `Store::push_one(authority, session id)`. `Recorder::scan` and `Recorder::end` call the new `push_save` after `save` returns true; `write` and the push at the start stay on `push`.

**Milestone 3.** `Store::clean_drives` in store `drive.rs`: one lock hold, one fetch (a failed fetch is the outer error), then for each id the old post-fetch body, now `clean_locked`, in order; it stops after the first error other than `NotCleanable`. `clean_drive` calls it with one id. `clean` in `cli/src/drive.rs` calls it once and turns each outcome into the same text, JSON and errors as before. A private alias `CleanOutcome` names the outcome type, because clippy refuses the spelled-out one.

**Milestone 4.** `Store::drive_read(id, role) -> DriveRead<'_>` (exported from `lib.rs`): exists, readers rule, not cleaned, then one walk. `DriveRead::history()` and `DriveRead::files(save)`. `drive_save_files` shares the checks (`readable_drive`) and the per-save reading (`save_files`) with it, so the two cannot give different errors. `diff::run` reads through `drive_read` only; `grep -n "drive_history\|drive_save_files" crates/minifactory-cli/src/diff.rs` prints nothing.

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| `push_one` moves the session ref and no other; diverged decision does not make it fail | `tests/store/sync.rs`: `push_one_sends_the_session_ref_and_no_other`, `push_one_succeeds_while_another_ref_diverged`, `push_one_moves_the_session_ref_forward_after_a_heartbeat`, `push_one_deletes_nothing_on_the_authority` | decision never pushed; mission and milestone never pushed; decision diverged (the full `push` is shown refused in the same test); a ref the authority holds and this clone does not stays; forward move after a heartbeat | all 8 failed against the empty `push_one` (commit 9bd08a7), pass on 95a3872 |
| `Rejected` naming the ref, `Missing`, broken-ref error, option-named remote | `push_one_of_a_ref_behind_the_authoritys_is_rejected_and_names_it`, `push_one_of_a_missing_ref_runs_no_git`, `push_one_of_an_unreadable_ref_fails_naming_it_and_runs_no_git`, `push_one_to_a_remote_named_like_an_option_runs_nothing`, `a_write_does_not_wait_for_a_push_of_one_ref_in_progress` | broken ref with the authority holding the ref and not holding it; remote `origin` and `nowhere` (a refusal there would show git ran); `--upload-pack`, `--receive-pack`, `--exec`; authority refs compared before and after in each | same red and green runs |
| Save request coalesced with plain ones gives one full push; plain alone gives the one-ref push | `run/push/tests.rs`: `a_save_request_coalesced_with_plain_requests_gives_one_full_push`, `plain_requests_alone_give_the_one_ref_push`, `a_save_request_on_an_idle_pusher_gives_a_full_push_and_the_next_plain_one_is_not`, `a_save_request_during_a_push_in_progress_is_not_lost`, `the_last_push_of_finish_is_plain_when_no_save_asked` | save first, last and in the middle of plain requests; idle; during a push; flag reset after a full push; the last push of `finish` | 3 of the 5 failed against the empty `request_save`; the other 2 guard behaviour kept (coalescing; plain stays plain) and pass there, as expected |
| With DEC-0001 diverged, `run` ends with the authority's session ref equal to the local one, DEC-0001 unchanged, no push warning; a decision never synced is absent | `tests/cli/run_push.rs`: `a_heartbeat_moves_the_session_ref_while_another_ref_diverged`, `a_decision_never_synced_is_not_sent_by_run` | diverged built with a second clone as in `sync_reports_a_diverged_ref_instead_of_rewriting_it`; agent paused 3 s with heartbeats every second; `sync_warnings` is 0 and stderr is empty | both failed on the old push logic (commit ffb6305: the first with the push warning naming DEC-0001, the second with 11 refs on the authority), pass on ebe76be |
| Creation, heartbeats, end and drive saves still reach the authority | `a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last` and the `AGENT_SAVED` tests with `AGENT_AUTHORITY` in `tests/cli/run.rs` | unchanged files | pass unchanged: `cargo test -p minifactory-cli --test cli run` 118 passed before the one replacement below, then 9 of `run_push` and the whole workspace after |
| `clean_drives` cleans in order, gives `NotCleanable` and goes on, stops after `Missing` | `tests/store/clean.rs`: `clean_drives_cleans_the_eligible_ones_in_order_and_goes_past_a_skipped_one`, `clean_drives_stops_after_a_missing_drive`, `clean_drives_stops_after_a_clean_the_authority_refused`, `clean_drives_with_an_authority_cleans_each_drive_there`, `clean_drives_whose_fetch_fails_cleans_nothing_and_says_so_as_a_whole` | eligible/permanent/eligible; eligible/missing/eligible (no third outcome, third drive untouched); another error than `NotCleanable` also stops; with an authority; failed fetch is the outer error | all 5 failed against the empty `clean_drives` (d37fc60), pass on 2d80941 |
| `drive clean` with an authority fetches once; existing tests unchanged | `tests/cli/clean.rs`: `with_an_authority_and_several_drives_the_clean_fetches_once` (two eligible drives, one ready mission's drive skipped; counts `built-in: git fetch` lines of `GIT_TRACE`) | one fetch for three drives, two cleaned, one skipped; the pushes are in the trace | failed on the old code (d37fc60, one fetch per drive, skipped included), passes on 2d80941; the existing 11 tests of `tests/cli/clean.rs` and the 30 earlier ones of `tests/store/clean.rs` pass unchanged |
| `drive_read` gives what the two calls give, and their errors | `tests/store/diffs.rs`: `a_read_gives_the_history_and_the_files_of_each_save_as_the_two_calls_do`, `a_read_of_a_drive_never_saved_...`, `a_save_past_the_last_gives_the_error_of_drive_save_files`, `files_come_from_the_history_the_read_walked_not_from_a_new_walk`, `a_refused_role_gets_the_error_of_drive_save_files_before_anything_is_read`, `a_cleaned_drive_gets_...`, `a_drive_that_does_not_exist_gets_...` | saves 0 to 3 of a three-save drive; 4, 5 and `usize::MAX`; refused role for three roles; cleaned; missing, for two roles; a save landing after the walk is not seen, which is what "without walking again" means | all 7 failed against the empty `drive_read` (f686394), pass on 8ef1ccb; the grep above prints nothing; the 16 tests of `tests/cli/diff.rs` pass unchanged |
| fmt, clippy, tests, code rules | whole workspace | | see Commands |
| This report | | | this file |

## Commands

On the final code commit, before the notes and report commit (the commit of the notes and this report is the branch head):

- `cargo fmt --check`: no output.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: 286 + 407 (1 ignored, run by another test) + 270 + 247 + 1 + 2 passed, 0 failed.
- Concurrency (the `full` lane): `cargo test -p minifactory-store --test store -- sync:: lock::` five times in a row: 36 passed each time.

## Tests run against the code before the change

The new tests use items that do not exist before, so they cannot compile on the old commit. Each milestone's tests commit holds the items empty (`push_one`, `request_save`, `clean_drives`, `drive_read` and `DriveRead`) and the tests ran there: that run is the red evidence of the table. In milestone 2 the empty `request_save` leaves `Store::push` as the only push, so the two binary tests failed on the old behaviour itself.

## Commits that changed tests

- ffb6305: the closure given to `Pusher::spawn` takes the new `full` argument, so the `Fake` of `run/push/tests.rs` takes it and records it. Setup only; no assertion touched.
- ebe76be: `a_ref_that_cannot_be_read_gives_one_push_warning_that_names_it` (MIS-0045) is replaced by `a_ref_that_cannot_be_read_does_not_stop_the_session_ref_reaching_the_authority`. An assertion changed, because it asserted the behaviour this mission removes: a broken ref that is none of the session's made every push of `run` fail with a warning, and `push_one` sends no ref but the session's. It is not weakened in what it protects: the authority still ends with no broken ref and no deletion (the new test asserts the authority holds the session ref alone), and the refusal to send from an unreadable ref stays tested for the full `push` (`a_push_from_an_unreadable_ref_fails_before_sending_and_names_it`) and for `push_one` (milestone 1). The mission's list of tests that must pass unchanged did not include it.
- f686394: `saved_mission_drive` of `tests/store/clean.rs` became `pub(crate)` so `diffs.rs` can clean a drive. Visibility only.

## Decisions where the mission left room

- `push_one` of a ref gix cannot read: a `Git` error from `head_of` is rewrapped as `Corrupt` with the ref's name, because the text gix gives is not guaranteed to name the ref. Cost if wrong: the error text differs from `push`'s for the same ref.
- `clean_drives` with no id returns at once, without lock or fetch: before, no call meant no fetch. Cost if wrong: none visible.
- An outer error of `clean_drives` (lock or fetch) is reported by `clean` as `cannot clean <first id>`, the text the first drive's own fetch failure gave before.
- `clean` now cleans every drive before it reads the folder path of the first one cleaned (`folder(&store, id)?`); before, it read it between two cleans. A failure of that read would stop the old loop earlier. It is a path computation that does not fail in practice.
- `drive_save_files` is rebuilt on the same two private helpers as `drive_read`, with the same signature and errors, rather than left as a copy.

## Assumptions that turned out false

- The mission lists the tests that pass unchanged and does not list `a_ref_that_cannot_be_read_gives_one_push_warning_that_names_it`, which cannot pass once `run` sends the session ref alone. See above.
- In the mission, `push_one` returns "the error MIS-0045 gives `push` for" a broken ref. MIS-0045 gives it by listing every ref; `push_one` reads one ref, so it builds the equivalent error itself.

## Not done, and why

- The full push after a save stays as it is, and so does its exposure to a diverged ref (accepted risk of the mission). `a_heartbeat_...` shows the next heartbeat does not suffer from it.
- A drive save whose full push failed, or did not end in time, is not resent by the last push of `run` (that one is plain). `sync` sends it, as the existing warning says.

## Notebook candidates

- `notebook.rs` reads two saves with the same pattern as `diff` and can use `drive_read` (NB-0060 names `diff`): `crates/minifactory-cli/src/notebook.rs`, commit 8ef1ccb.
- A test that a full push after a save reaches the authority while a plain push is running is covered by the unit tests of the thread only (`a_save_request_during_a_push_in_progress_is_not_lost`); no binary test shows a save's drive refs reaching a diverged authority in `run`. Files: `crates/minifactory-cli/tests/cli/run_push.rs`.
