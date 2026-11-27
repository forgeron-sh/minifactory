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
