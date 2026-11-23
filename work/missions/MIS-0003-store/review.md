# MIS-0003 review

Reviewer: a fresh agent, under DEC-0002. Branch reviewed: `claude/mis-0003-store` at `e25f871`. I did not edit code or tests. My scratch crate lived outside the repository, in the session scratchpad.

## Verdict

**not valid.**

Almost every checklist line holds, and the core work is good. Compare-and-swap, allocation, atomic local groups and the atomic push all held under real contention, and I could not break them: no lost update, no reused number from the counter, no partial group from a stale ref. Two findings block:

1. `Store::append` is a public path that writes, on mission, milestone and fix refs, exactly what milestone 1 made the model refuse. In a scratch crate it wrote the last milestone `Done` without a review request, a fix item outside its verdict's group, and a mission sent to review and then `Done` while its milestones were still planned. `read_board` then accepted all three boards. Checklist line 2 holds in `minifactory-model` and in `write_group`, but not for the store as a whole, and DEC-0009 (cross-entity transitions written together) does not hold either.
2. A remote name that starts with `-` reaches `git` as an option. `fetch("--upload-pack=touch <file>")` ran `touch`.

## Commands, run by me on `e25f871`

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. `minifactory-model`: 140 passed. `minifactory-store` integration binary `store`: 40 passed. `minifactory-cli`: 0. Store unit tests and doc tests: 0. No failures, nothing ignored. |

I ran `cargo test -p minifactory-store` 5 more times in a row: 40 passed each time, between 1.75 s and 2.08 s. Toolchain 1.93.0, git 2.43.0. This environment has `push.negotiate=true` in the global git config. Pushes print "push negotiation failed", but the tests still pass (see finding 10).

## Checklist

| Line | Covering test (read by me) | Holds? |
| --- | --- | --- |
| `next` takes the counter's last value; a test removes the highest and shows the result | `id::tests::removing_the_highest_identifier_does_not_make_next_reuse_it` (MIL-0003 handed out, removed, `next(Some(MIL-0003)) == MIL-0004`); `next_never_returns_an_identifier_already_seen` (now drops the newest as well); store `allocate::a_deleted_entitys_number_is_never_handed_out_again` | Yes. The `Option<I>` signature is the real guard: with it, the model test can hardly fail, so the store test is the one that matters. |
| Duplicate milestone reported; group leaving every milestone done without review refused; fix item outside the opening verdict's group refused | `entity::tests::a_duplicated_milestone_identifier_is_reported`; `flow::tests::a_group_that_leaves_every_milestone_done_without_review_is_refused`, `a_group_that_leaves_every_fix_item_done_without_review_is_refused`, `a_fix_item_outside_the_opening_verdicts_group_is_refused`; store `group::a_group_the_model_refuses_is_not_written` | In the model and in `write_group`, yes. Through the store, **no**: `append` writes both (finding 1). |
| Round 9, `Done` without test hash, fix of another mission refused by validation, in `from_snapshots` and when the store reads a ref | Model: `flow::tests::a_mission_snapshot_with_round_9_is_refused` (also through JSON), `a_done_milestone_without_test_hash_is_refused_by_from_snapshots`, `a_fix_item_of_another_mission_is_refused_by_from_snapshots`. Store: `objects::a_snapshot_that_fails_validation_is_refused_when_read` (a hand-written `Done` without test hash through `read`, round 9 through `read` and `read_board`, fix round 0) | Partly, and I accept it. Round 9 and the missing hash are refused on both paths. A fix item of another mission is refused by `from_snapshots`. `read_board` selects fix items by their `mission` field, so it can never hand one to `from_snapshots` (`objects::a_board_holds_only_the_fix_items_of_its_mission`). The danger the line guards against cannot arise through the store. |
| Ref names exactly those of DEC-0009; listing returns exactly a type's entities | `objects::ref_names_are_exactly_those_of_dec_0009` (5 types, 5-digit id, 5 counters); `listing_a_type_returns_exactly_its_entities` (a counter, `milestones-archive/` and `refs/other/milestones/` nearby) | Yes. Counters are `counters/<folder>` (`counters/milestones`). DEC-0009 says `counters/<type>`, so this is a reasonable reading. |
| `state.json` equals the replay, every entity type | `objects::the_latest_state_equals_the_replay_for_every_entity_type` (histories written with git plumbing, independently of the store); `append::the_latest_state_equals_the_replay_for_every_entity_type_written_by_append` | Yes, for all five types. For drives the check is trivial: `DriveEvent` has no variant, so a drive ref only ever holds its creation. |
| Two racing appends: one wins, the loser gets a conflict with the new head, the ref holds one valid history | `append::of_racing_appends_to_one_entity_exactly_one_wins` (8 threads, 10 rounds); also `of_racing_creations_...`, `of_racing_identical_creations_...`, `a_stale_head_is_a_conflict_carrying_the_new_head` | Yes. The race is real: each thread opens its own `Store` (its own `gix::Repository`), all wait on a `Barrier`, and they contend on the real `.lock` files. The test asserts each loser's `actual` equals the winner's head, a history of length 2, and replay equal to read. It runs within one process. I added 8 separate processes released at the same instant: one winner, seven conflicts. |
| An event the model refuses is not written | `append::an_event_the_model_refuses_is_not_written` (refs and `git count-objects -v` unchanged, for an event, an invalid creation and a decision) | Yes. |
| Concurrent allocations distinct; a deleted entity's number never handed out again | `allocate::concurrent_allocations_give_distinct_identifiers` (8 x 10, exactly 1..=80, counter history 80 long); `a_deleted_entitys_number_is_never_handed_out_again` (the highest, then an older one) | Yes, from the counter. See finding 6 for what the counter does not know. |
| A group with one conflicting ref leaves all refs as they were | `group::a_group_with_one_conflicting_ref_leaves_all_refs_as_they_were` (conflict on each of the two refs in turn, full ref listing compared); `a_fix_item_created_by_another_writer_meanwhile_is_a_conflict`; `of_racing_groups_from_one_board_exactly_one_is_written` | Yes, against other writers. Not against lock-free readers: see finding 3. |
| A push over a stale head is refused as a whole by the authority, nothing moves; bare repository and two clones | `sync::a_push_over_a_stale_head_is_refused_as_a_whole` (stale MIL-0001 sent with a new MIL-0002; authority refs unchanged, MIL-0002 absent, then `sync` refused too); `two_clones_racing_to_push_one_ref_exactly_one_wins`; `two_clones_allocating_the_same_number_cannot_both_push_it` | Yes, with a caveat (finding 7). In the stale test the refusal comes from the pushing client, which sees the non-forward ref and aborts the atomic push. The authority's own compare-and-swap is exercised only when the two racing pushes happen to overlap, which the test does not ensure. I ensured it with a hook. |
| Model does no I/O and names no notebook | `drive::tests::no_library_source_names_the_notebook` (hand list, 7 of 7 library files, still complete); my grep of the model's library sources for `std::fs`, `std::io`, `std::net`, `std::process`, `std::env`, `Command`, `File::` finds nothing | Yes. NB-0003 still applies to the model's scan. |
| No unwrap, panic, unchecked index or `let _ =` outside tests; exhaustive matches; thiserror; clippy for both crates | My grep of both crates' library sources for `unwrap(`, `expect(`, `panic!`, `unreachable!`, `let _ =`, `#[allow`, `_ =>`, literal indexing: none (one `unwrap_or` with a default). `StoreError` and `BoardError` use thiserror. Clippy passes for the workspace. | Yes. |
| Only gix and tempfile new, each with its reason; no copyleft | `crates/minifactory-store/Cargo.toml` gives a reason for every dependency. Lockfile: 115 new packages. I read the licence of the 103 present locally: MIT, Apache-2.0, Zlib, Unlicense, BSD-3-Clause, Unicode-3.0, alone or as alternatives. The 12 not downloaded are platform-only (`windows-*`, `r-efi`, `redox_syscall`, `winreg`, `dunce`, `jiff-tzdb*`, `portable-atomic*`, `winapi-util`). | Yes. `r-efi` offers `MIT OR Apache-2.0 OR LGPL-2.1-or-later`, and MIT applies. `serde`, `serde_json` and `thiserror` were already workspace dependencies. |

## Specific points

- **(a)** Holds. The model has no I/O and no notebook mention. `grep -ri notebook` over both crates' `src/` finds only model test files.
- **(b)** Holds. `next(last: Option<I>)` at `id.rs:122`. The highest identifier is removed in both the model and store tests.
- **(c)** Holds in the model (tests above). `Board::apply` adds the `awaits_review` check (`flow.rs:493-501`), and `add_fix` gets `round_opened_here` (`flow.rs:508`, `flow.rs:722`). Through `append`, it does not hold (finding 1).
- **(d)** Holds, with the reading of the third case given in the table.
- **(e)** Holds. `layout.rs` produces exactly the DEC-0009 table.
- **(f)** Holds for every type, on both paths: plumbing-written and `append`-written histories.
- **(g)** Holds, with real threads and real lock contention. My multi-process run agrees.
- **(h)** Holds. Validation and the model run before any blob is written (`write.rs:218-235`, before `write_record`). Object counts are unchanged in the test and in my runs.
- **(i)** Holds. 16 threads x 25 allocate+create with every third entity deleted: 400 handed out, 400 distinct.
- **(j)** Holds. My 4-ref group (mission verdict plus three fix items, one of them pre-created by another writer) left every ref unchanged.
- **(k)** Holds. See the caveat in finding 7.
- **(l)** Partly. `fetch` is a fourth ref writer: it uses `transact`, so by compare-and-swap. It also lets `git fetch` write `refs/remotes/<remote>/minifactory/*`. Milestone 5 needs it and the report says so, so I accept it. The source scan `append::nothing_writes_a_ref_but_the_one_transaction` holds: one gix ref write, in `write.rs`. The working tree is never touched. `run_git` uses `--git-dir`, and several tests assert `git status --porcelain` is empty.
- **(m)** Holds (see the table).
- **(n)** Holds. Every touched file is under `crates/minifactory-store/**`, `crates/minifactory-model/**` or `Cargo.lock`, plus this mission's `report.md`.

## History

Each milestone has its tests commit before its code commit: `09ee567`, `a847d78` then `b0941dc`; `75b6085` then `7212dd8`; `85d631b` then `5ed6f60`; `3c3c004`, `5115aa7` then `5039c43`; `91b9c31`, `fe54151` then `c602423`. `75b6085` also adds the store's `Cargo.toml`, the lockfile and a one-line `lib.rs`. That is scaffolding the tests need to compile, not code under test.

**`fe54151`, "correct the forced push test to what git does".** It removes one assertion: a `git push --atomic --force` from clone B, sent by the test with the git binary rather than by the store, must fail and leave the authority unchanged. It also removes `receive.denyNonFastForwards` from the shared authority setup. The removed assertion was false about git: `receive-pack` applies `denyNonFastForwards` only to `refs/heads/`. That is a fact about git, not a weakening, and the new test `a_forced_push_is_not_refused_but_the_other_clone_sees_it` asserts the true behaviour. The store's guarantee lives elsewhere, in `push`, whose refspec has no `+` (`transport.rs:161`). Every assertion about the store in `a_push_over_a_stale_head_is_refused_as_a_whole` remains: the push is refused, the authority is unchanged, MIL-0002 is absent, `sync` is refused, and B's refs are unchanged. One assertion was added (`diverged == [MIL-0001]`). The sync comment changed because the fetch now records the authority in tracking refs and no longer fails, which changes the path but not the outcome. The checklist line is still demonstrably true for the store's own push. **Corrected, not weakened.** It does show that the mission's sentence "which the authority refuses unless every ref only moves forward" is false for any client that forces. DEC-0006 already accepts this ("misuse is detected afterwards"), but a human should know the mission text promised more than git gives.

**The nonce in `5039c43`.** I checked the reason in gix-ref 0.69.1, `src/store/file/transaction/prepare.rs:126-134`: `PreviousValue::MustNotExist` passes when the ref already exists *with the new value*. Git commit times are in seconds, so two racers creating the same entity with the same content in the same second write the same commit, and both creations "succeed". The concurrent allocation test caught it (both racers got MIL-0001), and `5115aa7` adds the identical-creation race before the fix. The nonce goes only into the commit message (`write.rs:112`), never into `event.json` or `state.json`, so state-to-replay equality is unaffected; both equality tests pass on the final code. It does not contradict DEC-0009, which says nothing about commit bytes. One consequence: store commits are not reproducible. Any other future writer (the CLI, a migration script) must also make its commits unique, or the race comes back. That is a notebook candidate.

**Test diffs inside code commits.** There are two, neither touching an assertion. `b0941dc`, `id/tests.rs:241,243`: `id.number() % 7 == 0` becomes `id.number().is_multiple_of(7)`, the same for 5, a clippy fix with identical meaning. `7212dd8`, `tests/store/common.rs:12`: drops `Snapshot` from an import. Inside test commits, `09ee567` rewrote four `next` tests for the new signature. I read each one: every state keeps an assertion (`next(None) == 1`, `next(Some(3)) == 4`, `next(Some(41)) == 42`, `next(Some(4)) == 5` and not in the remaining ones, 50 allocations without reuse). In `a_gap_does_not_make_next_reuse_a_number`, the `remaining` array no longer feeds `next`, so its `contains` assertion is now decorative. That is harmless, since the other test removes the highest.

## Attempts to break it

All of these ran in a scratch crate outside the repository, depending on both crates by path, in release mode.

**Lost update.**
- An append from a stale head returns `Conflict { expected: created, actual: started }`, and the ref keeps `started`.
- 30 rounds of 16 threads appending `Started` from the same head: one winner and 15 conflicts every round, history length 2.
- 8 separate processes released at the same millisecond: 1 `ok`, 7 `conflict`, history length 2.
- **No lost update found.**

**Number reuse.**
- Allocate and create MIL-0001..3, delete MIL-0003, allocate: MIL-0004.
- 16 threads x 25 allocate+create, deleting every third entity concurrently: 400 identifiers, 400 distinct, highest MIL-0400.
- **The counter never repeats a number.** What it does not know (finding 6):
  - With the counter ref deleted, `allocate` returns MIL-0001 again, and creating it is a conflict because MIL-0001 exists.
  - An entity created through `append` without allocation (MIL-0002), then two allocations: MIL-0001, then MIL-0002, an identifier whose ref already exists.
  - A hand-written counter commit, a child of the head (so a fast-forward), whose `last` says MIL-0002 while the counter was at MIL-0005: `allocate` returns MIL-0003.

**Partial group.**
- A group of milestone `Done` plus `ReviewRequested`, with the mission ref (or, separately, the milestone ref) moved by plumbing after the board was read: `Conflict` on the moved ref, full ref listing unchanged.
- A 4-ref group (verdict plus three new fix items) with FIX-0003 created meanwhile: `Conflict` on FIX-0003, nothing moved.
- **No partial group against writers.** Against readers it is different. While a group was written, a thread reading the two loose ref files without locks (as `git` readers, `read_board` and `push` do) saw one ref moved and not the other in **1223 of 48752 reads** over 40 group writes (finding 3).

**Board rules through `append`** (finding 1).
- After the board was read one step before the end, `append` of the last milestone's `Done` alone was written. `read_board` returns the mission `Running` with every milestone done; `decide(Valid)` and `decide(NotValid)` are refused ("the mission is running"). Only a hand-built `[ReviewRequested]` group gets it out.
- With MIL-0001 started and MIL-0002 planned, `append` of `ReviewRequested` on the mission was written, then `append` of `Verdict Valid` was written. `read_board` accepts a mission `Done` with milestones `Started` and `Planned`.
- With round 1 open, `append` of a new FIX-0002 (round 1, this mission) was written, and `read_board` includes it. The same item through `write_group` is refused with `FixOutsideVerdict`.

**An event the model refuses.**
- An event naming MIL-0002 appended to MIL-0001: refused ("an event of MIL-0002 cannot apply to MIL-0001").
- `Started` twice: refused.
- Object counts unchanged both times.

**A snapshot a hostile writer committed by hand.**
- A decision created `proposed` whose `state.json` says `accepted`: `read` returns `Accepted` and `replay` returns `Proposed`. `append` of `Superseded` on top is written. The store never compares the two (finding 4).
- A `state.json` with an unknown extra field: read as valid.
- A mission `state.json` set to `Review` while its milestones are planned: `read_board` accepts it, and `decide(Valid)` produces a group.
- A listed milestone whose snapshot names MIS-0002: `read_board` refuses it as a plan issue ("MIL-0002 belongs to MIS-0002").
- A merge commit as head: `read` accepts it, `history` refuses it ("is a merge"), and `append` writes on top of it (finding 11).

**Ref names that should not exist.**
- `milestones/MIL-1`, or the nested `milestones/sub/MIL-0003`: `list::<MilestoneId>` fails as a whole with `Corrupt`; `read_board` is unaffected.
- `fixes/junk`: `list::<FixId>` fails, and so does `read_board` of **every** mission, since it lists all fix refs (finding 5).
- `unknown/X`: ignored by `list`, but `fetch` and `push` carry it to the authority and every clone. A junk ref pushed by clone A reached clone B by B's next `fetch` and broke B's listing.
- A symbolic `milestones/MIL-0003 -> MIL-0001`: listed as MIL-0003, while `read` refuses it as symbolic (finding 12).

**Authority.**
- Two clones push after the same advertisement, held by a `pre-receive` hook that sleeps 1 s. Clone A sends MIL-0001 only. Clone B sends MIL-0001 (stale) and a new MIL-0002. The authority refuses B with `cannot lock ref ...: is at X but expected Y` and `[remote rejected] (atomic transaction failed)`, and MIL-0002 never appears. The authority's own compare-and-swap refuses an atomic push as a whole.
- A ref deleted on the authority comes back on the next `sync` of any clone.
- `fetch("--upload-pack=touch /tmp/claude-0/pwned")` returns `Rejected`, and **the file is created** (finding 2). I reproduced it with the exact argument list of `run_git`, starting from an absent file.

**Locks and packing.**
- A stale `MIL-0001.lock` left by a crashed writer: `append` fails after 10.2 s with a generic `Git` error, and every later write to that ref fails the same way until someone deletes the lock (finding 9).
- After `git pack-refs --all`, `append`, the conflict on a stale head and `list` all behave.
- reftable could not be tried: git 2.43 has no `--ref-format`.

## Findings

1. **Blocks. `append` bypasses every cross-entity rule of the board.** `crates/minifactory-store/src/write.rs:207-243` applies the event to one snapshot only (`write.rs:230`), and `read_board` (`read.rs:229-260`) does not check the mission against its milestones. On mission, milestone and fix refs, the public `append` writes:
   - the last milestone's `Done` without the review request (MIS-0002 finding 3, NB-0006), which leaves the flow stuck for every declaration;
   - a fix item outside its verdict's group (finding 4);
   - a review request, then a valid verdict, while the milestones are planned.

   This matters because milestone 1 hardened the model so that a store could not write half a transition, and DEC-0009 says such transitions are written together. With a second public path the rules are optional, and every board read back accepts the result. The report says so ("Declarations must go through `write_group`"), and milestone 3's wording ("applies the event to the snapshot") invited it. But the checklist's second line is about what the model refuses, and the store writes it. The group tests even rely on this path: `group.rs:159-179` and `group.rs:281-282` use `append` to produce exactly these half states as "another writer".
2. **Blocks. A remote name is passed to `git` where an option is read.** `transport.rs:99-108` and `transport.rs:162` put `remote` as a bare argument. A value such as `--upload-pack=<command>` makes git treat the refspec as a local repository path and run `<command>` through the shell. I observed the side effect. The remote name will come from the CLI and its configuration. A library function that runs a shell command from a string parameter is a defect regardless of today's caller, and the fix is one argument.
3. **Non blocking. A group is all-or-none for writers, not for readers.** `write.rs:149-200`: the files backend renames one lock file per ref after every check. A reader without locks can see one ref moved and not the other (1223 of 48752 reads in my run). `read_board` reads the mission, then the milestones, then the fixes without a consistent snapshot. `push` (`transport.rs:159-163`) lets git read the local refs the same way, so a `sync` running while a group is written can send half the group to the authority. That is the stuck state of finding 1, through the one path DEC-0009 relies on. The window is microseconds, but it exists. The CLI should take one store-wide lock around `write_group` and `push`, or `push` should only send refs whose board reads back without plan issues and without `awaits_review`.
4. **Non blocking. A hand-written `state.json` is trusted when it validates, even when the history says otherwise.** `read.rs:107-126`. A decision can be "accepted" by editing its snapshot, and `append` extends it. Milestone 2 only asks for a replay comparison in a test, so this follows the mission. But nothing in the store ever detects the misuse that DEC-0006 says is "detected afterwards". The CLI will need a check that compares `read` with `replay`, at least for decisions and after a fetch.
5. **Non blocking. One bad ref name breaks every board read, and travels.** `read.rs:216-219` fails the whole listing on the first ref that is not a canonical identifier, and `read.rs:249` lists every fix ref for every board. One `refs/minifactory/fixes/junk` refuses all boards of the repository. `fetch` (`transport.rs:117-150`) copies any name under `refs/minifactory/` from the authority, unchecked, and `push` re-creates on the authority any ref deleted there. A reader that skips a misnamed ref and reports it would contain the damage. `fetch` should refuse to create local refs that `layout` would not name.
6. **Non blocking. The counter is the only memory of numbers, and it is not checked against anything.** `allocate.rs:42-67`. `append` creates an entity under any identifier, allocated or not, so `allocate` can later hand out an identifier whose ref exists (MIL-0002 above). The creation then fails as a conflict, so nothing is overwritten, but the number was "handed out again". A counter commit whose `last` is lower than its parent's is accepted, locally and by the authority, since it is a fast-forward. DEC-0009's "a number is never reused" rests on the counter's honesty. `allocate` could refuse a counter whose `last` does not exceed its parent's, and `append` could refuse a creation above the counter.
7. **Non blocking. The authority's own compare-and-swap is not tested deterministically.** `sync.rs:189-250`. Racing two `push` calls with a barrier mostly gives the second push an advertisement that already includes the first, so the client refuses, not the authority. A `pre-receive` hook on the authority that sleeps holds both pushes after the same advertisement, and makes the refusal by the authority, with a new ref travelling alongside, a fixed test. It is worth adding, because that refusal is the one that protects counters between machines.
8. **Non blocking, for a human. The mission text promised a protection git does not give.** Milestone 5 says the authority "refuses unless every ref only moves forward". For a forced push that is false on stock git and on GitHub (`fe54151`). DEC-0006 covers it, but a later mission that relies on the authority for counters should say so.
9. **Nit. A stale lock turns into a generic error after 10 s.** `write.rs:23`, `write.rs:174-200`. A writer that crashed between prepare and commit leaves `<ref>.lock`, and every write to that ref then fails after 10 s with "cannot move refs". A message that names the lock file would let the CLI tell the human what to remove.
10. **Nit. Transport inherits the user's git configuration.** `transport.rs:54-72`. This environment's global `push.negotiate=true` makes every push print a negotiation failure. Other settings (`url.<x>.insteadOf`, hooks, `remote.<name>.*`) change what `fetch` and `push` do. That is probably wanted for credentials and URLs, but worth a decision in the CLI mission.
11. **Nit. `append` writes on top of a head whose history it cannot read.** `write.rs:225-227` reads only the head's snapshot, so a hand-made merge head is extended, while `history` and `replay` refuse that ref from then on. `leads_to` (`transport.rs:76-89`) follows first parents only, so a merge can also make `fetch` misjudge a diverged ref as behind.
12. **Nit. `list` returns identifiers that `read` refuses.** `read.rs:200-223` does not check that a ref is direct, so a symbolic ref is listed and then refused as corrupt by `read`.

## What the fixer must change

1. **Close the per-entity path for flow events.** Make it impossible for the store's public API to write what `Board::apply` refuses. In `append`, refuse `Record::Event` on mission, milestone and fix refs, and `Record::Created` on fix refs, with an error that names `write_group` as the path. Keep `append` for creating missions, milestones, decisions and drives, and for decision events. If the fixer prefers to keep milestone events in `append`, the alternative is for `append` on those three types to read the entity's board and apply the event as a one-change group through `Board::apply`, refusing what the board refuses. Either way:
   - add store tests showing that each of the three writes above is refused and leaves refs and objects unchanged;
   - change the setup of tests that use `append` for flow events (`append.rs` races and stale-head tests, `group.rs:159-179`, `group.rs:281-282`, `sync.rs` `start`) to `write_group` on a board, or to plumbing where the test models a foreign writer, without removing or loosening any assertion;
   - say in the report, with the lines, every test whose setup changed.

   If the fixer thinks milestone 3's wording forbids this, stop and say so in the report: then it is a decision for a human, not a reason to keep the gap.
2. **Never let a caller's string be read as a git option.** In `run_git`, pass `--end-of-options` before `remote` (git 2.24 and later), or refuse a remote that starts with `-` before calling git. Add a test where `fetch` and `push` with a remote named `--upload-pack=<command that creates a file>` run nothing and return an error.

Findings 3 to 12 are not required for this mission. Findings 3, 5 and 6 should go into the CLI mission that follows.

## Notebook candidates

- gix's `PreviousValue::MustNotExist` accepts a ref that already holds the new value (`gix-ref` `prepare.rs:126`). Two writers of byte-identical commits then both "create" the ref. Every writer must make its commits unique (the store adds a nonce to the message), and racers in tests must write identical content, or the bug hides. (`crates/minifactory-store/src/write.rs`, `5039c43`)
- `receive.denyNonFastForwards` covers `refs/heads/` only. A stock authority, GitHub included, accepts a forced push of `refs/minifactory/*`. What protects these refs is a client that never forces, plus the authority's compare-and-swap against the value it advertised. (`crates/minifactory-store/tests/store/sync.rs`, `fe54151`)
- A rule enforced on the group path is optional while a per-entity write path accepts the same events. When adding a rule that spans entities, close the narrower path for those events too. (`crates/minifactory-store/src/write.rs`, `e25f871`)
- A ref transaction on the files backend is all-or-none for writers, but readers that take no lock, `git push` included, can see half of it between renames. Atomic local write plus atomic push is not atomic end to end without a lock around both. (`crates/minifactory-store/src/write.rs`, `e25f871`)
- Never put a caller-supplied string where `git` parses options: a remote named `--upload-pack=<cmd>` runs `<cmd>`. Use `--end-of-options`. (`crates/minifactory-store/src/transport.rs`, `e25f871`)
- To test the authority's own compare-and-swap, both pushes must get the same advertisement. A `pre-receive` hook that sleeps makes the race deterministic. A barrier before `git push` does not. (`crates/minifactory-store/tests/store/sync.rs`, `e25f871`)
