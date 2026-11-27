# Review of MIS-0048

- Reviewed head: `2a27e11762aa9b0e09a5f988e8ae08c14ee9eb40` (coder branch `claude/mis-0048-coder`), base `63199678280ba91b58d63a91ecb9754c695f210f`. The branch was not moving. Lane: `full`.
- Verdict: **valid**.
- Blocking findings: none.
- Chores: none. The report maps every checklist line to tests or commands.
- The replaced MIS-0045 test is judged below: accepted, with two notes.

## The replaced test

`a_ref_that_cannot_be_read_gives_one_push_warning_that_names_it` (MIS-0045, milestone 2) became `a_ref_that_cannot_be_read_does_not_stop_the_session_ref_reaching_the_authority` in `ebe76be`.

- It asserted that a broken loose ref that is none of the session's makes `run` print one push warning. After MIS-0048 milestone 2 the pushes after a session record send the session's ref alone (`push_one`), which never reads another ref. The old assertion is false by the mission's own Objective ("a heartbeat moves the session ref on the authority whatever other ref diverged"), and the human's ruling of 2026-11-27 it quotes. A broken ref is one more "other ref". So it is not a weakened assertion: it is a consequence of the decided behaviour, and the mission's list of tests that pass unchanged (`a_reachable_authority_gets_...`, the `AGENT_SAVED` tests) does not include it.
- What MIS-0045 milestone 2 protects still holds and is still tested: the full `push` and `sync` fail before any `git push` runs on a broken loose ref and name it (`tests/store/sync.rs`, `a_push_from_an_unreadable_ref_fails_before_sending_and_names_it`); `push_one` does the same for the session's own ref (`push_one_of_an_unreadable_ref_fails_naming_it_and_runs_no_git`). The new binary test also asserts that the authority ends with the session ref alone, so the broken ref is neither sent nor deleted there.
- DEC-0020 (a save is pushed to the authority): after a save, `Recorder::scan` and `Recorder::end` call `push_save`, which sets `saved`; the thread takes the flag as a push starts, so a save request coalesced with plain ones gives `Store::push` (unit `a_save_request_coalesced_with_plain_requests_gives_one_full_push`), and a save asked during a running push is kept for the next one (`a_save_request_during_a_push_in_progress_is_not_lost`). The `AGENT_SAVED` + `AGENT_AUTHORITY` tests of `tests/cli/run.rs` pass unchanged.
- Consequence to know: the MIS-0045 checklist line "`run` with a broken loose ref prints one push warning line that names the ref" is now true only when a drive save triggers the full push. No binary test shows that case (note 1).

## Commands (at the reviewed head)

- `cargo fmt --check`: no output.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: 286 (cli unit), 407 passed + 1 ignored (cli binary), 270, 247 (store), 1, 2 passed; 0 failed. Same counts as the report.
- `grep -n "drive_history\|drive_save_files" crates/minifactory-cli/src/diff.rs`: prints nothing (read from the diff: `diff::run` goes through `drive_read`).
- Every changed file is inside `touches`, plus the mission's `report.md` and `notes/`. No `Cargo.toml` change: no dependency added. No `#[allow]` added.
- Commit order: for each milestone the tests commit (`9bd08a7`, `ffb6305`, `d37fc60`, `f686394`) comes before its code commit (`95a3872`, `ebe76be`, `2d80941` and `b39421a`, `8ef1ccb`), with empty items in the tests commits so they compile.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| `push_one` moves the session ref only; diverged decision does not make it fail | `tests/store/sync.rs`: `push_one_sends_the_session_ref_and_no_other`, `push_one_succeeds_while_another_ref_diverged`, `push_one_deletes_nothing_on_the_authority` | pass; the diverged test also shows the full `push` refused |
| `Rejected`, `Missing`, broken-ref error, option-named remote | `push_one_of_a_ref_behind_the_authoritys_is_rejected_and_names_it`, `push_one_of_a_missing_ref_runs_no_git`, `push_one_of_an_unreadable_ref_fails_naming_it_and_runs_no_git`, `push_one_to_a_remote_named_like_an_option_runs_nothing` | pass |
| Save request coalesced with plain: full push; plain alone: one-ref push | `run/push/tests.rs`: `a_save_request_coalesced_with_plain_requests_gives_one_full_push`, `plain_requests_alone_give_the_one_ref_push` | pass |
| DEC-0001 diverged: session ref equal, DEC-0001 unchanged, no warning; unsynced decision absent | `tests/cli/run_push.rs`: `a_heartbeat_moves_the_session_ref_while_another_ref_diverged`, `a_decision_never_synced_is_not_sent_by_run` | pass |
| Creation, heartbeats, end, saves still reach the authority | `a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last`; `AGENT_SAVED` tests in `tests/cli/run.rs` | pass, files unchanged |
| `clean_drives` order, `NotCleanable` goes on, `Missing` stops | `tests/store/clean.rs`: `clean_drives_cleans_the_eligible_ones_in_order_and_goes_past_a_skipped_one`, `clean_drives_stops_after_a_missing_drive` | pass |
| `drive clean` fetches once | `tests/cli/clean.rs`: `with_an_authority_and_several_drives_the_clean_fetches_once` | pass; existing clean tests unchanged |
| `drive_read` equals the two calls, same errors | `tests/store/diffs.rs`: `a_read_gives_the_history_and_the_files_of_each_save_as_the_two_calls_do`, `a_save_past_the_last_gives_the_error_of_drive_save_files`, `a_refused_role_gets_the_error_of_drive_save_files_before_anything_is_read` and the cleaned and missing variants | pass; `tests/cli/diff.rs` unchanged |
| fmt, clippy, tests | above | pass |
| Report maps the lines | `report.md` | yes |

I did not re-run the new tests against the old code. The report's red runs rest on the empty-item tests commits, which I checked exist in that order.

## What I tried to break

- `push_one` sending another ref or deleting (milestone 1 focus): read the code. It builds one refspec `<oid>:<ref>` from `layout::ref_of(id)`, with no `+` and no `:<ref>` deletion form, `--end-of-options` before the remote. `push_one_deletes_nothing_on_the_authority` compares the authority's refs before and after. Nothing found.
- Broken loose session ref sent as a deletion: `head_of` fails first and the `Git` error is rewrapped as `Corrupt` naming the ref before any git runs; the test asserts the authority unchanged. Nothing found.
- A save request lost by coalescing with a plain one (milestone 2 focus): `saved` is set under the same lock as `requested` and taken as `requested` is cleared, so a save asked while a push runs is not erased by that push's end. Unit test above. Nothing found.
- `clean_drives` fetching more than once, or cleaning after an error other than `NotCleanable`: covered by `clean_drives_stops_after_a_clean_the_authority_refused` and the `GIT_TRACE` binary test. Not attacked further.
- Concurrency (full lane): I did not repeat the report's five runs of `sync::`/`lock::`; the workspace run above passed once.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0048 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/run_push.rs"
commit = "ebe76be"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

After `ebe76be`, a broken loose ref that is none of the session's reaches `run`'s stderr only through the full push that follows a drive save. The replaced test covered the plain heartbeat case; no binary test shows the warning after a save (the report names the same gap).

A later mission would add one binary test with `AGENT_SAVED` and a broken ref. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0048 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "ebe76be"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

DEC-0020 says a push that fails after a save "is retried at the next heartbeat and at the end". Now the `saved` flag is taken when a push starts, so a full push that fails (an authority offline, or another ref diverged) is not repeated as a full push: the next heartbeat and the end push the session ref alone, and the drive's refs wait for `sync` or the next save. The mission lists the refusal as an accepted risk and the report says so; the text of DEC-0020 and the behaviour now differ.

A human decides: keep the flag until a full push succeeds (small change in `run/push.rs`), or amend DEC-0020.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0048 review 1, note 3"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "8ef1ccb"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`notebook.rs` reads two saves with the same pattern `diff` had (history walk, then one walk per save) and can use `Store::drive_read`. NB-0060 named `diff` only; the report proposes this too.

One small mission, touching `notebook.rs` and its tests.
```

Process note, not a notebook entry: the MIS-0045 test was replaced in the code commit `ebe76be`, not in a tests-first commit. The old assertion cannot pass once the code exists, so the order was unavoidable; the commit message and the report both say it.

## Notebook upkeep

- NB-0084, NB-0077, NB-0060: the mission says it settles them. Proposed `fixed` by `95a3872` + `ebe76be` (NB-0084), `2d80941` (NB-0077), `8ef1ccb` (NB-0060). I did not open the note files.
- NB-0114 stays open, as the mission says.
