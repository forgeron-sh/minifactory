# MIS-0005 report

## What was built

The store now keeps the promises the review of MIS-0003 found it did not, in five milestones. Each has a tests commit followed by a code commit, and each tests commit compiles alone: where a test names something new, the tests commit declares it empty. On the final commit, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: 141 model tests, 61 store tests, and 3 store doc tests (two of them `compile_fail`). No `Cargo.toml` and no `Cargo.lock` changed, so no dependency was added. No CLI command was built.

**Milestone 1, the store-wide lock (finding 3, finding 9).** A new module, `lock.rs`, holds one lock file, `minifactory.lock`, in the repository's common git directory. `write_group` takes it around its ref transaction. `fetch` and `push` take it for their whole run. `sync` takes it once, from the start of the fetch to the end of the push. A caller cannot forget it and cannot turn it off. A push therefore never reads the refs of a group between two of its renames. A lock still held after 10 seconds is `StoreError::Locked { file }`, whose one-line message names the file to remove. That holds for the store lock and for a ref's own `<ref>.lock` (and `packed-refs.lock`) left by a writer that crashed inside `transact`; before, that was a generic "cannot move refs" error.

**Milestone 2, stray ref names (findings 5 and 12).** `layout::named` says what a ref names, an entity in its own type's folder or a counter, only when the layout would produce that exact name. `list` now returns a `Listing { ids, strays }`. A ref of the type's folder that is misnamed, nested or symbolic is skipped and returned as a `Stray` with its `StrayReason`, so one junk ref no longer refuses every board. `fetch` does not create or move a local ref the layout would not name, nor one that is symbolic on the remote, and reports it in `Fetched::refused`.

**Milestone 3, the counter tells the truth (finding 6, review 3 finding 2).** `allocate` checks that a counter's last value exceeds the last value of each parent commit, and refuses it otherwise with `CounterLowered`, which names both values. A creation through `append`, and a new fix item through `write_group`, is refused with `NotAllocated` when its identifier is above the counter's last value or when the type has no counter. `NumberedId` is sealed in the model with a private supertrait implemented by its five identifier types, so `allocate` never records a caller's own `Display`.

**Milestone 4, a snapshot checked against its history (finding 4).** `Store::verify::<S>(id)` reads the head once, validates its `state.json`, replays the history that leads to that head, and returns a `Mismatch { head, latest, replayed }` when they differ. After storing what it moved, `fetch` verifies every moved ref: an entity against its replay, and a counter against its parent. It reports any that does not hold in `Fetched::tampered` and still stores it. It then reads the board of every mission a moved ref belongs to, and reports in `Fetched::boards` any board that does not read back. For a half transition to show at once, a board must be able to fail to read back, and before this mission it could not: review 1 showed `read_board` accepting a mission running with every milestone done. So the model gained `FlowIssue`, checked last by `Board::from_snapshots`. It refuses a board that no sequence of whole groups produces:

- a milestone moved while its mission is draft or ready;
- a running mission with everything done and no review requested;
- an open round without items;
- a review, verdict or round while a milestone, or an item of the round, is unfinished.

Each case is a rule `Board::apply` already enforces on a group, seen from its result.

**Milestone 5, smaller things (findings 7 and 11).** A new test makes the authority's own compare-and-swap deterministic, with a `pre-receive` hook. `append`, and `write_group` for the first change of an entity, refuse a head that is a merge (`check_linear`). `leads_to` walks every parent, with a set of commits already seen.

Every ref move still goes through `Store::transact`, and the scan test `nothing_writes_a_ref_but_the_one_transaction` still finds one ref write. The lock is a `gix::lock::Marker` on a plain file, not a ref.

## Checklist

Store tests are in `crates/minifactory-store/tests/store/<file>.rs`, model tests in `crates/minifactory-model/src/flow/tests.rs`.

| Line of the mission | Covered by |
| --- | --- |
| A push running during group writes never sends part of a group, repeated many times | `lock.rs` `a_push_during_group_writes_never_sends_part_of_a_group`: 10 rounds, each a writer and a pusher on the same clone, each with its own `Store`, against a real bare authority. The writer runs 12 missions whose groups move up to 21 refs; the pusher pushes or syncs in a loop. After every push, every multi-ref group is checked against the authority: all of its refs or none. |
| A stale lock produces an error that names the lock file | `lock.rs` `a_stale_store_lock_is_reported_with_its_file` (`write_group`, `push` and `sync`, each `Locked` naming `minifactory.lock`, nothing moved, the file left in place) and `a_stale_ref_lock_is_reported_with_its_file` (`append` with a `DEC-0001.lock` left in place) |
| A misnamed ref, a symbolic ref and a nested name do not stop any board from reading, and are reported | `names.rs` `stray_refs_do_not_stop_a_board_from_reading_and_are_reported`; `objects.rs` `a_ref_that_names_no_entity_is_reported_by_listing` (changed, see below) |
| `fetch` creates no local ref that `layout` would not name, and reports it | `names.rs` `fetch_creates_no_ref_the_layout_would_not_name_and_reports_it` (junk on the authority and in the fetching clone) |
| `allocate` refuses a lowered counter, and `append` refuses a creation above the counter | `allocate.rs` `a_counter_moved_back_is_refused_naming_both_values` (lowered, and equal to its parent), `a_creation_above_the_counter_is_refused` (no counter, and one counter above), `a_fix_item_above_the_counter_is_refused_in_its_group`; the `compile_fail,E0277` doc test on `Store::allocate`, a caller type `Rewind` that prints `MIS-0001` whatever its number |
| `verify` reports a decision whose `state.json` was edited, and `fetch` reports it | `verify.rs` `verify_reports_a_decision_whose_state_was_edited_by_hand`, `fetch_reports_a_tampered_ref_and_still_stores_it` (a decision and a counter moved back), `fetch_reports_a_board_left_half_way_through_a_transition`; model `a_board_left_half_way_through_a_transition_is_refused_by_from_snapshots` (five cases) |
| The authority's compare-and-swap refusal is tested with a hook, deterministically | `merges.rs` `the_authority_refuses_a_push_over_a_head_it_moved_since_advertising_it` |
| `append` refuses a merge head, and `fetch` classifies a diverged ref correctly when the history has a merge | `merges.rs` `append_refuses_to_extend_a_merge_head`, `write_group_refuses_to_extend_a_merge_head`, `fetch_follows_every_parent_of_a_merge` (behind, ahead and diverged, each through a merge) |
| The racing, allocation, group and sync tests of MIS-0003 still pass, run several times in a row | They pass, with every assertion kept. Some setups changed, though, so they are not literally unchanged (see "Where the mission left room"). Runs in a row are listed under "Commands". |
| Code rules; clippy; model does no I/O | A grep of both libraries' sources for `unwrap(`, `expect(`, `panic!`, `unreachable!`, `let _ =`, `#[allow`, `_ =>` and literal indexing finds nothing. The model has no `std::fs`, `io`, `net`, `process` or `env`, and no `Command`. Clippy passes for the workspace. New enums (`StrayReason`, `Named`, `FlowIssue`) are matched exhaustively, including `StoreError::is_about_content`. |

## Tests on the code before each change

NB-0018 says a new test that passes on the old code proves nothing about the fix. Each tests commit holds the code from before its change, plus empty declarations. I ran `cargo test --workspace --no-fail-fast` on each one, in a git worktree outside the repository, with its own `CARGO_TARGET_DIR` (NB-0017), then removed both.

| Milestone | Tests commit | New tests that fail there | New tests that pass there |
| --- | --- | --- | --- |
| 1 | `6ac015c` | `lock.rs` `a_push_during_group_writes_never_sends_part_of_a_group`, `a_stale_store_lock_is_reported_with_its_file`, `a_stale_ref_lock_is_reported_with_its_file` | none |
| 2 | `c7e2f73` | `names.rs` `stray_refs_do_not_stop_a_board_from_reading_and_are_reported`, `fetch_creates_no_ref_the_layout_would_not_name_and_reports_it`; `objects.rs` `a_ref_that_names_no_entity_is_reported_by_listing` (changed) | none |
| 3 | `193d336` | `allocate.rs` `a_counter_moved_back_is_refused_naming_both_values`, `a_creation_above_the_counter_is_refused`, `a_fix_item_above_the_counter_is_refused_in_its_group`; the `compile_fail` doc test on `Store::allocate` ("Test compiled successfully, but it's marked `compile_fail`") | none |
| 4 | `fb65c59` | model `a_board_left_half_way_through_a_transition_is_refused_by_from_snapshots`; `verify.rs` `verify_reports_a_decision_whose_state_was_edited_by_hand`, `fetch_reports_a_tampered_ref_and_still_stores_it`, `fetch_reports_a_board_left_half_way_through_a_transition` | none |
| 5 | `4ef8b88` | `merges.rs` `append_refuses_to_extend_a_merge_head`, `write_group_refuses_to_extend_a_merge_head`, `fetch_follows_every_parent_of_a_merge` | `merges.rs` `the_authority_refuses_a_push_over_a_head_it_moved_since_advertising_it` |

In every run, every test that existed before the tests commit passed, the 17 MIS-0003 tests whose setup changed in `193d336` included.

The race test is a real race, so on the old code it fails only when a push happens to read the refs during the renames of a group. Before committing it, I ran it against the old code: with 3 rounds it failed 3 times in 5 runs, and with 10 rounds 6 times in 8. I kept 10 rounds. On the final code it has passed every run. The hook test is new coverage, not a fix. The authority's compare-and-swap already worked, so passing on the old code is what it should do.

## Commands

On the final commit:

- `cargo fmt --all -- --check`: no output.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: model 141 passed; store 61 passed; store doc tests 1 + 2 passed; nothing failed or ignored.
- `cargo test -p minifactory-store`, five times in a row: 61 passed each time, plus 1 doc test and 2 `compile_fail` doc tests. The integration binary took 86 s, 83 s, 81 s, 73 s and 69 s, while the old-code runs shared the machine. The lock tests also passed three runs in a row when milestone 1 was written.
- Under `RUSTC_BOOTSTRAP=1`, rustdoc checks `compile_fail` error codes (NB-0019). The `Rewind` doc test and the older `Stored` one both fail with E0277 as declared. On stable the code is not checked.

The store suite takes about 65 seconds, almost all of it the race test. With the lock, the writer waits for each push, and that cost is the price of the guarantee.

## Where the mission left room

- **Creation above the counter includes "no counter".** A type that was never allocated has handed out nothing, so a creation is refused, not waved through. The lenient reading would leave review 1's exact case open, in which an entity created without allocation is later handed out again.
  - The cost is that 17 MIS-0003 tests created entities without allocating. The tests commit of milestone 3 (`193d336`) changes their setup only. Most now allocate first, through a new helper, `allocated_up_to`. The sync tests write MIS-0001 and MIL-0001 (and B's MIL-0002) with plumbing instead, as another writer would, because allocating there would add a counter ref and shift the numbers they assert. No assertion was removed or changed; the commit message lists every test.
  - This does conflict with the checklist line "still pass unchanged", which I read as "every assertion still holds". A human should confirm that reading.
  - The same rule applies to `write_group` for new fix items, since it is the other path that creates entities.
- **`list` returns a `Listing`.** It equals an array when it holds exactly those identifiers and no stray. So the MIS-0003 lines `assert_eq!(store.list::<X>().unwrap(), [...])` compile unchanged, and now also require that no stray ref exists. One MIS-0003 assertion had to change, because the mission reverses it: `objects.rs` `a_ref_that_names_no_entity_is_reported_by_listing` expected `list` to fail on `MIL-0000`, and now expects `MIL-0000` among the strays.
- **The lock.** `fetch` takes it too, since it moves several refs in one transaction and now reads boards. `write_group` holds it only around its transaction, which is all a reader can see half of. A waiter polls every 2 ms for up to 10 s. With gix's growing backoff, the writer in the race test starved behind a pusher that releases the lock only between pushes, and failed with `Locked`. A push that takes longer than 10 s makes a concurrent group write fail with `Locked`, which is a refusal, not a corruption. The message tells the human to remove the file only if no writer runs.
- **Sealing rather than `EntityKind`.** `allocate::<I>()` keeps its signature, and every caller and test is unchanged.
- **`read_board` refuses a half transition.** I put the check in `Board::from_snapshots`, so every reader refuses such a board, not only `fetch`. That is the reading of "a reader never trusts a snapshot it cannot validate". It means a stuck board cannot be used through the store until it is repaired, and repair is the CLI's job. No existing test met a half board, because the MIS-0003 tests that write a foreign half transition never read the board afterwards.
- **What `fetch` verifies.** Refs it forwarded, not refs it left alone. Counters are checked against their parent. An error about what the refs hold (`is_about_content`) is reported, while git, lock and transport errors still stop the fetch.
- **Merge heads in `write_group` as well as `append`**, for the same reason as the creation check.

## What I could not do, and why

- **The counter check sees one generation.** As the mission asks, a counter's last value is compared with its parent's. A hand that lowers a counter and then raises it by one (5, then 2, then 3) passes the check on the third commit, and numbers 4 and 5 come back. Catching that means walking the whole counter history on each allocation, which grows with every number. `verify` could do it for counters if a later mission wants it.
- **`push` still sends local junk.** `fetch` no longer spreads junk between clones, but `push` sends every ref under `refs/minifactory/`, junk included, to the authority. Filtering it needs explicit or negative refspecs. The mission did not ask for it.
- **The race test is not deterministic on the old code** (see above). Making it fail every time would need hooking into gix's renames, which the brief rules out as simulation.

## After the pull request: CI on git 2.55

On CI (git 2.55), the race test failed at first. The writer's `read_board` could not read a loose fix ref, and the pusher could not find a commit. The cause was git's auto-maintenance. A `git fetch` runs `git maintenance run --auto`, and the test's thousands of loose objects pass the `gc.auto` threshold, so `gc` packed the clone's refs and objects while the store read and wrote them.

I reproduced it locally with a global config of `gc.auto = 1`, and the test failed in 6 s. The fix is that `run_git` now passes `-c maintenance.auto=false -c gc.auto=0`: the store's own transport never starts maintenance in a repository it is writing.

With that config, a second race appeared on the test authority. receive-pack starts a detached `gc --auto` that races the next push inside git itself. The store does not run the authority's maintenance, so the test authority in `common.rs` (`Pair`) sets `gc.auto=0`. That is a setup change, and no assertion changed. With `gc.auto = 1` forced, all 61 store tests then passed three runs in a row.

A finding follows: maintenance a human runs by hand while a writer works (`git gc`, `git pack-refs`) can still break a read in progress. gix lists loose refs, then reads them, and a file packed in between is an error. The store lock does not cover processes other than the store.

## Findings worth keeping

- **A lock taken with growing backoff starves behind a holder that releases it only briefly.** gix's quadratic backoff sleeps longer and longer between tries. A writer waiting on a pusher that held the lock for about 30 ms and released it for a few milliseconds gave up after 10 s. Polling at a short fixed interval fixed it. (`crates/minifactory-store/src/lock.rs`)
- **A board can be wrong while every one of its entities is valid.** Snapshot validation and replay both pass on a half transition, since each ref is a correct history of its own. Only a check of the board as a whole, of what whole groups produce, sees it. (`crates/minifactory-model/src/flow.rs`, `Board::flow_issue`)
- **A rule that refuses what was never allocated also closes "no counter".** The lenient reading of "above the counter" leaves a fresh repository open to the exact reuse the rule is for. (`crates/minifactory-store/src/allocate.rs`)
- **A first-parent walk only errs one way.** It can take a ref that is behind or ahead for one that diverged, never the reverse, so review 1's "diverged mistaken for behind" could not happen. The test covers the cases that did. (`crates/minifactory-store/src/transport.rs`)
- **`git fetch` turns a symbolic ref on the remote into a direct ref in the tracking namespace.** A symbolic `milestones/MIL-0003` on the authority therefore arrives as a well-named ref pointing at MIL-0001's commit. `fetch` stores it, and `verify` then reports it, because its snapshot names another entity. Only a local symbolic ref reaches `list` as symbolic.
