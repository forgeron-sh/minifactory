# MIS-0045 review

**Reviewed head:** `65aa10169f97e17813e489a0b135db6e27130cc2` (base `a25080c`, branch `claude/mis-0045-coder`).
**Verdict: valid.** No blocking finding. No chore pending.

## Commands (at the reviewed head)

| Command | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | 0 failed: 270, 377 (1 ignored, as before), 252, 0, 211, 0, 1, 2 passed |
| writer and lock tests, 5 runs in a row | 13 passed each time, 48 to 52 s per run |

## Checklist

| Line | Covering test | Fails on old code? |
|---|---|---|
| Hook refusal and stale head keep their cause | store `sync.rs`: `a_push_refused_by_a_hook_keeps_the_hooks_line_and_the_ref`, `a_push_over_a_stale_head_names_the_ref_and_says_rejected` | yes, both |
| Fetch reason unchanged | `an_unknown_remote_is_reported_on_one_line` | unchanged, passes |
| Empty push reaches the remote | `a_push_with_nothing_to_send_still_reaches_the_remote` and the unchanged `..._succeeds_and_moves_nothing` | yes (first) |
| Broken loose ref: push and sync fail naming it, authority unchanged | `a_push_from_an_unreadable_ref_...`, `a_sync_from_an_unreadable_ref_...` | sync: yes. push: no, see note 1 |
| `run` with a broken ref: one warning naming it | `run_push.rs`: `a_ref_that_cannot_be_read_gives_one_push_warning_that_names_it` | no, see note 1 |
| Clean answers for its own drive | `clean.rs`: `a_clean_succeeds_while_the_authority_refuses_...another_cleaned_drive` (fails on old code); `a_refusal_of_the_drives_own_content_is_still_a_clean_not_pushed` (passes on old code, guards `sent: true`) | first yes |
| Eight entry points fail at once under a live `Writer` | `writer.rs`: `a_store_method_under_its_own_live_writer_fails_at_once_and_writes_nothing` | yes |
| Crash lock still reported | `assert_locked`, `a_stale_lock_is_named_with_the_file_to_remove` | unchanged, pass |
| `init` with a global authority | `init.rs`: `init_records_the_authority_locally_when_the_global_config_names_it`; `init_is_idempotent` unchanged | yes (first) |
| Two answers shown | `cli/sync.rs`: `sync_shows_the_two_answers_of_a_question_answered_in_two_clones`; diverged-decision test unchanged | yes |
| `read_tracked` | store `sync.rs`: `read_tracked_returns_what_the_last_fetch_recorded_...`, `read_tracked_is_the_authoritys_while_the_local_ref_diverged` | yes (against a stub) |
| fmt, clippy, tests; report | above; `report.md` maps every line | |

"Fails on old code": the new test files were taken to a worktree at `a25080c` with its own target directory, plus a stub `read_tracked` so they compile. 10 new tests fail there (8 store, 2 CLI). Three pass on old code (push from an unreadable ref, the `run` warning, the `sent: true` refusal); the report says so.

## What I tried to break

- Milestone 2, the focus: with `minifactory sync` through the binary, a decision ref whose file holds `garbage`, an empty line, 40 zeros, or 40 `a` (an id with no object). The authority's refs were identical before and after each run (3 refs). `sync` stopped at the CLI's own listing before reaching the push, so the store-level guard is judged by the two store tests, which compare the authority's refs before and after. Result: no deletion sent.
- Milestone 1: read `push_reason`. Only `command == "push"` uses it, and `hint:` lines and line breaks are dropped. The tests assert both.
- Milestone 3: read `Store::lock` and `StoreLock` drop. The flag is set only after the marker is acquired, cleared on drop, and a failed acquire leaves it unset. No case where a `Store` is left marked held.
- Milestone 2 clean order: drive ref, then own content, then the others in a separate push with its error ignored. Matches the mission.

## Process checks

- Each milestone's tests commit precedes its code commit. The only non-test file in a tests commit is the `read_tracked` stub in `transport.rs` (`9e5dfef`), so that commit compiles alone.
- Every changed file is inside `touches`. No dependency added.
- No removed line in any test file: no assertion weakened.
- No `unwrap`, `panic`, `let _ =` or `#[allow]` added in the diff. The `match { Ok(()) | Err(_) => Ok(()) }` in `push_clean` ignores a failure on purpose and says why.

## Notebook candidates

```markdown
+++
id = "NB-NEW-1"
status = "open"
source = "MIS-0045 review 1, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "65aa101"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`readable_refs` now reads every ref under `refs/minifactory/`, the content refs of cleaned drives included. Before, `snapshot_refspecs` skipped a cleaned drive's content ref without reading it. A broken loose file at that ref now blocks every `push` and `sync` until the file is fixed, although git would not have sent it (the exclusion refspec covers it). Mission line 2 read literally ("a broken loose ref") asks for this, so it does not block.

A later mission would skip cleaned content refs in the sync check as well. Small.
```

```markdown
+++
id = "NB-NEW-2"
status = "open"
source = "MIS-0045 review 1, note 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "65aa101"
kind = "trap"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

In `push_clean`, `self.cleaned_drives()?` runs after the drive ref and this drive's content deletion succeeded. If it errors, the clean returns a plain store error instead of `CleanNotPushed`, though both pushes are done. Not reproduced.

A later mission would map that error to success, as the following push is. One line.
```

```markdown
+++
id = "NB-NEW-3"
status = "open"
source = "MIS-0045 review 1, note 3"
file = "crates/minifactory-store/tests/store/sync.rs"
commit = "65aa101"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The push case of the broken-ref test and the `run` warning test pass on the code before the mission, because gix already names the ref. They guard the behaviour, they do not prove the change. Only the `sync` case proves milestone 2.
```

## Notebook upkeep

Proposed `fixed` by `65aa101` and its milestone commits: NB-0029, NB-0036, NB-0040, NB-0042, NB-0090, NB-0106, NB-0113 (each proven by a test that fails on `a25080c`, except the push half of NB-0106, whose `sync` half is the one that sent a deletion). NB-0114, NB-0084, NB-0077, NB-0060 stay open, as the mission says.
