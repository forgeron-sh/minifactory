Complete: 12 of 12 checklist lines covered; format, lint and tests pass on 7620925 (the report is the only later change).

## What was built

**Milestone 1.** `transport.rs`: `git_in` builds the reason of a failed `push` with the new `push_reason` (stdout lines starting with `!`, then non-empty stderr lines not starting with `hint:`, trimmed, joined with `"; "`); other commands keep `reason`. `Store::push` runs one `git ls-remote --refs --end-of-options <remote>` when it has no refspec and no cleaned drive.

**Milestone 2.** `readable_refs` (new) lists every ref under `refs/minifactory/` and fails on the first unreadable one; the error is gix's, which names the ref. `snapshot_refspecs` uses it, and `push_locked` (so `sync` and `exchange`) calls it before any `git push`. `push_clean` pushes the drive ref, then deletes this drive's content alone (`delete_content_locked`, new, split out of `delete_cleaned_locked`), then deletes the other cleaned drives' content in a separate push whose failure is ignored.

**Milestone 3.** `Store` gains `holds_lock: Cell<bool>`; `Store::lock` returns `Locked` at once when it is set; `StoreLock<'a>` clears it on drop. The `Locked` message and the doc comments of `Writer` and `Store::writer` say so. `Store::set_authority` reads the local config only (`git config --local --default "" --get`).

**Milestone 4.** `Store::read_tracked::<S>(remote, id)` in `transport.rs`. `sync.rs` adds `; answered here: <A>; on <authority>: <B>` to the diverged line of a question (answers quoted with `{:?}`, or `not answered`) and `"answers"` to the JSON.

## Checklist

| Line | Tests | Variants | Evidence |
|---|---|---|---|
| Hook refusal and stale head keep their cause | `sync.rs`: `a_push_refused_by_a_hook_keeps_the_hooks_line_and_the_ref`, `a_push_over_a_stale_head_names_the_ref_and_says_rejected` | hook line, ref name, `remote rejected`, `rejected`, no `hint:`, no line break | both fail on old code (reason was `error: failed to push some refs...`), pass now |
| Fetch reason unchanged | `an_unknown_remote_is_reported_on_one_line` | fetch | passes unchanged |
| Empty push reaches the remote | `a_push_with_nothing_to_send_still_reaches_the_remote`; `a_push_with_nothing_to_send_succeeds_and_moves_nothing` unchanged | `"nowhere"` is `Rejected`; `--upload-pack=touch <file>` creates no file; empty and populated authority still `Ok` | first fails on old code (`Ok`), passes now |
| Broken loose ref: push and sync fail naming it, authority unchanged | `sync.rs`: `a_push_from_an_unreadable_ref_fails_before_sending_and_names_it`, `a_sync_from_an_unreadable_ref_fails_before_sending_and_names_it` | push and sync (and `exchange`) x authority holds it or not; refs of the authority compared before and after | the sync test fails on old code (`Ok`, the pattern push deletes the ref there); the push test passes on old code, see 7 |
| `run` with a broken loose ref: one warning naming it | `run_push.rs`: `a_ref_that_cannot_be_read_gives_one_push_warning_that_names_it` | exactly one stderr line, `cannot push SES-0001`, the ref, nothing on the authority | passes on old code too, see 7 |
| Clean answers for its own drive | `clean.rs`: `a_clean_succeeds_while_the_authority_refuses_the_content_of_another_cleaned_drive`, `a_refusal_of_the_drives_own_content_is_still_a_clean_not_pushed` | A succeeds, A's content gone here and there, B's stays, deleted by the next push once the hook is gone; A's own refusal gives `CleanNotPushed { sent: true }` | first fails on old code, second passes on old code (guards `sent: true`) |
| Live `Writer`: eight entry points fail at once | `writer.rs`: `a_store_method_under_its_own_live_writer_fails_at_once_and_writes_nothing` | `writer`, `write_group`, `save_drive`, `clean_drive`, `create_mission_with_drive`, `fetch`, `push`, `sync`: `Locked`, under 2 s each, refs unchanged, `writer()` works after the drop | fails on old code (`writer` waited 10.0 s) |
| Crash lock still reported | `assert_locked` in `lock.rs`, `a_stale_lock_is_named_with_the_file_to_remove` in `cli/sync.rs` | | pass unchanged |
| `init` with a global authority | `cli/init.rs`: `init_records_the_authority_locally_when_the_global_config_names_it`; `init_is_idempotent` unchanged | `HOME` with `.gitconfig`; `.git/config` byte for byte after a second `init` | first fails on old code (`git config --local --get` finds nothing) |
| Two answers shown | `cli/sync.rs`: `sync_shows_the_two_answers_of_a_question_answered_in_two_clones`; `sync_reports_a_diverged_ref_instead_of_rewriting_it` unchanged | text line (escaped line break), JSON `answers`, refs unchanged | fails on old code |
| `read_tracked` | `sync.rs`: `read_tracked_returns_what_the_last_fetch_recorded_of_the_authority`, `read_tracked_is_the_authoritys_while_the_local_ref_diverged` | recorded id, id not recorded, remote not fetched, before any fetch, diverged local ref | fail against the empty stub |
| fmt, clippy, tests | | | below |
| This report | | | |

## Commands on the final commit (7620925)

| Command | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | 8 test binaries, 0 failed: 270, 377 (1 ignored, as before), 252, 0, 211 (the store's integration suite), 0, 1 and 2 passed |

## Tests run against the code before the change

Each milestone's tests commit precedes its code commit (`git log --oneline` lists them). I ran the new tests on the old code at that point and saw the failures named above, instead of in a separate worktree. Tests that passed on the old code: the push case of the broken loose ref (gix already names the ref in `Store::push`'s error, which the mission allowed), the `run` warning (`run` uses `push`, not the pattern push), and the `sent: true` refusal of a clean. They guard behaviour the change must keep.

## Commits that changed tests

No existing test was changed. All tests were added as new functions (`clean.rs` only at its end).

## Decisions where the mission left room

- A re-entry on one `Store` reports `Locked` for the lock file, with the message "held by another writer, by this same process, or was left by one that crashed". Cost if wrong: only the wording.
- A broken loose ref is reported with gix's error (`cannot read a ref: The reference at "<name>" could not be decoded`), not a new variant (out of scope). Cost: the wording depends on gix.
- `set_authority` reads the local config with git (`--default ""`), the same way it writes it. Cost: one extra git process per `init`.
- The `"answers"` key is always present in `sync`'s JSON, an empty array when nothing diverged on a question.

## Assumptions that turned out false

The mission says `Store::push` fails on an unreadable ref without naming it. On the gix in use it names it already. `Store::sync` was the case that sent: `has_local_refs` counted the unreadable entry and git's pattern push turned it into a deletion (reproduced on git 2.43.0: `-	:refs/minifactory/missions/MIS-0007	[deleted]`).

## Not done, and why

Nothing from the checklist. The old-code run was done at the tests commit, not in a separate worktree (see above). No stop condition occurred: no existing path takes the lock twice on one `Store` (the whole suite passes with the new check).

## Notebook candidates

None. NB-0029, NB-0036, NB-0040, NB-0042, NB-0090, NB-0106 and NB-0113 are settled by this mission. The git 2.43.0 deletion of NB-0106 is fully closed: neither `push` nor `sync` sends from an unreadable ref.
