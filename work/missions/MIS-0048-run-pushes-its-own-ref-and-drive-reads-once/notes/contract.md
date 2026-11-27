# Contract, MIS-0048

Rows: requirement, variants, test (file), guards a fix (fails on old code: all new items are absent before, so a stub gives the red run).

## M1 push_one (store, tests/store/sync.rs)
- Session ref reaches the authority, nothing else. Variants: session alone; a never-pushed decision present locally stays absent; test `push_one_sends_the_session_ref_and_no_other`.
- A decision diverged does not make it fail, authority decision unchanged: `push_one_succeeds_while_another_ref_diverged`.
- Session ref behind the authority's: Rejected naming the ref, authority unchanged: `push_one_of_a_ref_behind_is_rejected_and_names_it`.
- Missing ref: `StoreError::Missing` for it, authority unchanged, no git (remote "nowhere" would give Rejected if git ran): `push_one_of_a_missing_ref_runs_no_git`.
- Broken loose ref (authority holds it / does not): error naming ref, no git (remote "nowhere"), authority unchanged: `push_one_of_an_unreadable_ref_fails_naming_it`.
- Option-like remote runs nothing (`--upload-pack`, `--receive-pack`, `--exec`, as the push test): `push_one_to_a_remote_named_like_an_option_runs_nothing`.
- Sends no `+`: covered by Rejected test. Deletes nothing, no ls-remote: a cleaned drive's content on the authority stays (`push_one_deletes_nothing_on_the_authority`).
- Reading under the store lock, lock released before git: ruling, read inside a block as `push` does; test of lock release: a push_one against a slow-receive authority does not block a write (copy of `a_write_does_not_wait_for_a_push_in_progress`) if its helpers allow it.

## M2 run (run/push/tests.rs, tests/cli/run_push.rs)
- Save request coalesced with plain ones gives one full push: `a_save_request_coalesced_with_plain_requests_gives_one_full_push`; during a push in progress: `a_save_request_during_a_push_in_progress_is_not_lost`; idle: `..._on_an_idle_pusher_...`. Plain alone: `plain_requests_alone_give_the_one_ref_push` (guards preserved coalescing, passes on the stub); `finish` last push plain.
- Variants of "asks with a save": scan and end (both call `push_save`); write and start ask plain (unchanged `push`).
- Binary: `a_heartbeat_moves_the_session_ref_while_another_ref_diverged`, `a_decision_never_synced_is_not_sent_by_run` (both fail on old code).
- Ruling: `a_ref_that_cannot_be_read_gives_one_push_warning_that_names_it` contradicts the mission's goal (an unrelated broken ref no longer stops a session push); replaced, see report.

## M3 (tests/store/clean.rs, tests/cli/clean.rs)
- Eligible/permanent/eligible; eligible/missing/eligible; refused-by-authority stops (other error than NotCleanable); with authority; fetch failure is the outer error; one `built-in: git fetch` in GIT_TRACE for 2 eligible + 1 skipped.
- Ruling: empty `ids` returns before the lock and the fetch, as no call was made before.

## M4 (tests/store/diffs.rs)
- history/files equal the two calls for saves 0..=3; save past last (4, 5, MAX); refused role, cleaned, missing give the same text as `drive_save_files`; files come from the walked history (a later save is not seen).
