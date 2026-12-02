# Review of MIS-0095

Reviewed head: `a554c8b` (the coder's head is `46aee09`; `a554c8b` adds only the human ruling and NB-0165's front matter), on base `771ecf4`. Lane `full`.

**Verdict: valid.**

**Blocking findings:** none.

**Chores:** none.

The report starts with `Blocked:` on the `show <MIS-ID>` line. The human ruled on it after the report (end of `mission.md`): that part of milestone 4 and its checklist line are dropped, and NB-0165 is closed as covered. The block is resolved, and the line is not counted as missing.

## Commands

All at `a554c8b`, with a build directory of its own.

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace --no-fail-fast`: every target passes.

  | Target | Passed | Ignored |
  | --- | --- | --- |
  | cli unit | 549 | 0 |
  | cli integration | 985 | 1 |
  | model | 702 | 0 |
  | store | 419 | 0 |
  | doctests | 1 and 2 | 0 |

  The flaky `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` (NB-0304) passed in this run.
- `sync::signals::` five times in a row: 4 of 4 passed each time, in 3.20, 3.23, 3.26, 3.22 and 3.29 s. `lock::` of the store: 6 passed.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| Hook `true` then `false`, for a `writer()` and a `sync`, filtered by repository | `tests/store/lock.rs`: `a_writer_tells_the_hook_…`, `a_sync_tells_the_hook_…` (plus `a_store_that_waits_for_the_lock_does_not_tell_the_hook`) | covered. Both fail on the old code with the declared stub |
| `sync` held by an authority `update` hook: TERM, HUP, INT to the group; a new `sync` exits 0 without naming the lock | `tests/cli/sync.rs` `signals::a_term_…`, `a_hup_…`, `an_interrupt_to_the_group_…` | covered. The three fail on the old code |
| Waiter for a hand-made lock, sent TERM: SIGTERM within 5 s, file kept | `signals::a_term_while_waiting_for_another_writers_lock_leaves_that_lock` | covered. Passes on the old code, as a guard of kept behaviour should |
| Stale lock still named | `a_stale_lock_is_named_with_the_file_to_remove`, the lock test of `race.rs` | unchanged, pass |
| Signals unchanged in `run`, `orchestrate`, `merge`, `checks`, `view`, `view --all` | their existing tests and those of `session.rs` | none edited, all pass |
| Broken cleaned content ref blocks neither `push` nor `sync`; a not-cleaned one blocks both, naming the ref | `tests/store/sync.rs`: `a_broken_content_ref_of_a_cleaned_drive_…`, `…_not_cleaned_still_blocks_both` | covered. The first fails on the old code; the control passes there, as it should |
| Listing failure after both pushes of a clean gives success | `tests/store/clean.rs`: `a_clean_whose_two_pushes_succeeded_is_done_…` (the authority hook spoils the other drive's ref once the content deletion lands) | covered. Fails on the old code |
| Unborn base: not merged; `view --all` lists the counts and `queued 1`, no `unreadable`; detached false; merged base true | `tests/store/merge.rs`: `an_unborn_base_is_not_merged_and_is_no_error`; `tests/cli/overview.rs`: `a_project_on_an_unborn_base_…`; existing detached and merged tests unchanged | covered. Both new tests fail on the old code |
| `sync` refused to coder and fixer (both forms, with and without authority, refs unchanged); author, reviewer, human pass | `tests/cli/roles.rs`: `sync_is_refused_to_the_coder_and_the_fixer_…`, `sync_is_open_to_the_author_the_reviewer_and_the_human`; `tests/cli/marker.rs` unchanged | covered. The refusal test fails on the old code |
| Diverged log ref: fix names `git update-ref refs/minifactory/logs/SES-0001` with the tracking ref, alone and with an entity | `tests/cli/sync.rs`: `a_diverged_log_gets_the_update_ref_…`, `a_diverged_log_is_named_beside_an_entity_…` | covered. Both fail on the old code; the first also runs the named fix and the next `sync` passes |
| `show <MIS-ID>` with a missing fix item | none | dropped by the human ruling |
| File at a drive folder path: exit 0, `kept` line, one warning, bytes unchanged | `tests/cli/worktree.rs`: `a_file_where_a_drive_folder_should_be_is_kept_with_the_warning` | covered. Fails on the old code ("Not a directory") |
| Misnamed drive ref: as with no notebook; beside a notebook, notes listed; `DRV-0009` stray still fails | `tests/cli/notebook.rs`: `a_misnamed_drive_ref_alone_…`, `a_misnamed_drive_ref_beside_a_notebook_…`; existing stray test unchanged | covered by the first test, which fails on the old code. The second passes there too (note 3) |
| The fifteen notes | the checklist's `grep -H` | 30 lines. Fourteen match the table; NB-0165 is `fixed` with the human's disposition, as ruled. The diff of each note touches only `status` and `disposition` |
| Existing tests unchanged; diff inside `touches` | `git diff --stat 771ecf4 a554c8b` | holds. The only change to an existing test file's old lines is `clean::saved_mission_drive_at` made `pub(crate)` |
| fmt, clippy, tests | above | pass |
| Report maps each line | `report.md` section 2 | present |

## What I tried to break

From a scratch crate outside the repository (depending on the store by path, reusing the store's test helpers by `#[path]`), and with the built binary driven from Python and bash.

- **The lock file is gone when the deferred signal ends the process.** TERM then INT 0.2 s apart to the `sync` pid: it ends by SIGINT (the INT-first order) after the push, lock file gone, the next `sync` exits 0. HUP and TERM together: ends by SIGTERM, lock gone. Two INTs to the group: ends by SIGINT within 0.3 s, lock gone. TERM alone: SIGTERM after about 3 s, lock gone. Holds.
- **An ignored signal stays ignored.** `sync` started with TERM ignored (`trap '' TERM; exec`), sent TERM under the lock: exit 0, push landed, lock gone. Holds.
- **A process that does not hold the lock never removes it.** Covered by the mission's test; the store has one lock path (`Store::lock`), and the hook is called only after `acquire_to_hold_resource` succeeded. Holds.
- **Only cleaned content refs are skipped.** A broken loose file at `refs/minifactory/drive-content/DRV-0001-old` or `….DRV-0001.bak`, with DRV-0001 cleaned: `push` and `sync` succeed and skip it, because `readable_refs` matches the error text by substring (note 1). With the authority already holding `DRV-0001-old`, the next push leaves it there: nothing is lost. The ref name is one no command writes, so this is outside the input class of the line (a broken file at a drive's own content ref).
- **No change to `run`, `orchestrate`, `merge`, `checks`, `view`.** Those hold a `Watch`, so at release `listeners` is not zero and the hook returns. Their tests pass unchanged.
- **`sync` refusal before anything is fetched.** Covered by the roles test, which compares the refs of the clone and of the authority. `Actor::from_env` runs before `init::open`. Holds.

## Process checks

- Tests before code: `ce3fae7` before `90bd2a8` (m1, with a declared no-op stub of `set_lock_hook` so it compiles), `f81c69b` before `b7b2099` (m2), `1d18623` before `7cb0029` (m3, m4). `7cb0029` also reformats lines that `1d18623` added to `roles.rs`; no existing test changes.
- The new tests on the old code: base `771ecf4` plus the tests of `a554c8b` and the stub, in a worktree with its own build directory. Failed there: 5 store tests and 9 CLI tests, as listed above. Passed there: the two controls (`…_not_cleaned_still_blocks_both`, `a_store_that_waits_…`), the waiting-lock signal test, `sync_is_open_to_…` and `a_misnamed_drive_ref_beside_a_notebook_…`.
- Every changed file is inside `touches` or the mission's folder. No dependency added; `signal_hook` was already a dependency of the CLI. No `unsafe`, no `#[allow]`.
- The `show` change was written in `7cb0029` and removed in `46aee09`; `read.rs` and `tests/cli/read.rs` are identical to the base at `a554c8b`.
- `notes/contract.md` still states a ruling for `show` ("skips the board … prints the entity alone") that `46aee09` reverted. It is a working note of the coder, not a deliverable; noted here only.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0095 review 1, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "a554c8b"
kind = "defect"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

`readable_refs` skips a ref that fails to parse when its error text contains the name of a cleaned drive's content ref, as a substring. So a broken loose file at a ref whose name starts with that name, such as `refs/minifactory/drive-content/DRV-0001-old` or `DRV-0001.bak` with DRV-0001 cleaned, is skipped too, and `push` and `sync` succeed. Reproduced from a scratch crate: both return `Ok(())`; when the authority already held `DRV-0001-old`, it still holds it after the push, so nothing was lost. Read literally, the Review focus "a broken ref anywhere else still blocks `push` and `sync`" is false for that name. No command writes such a name, so it is outside the line's input class.

Compare the ref name exactly: recover the path from the error, or check the cleaned refs' files before listing. Small and cheap.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0095 review 1, note 2"
file = "crates/minifactory-cli/src/session.rs"
commit = "a554c8b"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Two short windows of `lock_hook`. At release, a signal that lands after `watch.pending()` is read and before the hold's `Listener` is dropped sets a flag nobody reads, while `idle` is still false, so the conditional default does not fire either: the signal is lost and the command goes on. The report says such a signal "falls to the default action as before", which is not what the code does. At the take, a signal between `acquire_to_hold_resource` and `Watch::start` still ends the process with the lock file left, as the report says. Both windows are microseconds; neither was reproduced.

Set the hold's `Listener` idle before reading `pending`, or read the flags again after unregistering; start the `Watch` before taking the marker (the hook's contract would change). Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0095 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/notebook.rs"
commit = "a554c8b"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`a_misnamed_drive_ref_beside_a_notebook_leaves_the_notes_listed` passes on the code before MIS-0095 too: when the notebook drive is found, `notebook::find` never looks at the strays. It guards the behaviour but does not show NB-0157's fix; `a_misnamed_drive_ref_alone_answers_as_with_no_notebook` does (it fails on the old code).

Nothing to do unless a later change to `find` needs a test that tells the two orders apart.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0095 review 1, note 4 (the coder's candidate)"
file = "crates/minifactory-store/src/merge.rs"
commit = "a554c8b"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`branch_merged` recognises a detached HEAD by `StoreError::Rejected` whose `reason` equals the text "no output", the fallback that `transport::reason()` gives when `git symbolic-ref -q HEAD` exits 1 with nothing on stderr. If that fallback text changes, a detached HEAD becomes an error of `branch_merged`; the existing detached-HEAD test would catch it.

A typed outcome for "git exited 1 quietly" in `git_output`, or a check of HEAD's file before calling git. Small.
```

## Notebook upkeep

Open notes on files this mission touched:

- NB-0167 (`session.rs`, the sweep's quiet grace has no test): stays open; the mission did not touch the sweep.
- NB-0265 (`transport.rs`, `Store::authority` reads the configuration as it was): stays open; not touched.
- NB-0267 (`main.rs`, `note` word refusal): stays open; not touched.
- NB-0306 (`main.rs`, command words read the process arguments): stays open; not touched.
