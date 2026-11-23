# MIS-0005 review

Reviewer: a fresh agent, under DEC-0002. Code reviewed: `claude/mis-0005-store-hardening` at `60a9e39`, base `85e881f`. I did not edit code or tests. My scratch crates (`breaker`, `rewind`) and worktrees lived in the session scratchpad, outside the repository, each worktree with its own `CARGO_TARGET_DIR` (NB-0017). The worktrees are removed.

## Verdict

**not valid.**

Four of the five milestones hold, and most of the work is solid. The store-wide lock does what milestone 1 asks: in 1712 authority states after pushes, over 720 multi-ref groups written by three writers on one clone, I never saw part of a group, and on the code before the lock the coder's test catches a real half group. The counter, `verify`, the flow check, the hook test and the merge handling all hold under my own checks.

One finding blocks, on checklist line 3. A symbolic ref does not stop board reads in the clone that holds it. But it does stop them everywhere else. `git` transports a symbolic ref as a direct ref, so it arrives in another clone under a well-formed name, holding another entity's commit. If that name is under `fixes/`, `read_board` of **every** mission fails there. This happens through `fetch` when the symbolic ref sits on the authority, and through `push` then `fetch` when it sits in a clone. That is the harm of review 1 finding 5 (one ref refuses every board), and the test of milestone 2 puts a symbolic ref in the repository but not in the authority (`names.rs:110`, `junk(..., false)`).

## Commands, run by me on `60a9e39`

Toolchain 1.93.0 (pinned), git 2.43.0, 4 CPUs. The global git config has `push.negotiate=true`, as in the MIS-0003 reviews.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. `minifactory-model`: 141 passed. `minifactory-store` integration binary `store`: 61 passed in 68.9 s. Store doc tests: 1 passed, plus 2 `compile_fail` passed. `minifactory-cli`: 0. Nothing failed or ignored. Wall time 87 s. |

`cargo test -p minifactory-store`, five times in a row, with nothing else running on the machine:

| Run | Store tests | Doc tests | Binary time | Wall |
| --- | --- | --- | --- | --- |
| 1 | 61 passed | 1 + 2 passed | 77.6 s | 78 s |
| 2 | 61 passed | 1 + 2 passed | 77.5 s | 78 s |
| 3 | 61 passed | 1 + 2 passed | 81.0 s | 81 s |
| 4 | 61 passed | 1 + 2 passed | 77.0 s | 78 s |
| 5 | 61 passed | 1 + 2 passed | 80.0 s | 80 s |

The hook test, `merges::the_authority_refuses_a_push_over_a_head_it_moved_since_advertising_it`, ten times in a row: 10 passed, each between 1.26 s and 1.34 s.

## Checklist

| Line | Covering test (read by me) | Holds? |
| --- | --- | --- |
| A push during group writes never sends part of a group, many times | `lock.rs` `a_push_during_group_writes_never_sends_part_of_a_group`: 10 rounds, one writer and one pusher (push, and sync every fourth round) on one clone, each with its own `Store`, real bare authority. After every push, `half_group` checks every multi-ref group against the authority. The writer moves up to 21 refs in one group. | Yes. On `6ac015c` it failed at the `half_group` assertion with `group 67 has 1 of its 2 refs` (MIS-0009 and MIL-0009), so it catches the real race. My own stress test agrees (below). |
| A stale lock gives an error naming the lock file | `lock.rs` `a_stale_store_lock_is_reported_with_its_file` (`write_group`, `push`, `sync`, each `Locked` naming `minifactory.lock`, one-line message, refs unchanged, file left); `a_stale_ref_lock_is_reported_with_its_file` (`append` over a `DEC-0001.lock`) | Yes. `fetch` is not in the test, but my run shows it waits on the same lock. |
| A misnamed ref, a symbolic ref and a nested name do not stop any board from reading, and are reported | `names.rs` `stray_refs_do_not_stop_a_board_from_reading_and_are_reported` (local junk, local symbolic `milestones/MIL-0003`); `objects.rs` `a_ref_that_names_no_entity_is_reported_by_listing` | **In the clone that holds them, yes. Not in a clone that fetches them** (finding 1). No test puts a symbolic ref on the authority or pushes one. |
| `fetch` creates no local ref that `layout` would not name, and reports it | `names.rs` `fetch_creates_no_ref_the_layout_would_not_name_and_reports_it` (five misnamed or nested names on the authority, local junk left alone) | Yes, as worded. A symbolic ref on the authority is named, so it is created (finding 1). |
| `allocate` refuses a lowered counter, `append` refuses a creation above the counter | `allocate.rs` `a_counter_moved_back_is_refused_naming_both_values` (lowered to 2, and equal to 5), `a_creation_above_the_counter_is_refused` (no counter; one above), `a_fix_item_above_the_counter_is_refused_in_its_group`; doc test `compile_fail,E0277` on `Store::allocate` (`Rewind`) | Yes. The doc test failed on `193d336` ("compile fail ... FAILED"), so the snippet compiled before the seal. My own `Rewind` crate gives E0277 now, and E0603 when it names the sealed module. |
| `verify` reports a hand-edited decision, and `fetch` reports it | `verify.rs` `verify_reports_a_decision_whose_state_was_edited_by_hand`, `fetch_reports_a_tampered_ref_and_still_stores_it` (decision and counter), `fetch_reports_a_board_left_half_way_through_a_transition`; model `a_board_left_half_way_through_a_transition_is_refused_by_from_snapshots` (five cases) | Yes. |
| The authority's compare-and-swap refusal is tested with a hook, deterministically | `merges.rs` `the_authority_refuses_a_push_over_a_head_it_moved_since_advertising_it` | Yes. The hook holds the first push until the second enters, so both read the same advertisement. The test asserts both pushes reached the hook, so the client did not refuse. 10 of 10 runs passed. |
| `append` refuses a merge head, and `fetch` classifies a diverged ref correctly with a merge | `merges.rs` `append_refuses_to_extend_a_merge_head`, `write_group_refuses_to_extend_a_merge_head`, `fetch_follows_every_parent_of_a_merge` (behind, ahead, diverged) | Yes. |
| The racing, allocation, group and sync tests of MIS-0003 still pass unchanged, several times | All pass in the five runs above and on every tests commit. 18 of them changed (see "Changed tests"): 17 in setup only, and one assertion reversed, as milestone 2 requires. | Yes, if "unchanged" means "every assertion kept". The coder asks a human to confirm that reading, and I agree with it. |
| Code rules; clippy; model does no I/O | My grep of both libraries' non-test sources for `unwrap(`, `expect(`, `panic!`, `unreachable!`, `let _ =`, `#[allow`, `_ =>` and literal indexing finds nothing. The model has no `std::fs`, `io`, `net`, `process`, `env`, `Command` or `File::`. Clippy passes. `StrayReason`, `Named`, `FlowIssue` and `StoreError` are matched without `_`. | Yes. |

## Specific checks, in my scratch crate (release build)

**(1) A push never sends part of a group.**
- `breaker race 15`: each round, a fresh bare authority. Three writer threads on one clone, each with its own `Store`, each writing 4 missions with 3 milestones and 8 fix items through the whole flow (validate, every step, not valid, every item, valid). Two pusher threads on the same clone push, or sync every third time, in a loop. A third thread syncs a second clone. After each push I record the authority's refs, and at the end check every multi-ref group: all of its refs or none.
- Result: 15 rounds, 720 multi-ref groups, **1712 authority states checked, 0 with part of a group**. No lock file was left, and every board read back in the second clone at the end. 157 s.
- The lock is inside the functions themselves. In `group.rs:126` (`write_group`, around its `transact` only), `transport.rs:140` (`fetch`), `:302` (`push`) and `:325` (`sync`, held from the fetch to the end of the push). I also checked it by behaviour: with `minifactory.lock` created by hand and removed after 1.5 s, `write_group`, `push`, `sync` and `fetch` each waited and finished after 1.50 to 1.57 s. `allocate` and `append` did not wait. They move one ref and cannot send part of a group, so that is right.
- Stale lock: `push` failed after 10.0 s with `Locked { file: ".../clone0/.git/minifactory.lock" }`, message `<path> is held by another writer, or was left by one that crashed: remove it if no writer runs`.

**(2) Junk refs.**
- In the clone: `fixes/FIX-1`, `fixes/fix-0009`, `fixes/FIX-00001`, `fixes/a/b/FIX-0007`, `missions/MIS-0000`, `missions/MIL-0001`, `counters/other`, `milestones/MIL-0001x`, a symbolic `fixes/FIX-0008 -> FIX-0001` and a symbolic `missions/MIS-0009 -> refs/heads/nowhere`. Every board reads. `list` returns each one among the strays with the right reason. `allocate` is unaffected.
- On the authority: `fixes/junk2`, `drives/DRV-1`, `decisions/DEC-0001/sub`, and symbolic `fixes/FIX-0005 -> FIX-0001` and `milestones/MIL-0009 -> MIL-0001`. A second clone's `fetch` refused the three misnamed ones and created no local ref the layout does not name. But it **created** `fixes/FIX-0005` and `milestones/MIL-0009` as direct refs, flagged both as tampered (`... holds the state of FIX-0001`), and flagged MIS-0001's board. After that, `read_board(MIS-0001)` in that clone fails with `refs/minifactory/fixes/FIX-0005: ... holds the state of FIX-0001`. Every other mission's board fails the same way, because `read_board` reads every fix ref (`read.rs:361-368`). **Finding 1.**
- Through `push`: the first clone's local junk, its symbolic `FIX-0008` included, went to the authority on its next push. On the authority `FIX-0008` is a direct ref to FIX-0001's commit. A third clone's `fetch` created it, and its boards fail the same way.
- `fetch` creates no local ref that `layout` would not name: confirmed, since the local refs of the fetching clone that `layout::named` rejects were `[]`.

**(3) Counters.**
- Counter at MIL-0005, then by hand: lowered to 3, refused; equal to 5, refused; a merge counter at 6 whose second parent says 9, refused (`does not exceed MIL-0009`); `last` holding `MIS-0009`, refused as corrupt.
- 5, then 2, then 3: accepted, and `allocate` returns MIL-0004, a number already handed out. This is the one-generation limit the report states. The mission asks for the parent only, so it is not a defect of this mission.
- `append` of MIL-0007 with the counter at 5: refused (`was never allocated: its counter's last is MIL-0005`). DEC-0001 with no counter: refused (`... is nothing`).
- A creation at or below the counter is accepted even when that identifier's entity existed and its ref was deleted: MIL-0003 created, ref deleted, MIL-0003 created again (finding 5).
- Caller type: my `Rewind` crate fails with E0277 (`Rewind: id::sealed::Sealed` is not satisfied). Naming the seal (`impl minifactory_model::id::sealed::Sealed for Rewind`) fails with E0603 (module `sealed` is private). I found no other public generic that records a caller's `Display` in a ref.

**(4) verify and fetch.**
- A decision whose `state.json` says `Rejected` over a valid `Accepted` event: `verify` returns `latest Rejected, replayed Accepted`. A title changed in `state.json` only: reported too. `fetch` in another clone reports it in `tampered`, with a one-line reason, and stores it.
- A half transition from another clone: a ready mission with its milestone started by plumbing alone. The fetching clone reports `MIS-0001 is ready but MIL-0001 has moved` in `boards`, and `read_board` refuses it with the same reason.

**(5) The hook test.** 10 runs, all passed (table above). I read the hook (`merges.rs:22-44`). The first push waits up to 30 s for a second `entered-` file, and the second push sleeps 1 s. So the second push's advertisement predates the first push's update. That is deterministic, and the test does not rely on timing for its outcome.

**(6) Merges.**
- Ours a linear child of `created`, theirs `merge(root, created)`: diverged.
- Theirs `merge(root, ours)`: forwarded, and reported as tampered (`... is a merge`), since `verify` cannot replay a merge.
- `append` and `verify` on the merge head: refused (`is a merge`).
- A fresh clone's fetch of it: stored and flagged.

## Attempts to break it

- **A lock never released.**
  - A panic in a thread after a store call leaves no lock: `StoreLock` is a value, dropped on unwind.
  - A child process killed in the middle of a push held by a sleeping `pre-receive` hook, with `SIGKILL`, `SIGINT` and `SIGTERM`: in all three cases `minifactory.lock` was left behind. The next push failed after 10.0 s with `Locked` naming the file. For SIGKILL nothing else is possible. For SIGINT and SIGTERM, gix removes its lock files only if the program installs gix's interrupt handler, and nothing does. A Ctrl-C during a slow push therefore leaves the store locked until a human removes the file (finding 3).
- **Deadlock between the store lock and the ref locks.** The order is fixed: the store lock is taken before any ref lock (`write_group`, `fetch`), and nothing that holds a ref lock waits for the store lock, since `append` and `allocate` never take it. So no cycle is possible. In practice, `breaker mixed 180` ran three clones with two threads each for 180 s. Each thread picked at random among: a whole mission through every group, `sync`, `push`, `fetch`, and allocate plus create of a decision. A watchdog would exit on 30 s without progress. Result:
  - 7532 operations, no stall, no `Locked`, no conflict error, no lock file left;
  - every one of the 878 boards of the first clone reads;
  - `fetch` flagged nothing.
- **Long mixed run, what else it showed.**
  - 2437 pushes were refused, and the final `sync` of every clone was refused (`a pushed branch tip is behind its remote`). Once two clones allocate from the same counter between syncs, the counter diverges. `fetch` leaves a diverged ref as it is, and `push` sends every ref atomically, so every later push and sync of that clone is refused, whatever else it holds. At the end of 180 s the authority held 1 mission while the first clone held 878. This behaviour is older than MIS-0005, but this mission is the first to run it at length (finding 6).
  - Reading the 878 boards took 24.1 s, because each `read_board` lists and reads every fix ref of the repository (`read.rs:361`). `fetch` now reads a board for every mission it moved, so a fetch after a long absence grows with missions × fix items (finding 7).
- **A board flagged while nothing is wrong.**
  - In the race, the second clone's fetch flagged 12 boards such as `MIS-0002: the plan has 2 issues, the first: MIL-0005 is listed but not given`.
  - Creating a mission and its milestones takes one `append` each, as `mission_in` in the tests does, so a push between them sends a mission whose milestones do not exist yet.
  - The opposite order, milestones first, would be flagged too, with `Missing` for the mission, since `is_about_content` counts `Missing` (`error.rs:163`).
  - That is a normal creation in progress reported as a broken board (finding 2).
- **Nested junk under a future identifier.**
  - A local `milestones/MIL-0050/sub` makes the creation of MIL-0050 fail with the generic `cannot move refs: Could not commit reference` (a directory/file conflict).
  - On the authority, `decisions/DEC-0001/sub` makes the clone's push of DEC-0001 fail, and with it every later atomic push of that clone, with `fatal: expected 'acknowledgments', received 'packfile'`.
  - Junk that is skipped on read can still block writes (finding 4).
- **A symbolic ref carried between clones.** See (2) and finding 1.

## New tests on the code before each change

Each tests commit holds the code before its milestone, plus empty declarations. In a worktree per commit, each with its own target directory, `cargo test --workspace --no-run` succeeded on all five tests commits, so each compiles on its own. `cargo test --workspace --no-fail-fast` then gave:

| Milestone | Tests commit | New tests that fail there | New tests that pass there |
| --- | --- | --- | --- |
| 1 | `6ac015c` | `lock::a_push_during_group_writes_never_sends_part_of_a_group` (at the `half_group` assertion: `group 67 has 1 of its 2 refs`), `lock::a_stale_store_lock_is_reported_with_its_file`, `lock::a_stale_ref_lock_is_reported_with_its_file` | none |
| 2 | `c7e2f73` | `names::stray_refs_do_not_stop_a_board_from_reading_and_are_reported`, `names::fetch_creates_no_ref_the_layout_would_not_name_and_reports_it`, `objects::a_ref_that_names_no_entity_is_reported_by_listing` (changed) | none |
| 3 | `193d336` | `allocate::a_counter_moved_back_is_refused_naming_both_values`, `allocate::a_creation_above_the_counter_is_refused`, `allocate::a_fix_item_above_the_counter_is_refused_in_its_group`, doc test on `Store::allocate` ("compile fail ... FAILED") | none |
| 4 | `fb65c59` | model `flow::tests::a_board_left_half_way_through_a_transition_is_refused_by_from_snapshots`; `verify::verify_reports_a_decision_whose_state_was_edited_by_hand`, `verify::fetch_reports_a_tampered_ref_and_still_stores_it`, `verify::fetch_reports_a_board_left_half_way_through_a_transition` | none |
| 5 | `4ef8b88` | `merges::append_refuses_to_extend_a_merge_head`, `merges::write_group_refuses_to_extend_a_merge_head`, `merges::fetch_follows_every_parent_of_a_merge` | `merges::the_authority_refuses_a_push_over_a_head_it_moved_since_advertising_it` |

The one new test that passes on the old code is the hook test. That is expected: the authority's compare-and-swap is git's, and the mission asks for coverage, not a change. Every test that existed before each tests commit passed there, the 17 whose setup changed in `193d336` included. My results match the coder's table exactly. I did not run the final tests on `85e881f` itself: they name `Listing`, `verify`, `Fetched::boards` and the new errors, so they cannot compile there. The tests commits are the faithful "before" for each milestone.

## Changed tests

| Test (file) | Change | Judgement |
| --- | --- | --- |
| `objects.rs` `a_ref_that_names_no_entity_is_reported_by_listing` | `list` failing with `Corrupt` on `MIL-0000` becomes `MIL-0000` among the strays as `Misnamed`, plus `ids == [MIL-0001, MIL-0002]` | Reversed as milestone 2 requires, not loosened: the state "a misnamed ref is reported by name" keeps an assertion, and one was added for the ids. |
| `append.rs` `append_all` and 11 tests (`running_before_mil1`, `an_entity_is_created_then_appended_to`, `the_latest_state_equals_the_replay_..._by_append`, `an_event_the_model_refuses_is_not_written`, `a_record_that_does_not_fit_the_head_is_refused`, `of_racing_creations_of_one_entity_exactly_one_wins`, `of_racing_identical_creations_exactly_one_wins`, `a_fix_item_outside_its_verdicts_group_is_refused_by_append`, `creations_and_decision_events_still_go_through_append`) | One `allocated_up_to(...)` line before the creation | Setup only. No assertion touched. The racing creations still race on the same identifier; allocation happens before the barrier. |
| `group.rs` `a_fix_item_created_by_another_writer_meanwhile_is_a_conflict` | `allocated_up_to(&store, fix(1))` | Setup only. The other writer still uses plumbing. |
| `sync.rs` `created` and its callers (`sync_moves_refs_to_and_from_the_authority`, `a_push_over_a_stale_head_is_refused_as_a_whole`, `a_forced_push_is_not_refused_but_the_other_clone_sees_it`, `two_clones_racing_to_push_one_ref_exactly_one_wins`, `a_remote_named_like_an_option_runs_nothing`, and the others that call `created`), and B's MIL-0002 in `a_push_over_a_stale_head_is_refused_as_a_whole` | MIS-0001, MIL-0001 and MIL-0002 written with plumbing (`write_history_at`) instead of `append` | Setup only. The commits hold the same records and snapshots (`write_history_at` folds them with the model). They differ only in their message, so heads differ, but no assertion compares a head with a fixed value. `assert_eq!(a.allocate::<MilestoneId>(), mil(1))` in `sync_moves_refs_...` still holds because no counter is written by the setup. This is the reason the coder gives for plumbing over allocation, and I accept it. |
| `common.rs` `Repo::write_history` | Body moved into `write_history_at` | Same code, now with the message `written by a test`. |
| `lock.rs` (`c7e2f73`) | `Pair` moved to `common.rs` with `second_clone` | Setup only. |
| Code commits `b189df4`, `43284cc`, `21ffe23` | Test diffs | `rustfmt` only: line breaks and one type alias (`Call`). No assertion changed in any code commit. `fed0292` and `3830e13` touch no test. |

Tests were committed before code in every milestone: `6ac015c` then `b189df4`, `c7e2f73` then `43284cc`, `193d336` then `21ffe23`, `fb65c59` then `fed0292`, `4ef8b88` then `3830e13`. The declarations in each tests commit are types, variants and empty functions (`verify` returns `Ok(None)` with `let _ = id;` in `fb65c59`). They are scaffolding, not the change.

## Other checks

- **Touches.** Every changed file is under `crates/minifactory-store/**` or `crates/minifactory-model/**`, plus this mission's `report.md`. No `Cargo.toml` or `Cargo.lock` changed, so no dependency was added.
- **One transaction function.** `nothing_writes_a_ref_but_the_one_transaction` passes and finds one ref write, in `write.rs`. `transact` is called by `allocate.rs:149`, `write.rs:255`, `group.rs:127` and `transport.rs:212`. The lock is a `gix::lock::Marker` on a plain file, not a ref.
- **The model does no I/O.** Confirmed by grep. The new `FlowIssue` and `flow_issue` are pure. I checked each case against `MissionSnapshot::apply` and `Board::declare`: `Problem` is reached only from `Review`, and a not-valid verdict opens its round in the same group as its items. So no board that whole groups make is refused.
- **The report.** Its claims match what I measured, except that "boards still read" holds only in the clone where the junk is (finding 1).

## Findings

1. **Blocks. A symbolic ref breaks every board in the clones it reaches.**
   - Where: `crates/minifactory-store/src/read.rs:361-368` (`read_board` reads every fix ref and stops on the first error), `crates/minifactory-store/src/transport.rs:184-190` (the symbolic check sees only what the tracking ref is, and `git fetch` has already made it direct), and `transport.rs:306-318` (`push` sends a local symbolic ref as a direct one).
   - What happens: a symbolic `fixes/FIX-0005 -> FIX-0001` on the authority, or in any clone that then pushes, arrives in the fetching clone as a well-named ref holding FIX-0001's commit. `fetch` stores it and flags it as tampered. From then on, `read_board` of every mission fails in that clone. A symbolic milestone ref does the same to the board whose plan lists it.
   - Why it matters: checklist line 3 says a symbolic ref does not stop any board from reading. Milestone 2 asks for junk in the authority as well as in the repository. Review 1 finding 5, which this milestone takes, was exactly "one ref refuses every board, and travels". The test covers the symbolic ref locally only (`names.rs:110`, `junk(&pair.authority, &commit, false)`).
2. **Non blocking. `fetch` flags a mission whose creation is still in progress.**
   - Where: `transport.rs:238-245`, with `Missing` counted as content in `error.rs:163`.
   - What happens: a mission and its milestones are created by one `append` each, so a push between them sends a mission whose plan names milestones that do not exist yet. The other clone's `fetch` reports it in `boards` (12 times in my race). Creating the milestones first would be flagged as `Missing` instead.
   - Why it matters: a report that fires on normal work trains people to ignore it.
   - Suggested fix: let the store create a mission with its milestones in one transaction, or have `fetch` not flag a plan whose missing milestones are allocated and not yet created. For the CLI mission at the latest.
3. **Non blocking. Ctrl-C or SIGTERM during a push leaves the store locked.**
   - Where: `crates/minifactory-store/src/lock.rs:41-61`.
   - What happens: gix removes its lock files on a signal only when the program installs gix's interrupt handler. A push can be slow, so an interrupted one is likely. After that, every group write, push, sync and fetch waits 10 s and then fails with `Locked` until a human deletes the file.
   - A second, related risk: a push slower than `LOCK_WAIT` (10 s, easy over a network) makes a concurrent `write_group` fail with `Locked`, and its message invites removing the file "if no writer runs". A human who removes a live lock reopens the half-group window.
   - Suggested fix: the CLI should install the handler. The message, or the lock file's content (the holder's PID), could help tell a live lock from a stale one.
4. **Non blocking. Junk that reads skip can still block writes, and `push` spreads it.**
   - Where: `transport.rs:308` (`refs/minifactory/*` pushed as a glob), `write.rs:193-204`.
   - What happens: a nested junk name under a future identifier (`MIL-0050/sub`) makes that creation fail with a generic error. On the authority, it makes every atomic push of a clone fail with a git protocol message.
   - `push` sends every local junk ref to the authority, so `fetch`'s filter only keeps junk from coming back. The report states this.
   - Suggested fix: push explicit refspecs for refs that `layout` names and that are direct. That would also close the push half of finding 1.
5. **Non blocking. `append` accepts the creation of an identifier at or below the counter, even if that entity existed and was deleted.**
   - Where: `crates/minifactory-store/src/allocate.rs:442-456`.
   - What happens: `check_allocated` proves that a number was handed out, not that it was handed out to this creation. MIL-0003 created, deleted, then created again was accepted.
   - Why it matters: DEC-0009 says a number is never reused. The mission asks only for "above the counter", so this is not a defect of the mission.
   - The counter's one-generation check (5, 2, 3 gives back MIL-0004) is the other half of the same limit, and the report states it.
6. **Non blocking, older than the mission. A diverged ref blocks every later push of its clone, and counters diverge whenever two clones allocate between syncs.**
   - Where: `transport.rs:197-200` and `transport.rs:306-318`.
   - What happens: in my 180 s mixed run, 2437 pushes were refused, and the authority ended with 1 mission while the first clone held 878. The store has no way to give up a diverged counter or entity.
   - Why it matters: this belongs to the CLI mission that relies on `sync`, which needs a recovery path (re-allocate on the remote's counter and rewrite the local creations), or allocation against the authority.
7. **Nit. `read_board` reads every fix ref of the repository, and `fetch` now reads a board per mission it moved.**
   - Where: `read.rs:361`, `transport.rs:238`.
   - What happens: 878 boards took 24.1 s to read. A fetch after a long absence grows with missions × fix items.
   - Suggested fix: an index of fix items by mission, or listing fix items once per fetch, would remove it.
8. **Nit. `fetch` skips the board of a moved milestone or fix it cannot read.**
   - Where: `transport.rs:232-236` (`if let Ok(Some(mission)) = self.mission_of(id)`).
   - What happens: the error is dropped. The ref is reported among the tampered refs, so nothing is hidden, but its mission's board is not read.
9. **Nit. `write_group` writes commit objects before it refuses an unallocated fix item.**
   - Where: `group.rs:376-378`.
   - What happens: a refused group leaves unreferenced objects. The test checks refs only, and refs are unchanged.
10. **Nit. The tests commits were not formatted**, so three code commits carry `rustfmt`-only test diffs. I checked each, and none changes meaning. Running `cargo fmt` before a tests commit keeps the code commits free of test lines.

## What the fixer must change

1. **No ref under a valid name that holds another entity's commit may stop a board from reading.** That is what a symbolic ref becomes once git transports it. Tests first, in `names.rs`:
   - `fetch_creates_no_ref_the_layout_would_not_name_and_reports_it`, or a new test, with a symbolic `fixes/FIX-000N -> FIX-0001` and a symbolic `milestones/MIL-000N -> MIL-0001` on the authority. Assert that after `fetch` every board of the fetching clone reads, and that both refs are reported.
   - A test where a clone holds a local symbolic fix ref, pushes, and a second clone fetches: same assertions in the second clone.
   - Both must fail on `60a9e39`, as they do in my scratch run.

   Then the code. Either `fetch` refuses to create or move a local ref whose remote commit holds another entity's snapshot, and reports it in `refused` with a new `StrayReason`. Or `list` and `read_board` skip such a ref and return it among the strays, like a symbolic one. The first keeps the damage out, the second contains damage already stored, and doing both is best. A ref that is merely tampered (same entity, wrong state) stays stored and reported, as milestone 4 asks. If `push` is changed to send only direct refs that `layout` names (finding 4), say so in the report. Keep every existing assertion.

Findings 2 to 10 do not block. Findings 2, 3, 4 and 6 should go into the CLI mission that relies on `sync`.

## Notebook candidates

- `git` transports a symbolic ref as a direct one. Locally, a symbolic ref can be recognised and skipped; once fetched or pushed, it is a well-named ref holding another entity's commit. A store that guards against junk by name must also check that a ref's content names the entity its ref names, wherever it reads a whole folder. (`crates/minifactory-store/src/read.rs`, `60a9e39`)
- gix removes its lock files on SIGINT or SIGTERM only when the program installs gix's interrupt handler. Without it, a Ctrl-C during a push leaves the store lock behind, and every later write waits and then fails. A binary that uses the store must install the handler. (`crates/minifactory-store/src/lock.rs`, `60a9e39`)
- A ref skipped on read can still block writes. Under the files backend, `X/sub` and `X` cannot both exist, so a nested junk name under a future identifier refuses that creation locally, and refuses every atomic push on the authority. (`crates/minifactory-store/src/transport.rs`, `60a9e39`)
- With allocation in each clone and an atomic push of every ref, two clones allocating between syncs leave a counter diverged, and the clone that lost can never push again without a recovery path. Measure `sync` with several clones over minutes, not in single scenarios. (`crates/minifactory-store/src/transport.rs`, `60a9e39`)
- A harness that locks the same `Mutex` twice in one `println!` deadlocks, because both guards live until the end of the statement. When a stress run stalls after its workers finish, suspect the harness before the code under test. (review method)
