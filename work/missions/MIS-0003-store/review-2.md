# MIS-0003 review, round 2

Reviewer: a fresh agent, under DEC-0002. I did not write the code, the first review or the fix. Branch reviewed: `claude/mis-0003-store` at `6df01ac` (fix round 1 on top of the first review at `9db29b2`). I did not edit code or tests. Every scratch crate and every old checkout lived outside the repository, in the session scratchpad. Toolchain 1.93.0, git 2.43.0.

## Verdict

**not valid.**

Item 2 is fixed. Item 1 is fixed for every write a caller makes with the store's own types: the three writes of the first review are refused, nothing moves and no object is left behind, and creations, decision events and the whole flow through `write_group` still work. But the gate the fixer chose is a method of the public, unsealed trait `Stored`, and `append` is generic over it. A caller that implements `Stored` for its own type over the milestone or mission ref decides for itself whether a record is "written alone", and the store then writes it. I wrote the last milestone's `Done` alone this way, and `read_board` accepted the stuck board. The first review asked to "make it impossible for the store's public API to write what `Board::apply` refuses". Through this path it is still possible, so finding 1 is not closed. The fix is small: seal the trait (see "What the fixer must change").

## Commands, run by me on `6df01ac`

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. `minifactory-model`: 140 passed. `minifactory-store` integration binary `store`: 46 passed. `minifactory-cli`: 0. Store unit tests and doc tests: 0. Nothing failed, nothing ignored. |

`cargo test -p minifactory-store`, 5 more times in a row: 46 passed each time, in 1.87 s (the workspace run), then 2.27 s, 2.78 s, 2.59 s, 2.96 s and 3.16 s. 46 is 40 before the round, plus 5 for item 1 and 1 for item 2, as the fixer says.

No `Cargo.toml` and no `Cargo.lock` changed in the round (`git diff 9db29b2 6df01ac --stat`), so no dependency was added.

## Item 1: proof

A scratch crate outside the repository, depending on `minifactory-model` and `minifactory-store` by path, built in release. Each case starts from a fresh repository. "Unchanged" compares `git for-each-ref` over every ref and `git count-objects -v`, before and after the call.

**(a) The last milestone's `Done` alone.** Board declared through `write_group` up to MIL-0002 implementation done. `append::<MilestoneSnapshot>(MIL-0002, head, Done)`:

```
refused [refs/minifactory/milestones/MIL-0002: a flow record is written with write_group, on its mission's board] (refs unchanged: true, objects unchanged: true)
board unchanged: true
```

**(b) A fix item outside its verdict's group.** Round 1 opened by a not-valid verdict with FIX-0001.

```
append FIX-0002 created alone: refused [refs/minifactory/fixes/FIX-0002: a flow record is written with write_group, ...] (refs unchanged: true, objects unchanged: true)
append FIX-0001 Started alone: refused [refs/minifactory/fixes/FIX-0001: ...] (refs unchanged: true, objects unchanged: true)
write_group of FIX-0002 alone: Err("FIX-0002 must be created in the group of the verdict that opens its round")
```

**(c) A review request, then a valid verdict, while milestones are planned.** MIS-0001 running, MIL-0001 started, MIL-0002 planned.

```
append ReviewRequested: refused [refs/minifactory/missions/MIS-0001: a flow record is written with write_group, ...] (refs unchanged: true, objects unchanged: true)
append Verdict Valid on running mission: refused [MIS-0001: cannot record verdict, the mission is running] (refs unchanged: true, objects unchanged: true)
append Verdict Valid on foreign review request: refused [refs/minifactory/missions/MIS-0001: a flow record is written with write_group, ...] (refs unchanged: true, objects unchanged: true)
```

The foreign review request was written with plumbing, as in the fixer's test.

**Still works.** Through `append`: mission and both milestones created (after `allocate`), a drive created, a decision created, accepted and superseded (read back `Superseded`), another decision created and rejected. Through `write_group` only: validate, the four steps of both milestones, a not-valid verdict with FIX-0001 and FIX-0002, both fix items started and done, then valid. The board reads back with the mission `Done`, round 1, both fix items done, and `replay == read` for the mission.

**The path that still writes (finding 1 below).** In the same crate, a type of the caller's own:

```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
struct Bypass(MilestoneSnapshot);
impl Snapshot for Bypass { /* apply and validate delegate to MilestoneSnapshot */ }
impl Stored for Bypass {
    type Id = MilestoneId;
    type Definition = Milestone;
    /* id, definition_id, create delegate */
    fn written_alone(_: &RecordOf<Self>) -> bool { true }
}
```

On the board of case (a), `store.append::<Bypass>(MIL-0002, head, Done)`:

```
WRITTEN 61c61d1... (refs unchanged: false, objects unchanged: false)
read_board after bypass: mission Running, milestones ["MIL-0001=Done", "MIL-0002=Done"]
decide(Valid): Err(MissionOutOfOrder { got: Verdict, state: Running })
```

That is exactly the stuck state of the first review's case (a). A second type, `Liar`, over the mission ref, with its own `apply` (a valid verdict sets `Done`) and a `validate` that accepts anything, wrote a valid verdict on the foreign review request of case (c); `read::<MissionSnapshot>` then returns `Done` while MIL-0002 is planned. The model is not consulted at all on this path. This was already possible before the round, but the round made `written_alone` the one thing between `append` and the flow refs, and a caller can answer it.

**Every other public path that writes a ref.** `grep` of `src/` for `transact(`: `allocate.rs:57` (counter refs only), `group.rs:122` (`write_group`, after `Board::apply`), `write.rs:244` (`append`), `transport.rs:152` (`fetch`). The only gix ref write is inside `transact` (`write.rs:149-200`), as the scan test `nothing_writes_a_ref_but_the_one_transaction` checks. The public API of the crate is `Store::{open, append, write_group, allocate, fetch, push, sync, read, head, history, replay, list, read_board}`, `layout::*`, `BoardRead`, `Entry`, `Fetched`, `Head`, `Record`, `RecordOf`, `Stored` and `StoreError`. `BoardRead` has private fields and is built only by `read_board` and `write_group`. Two paths besides `write_group` can put a flow event on a mission, milestone or fix ref: `append` with a caller's `Stored` (finding 1), and `fetch`, which moves a local ref to whatever the authority holds without reading or validating it (finding 2, accepted by the first review under (l)). Creating a milestone alone through `append` cannot change a board's decision: `read_board` refuses a board whose plan names a milestone without a ref.

## Item 2: proof

Same scratch crate, a repository with one mission, every call of `fetch`, `push` and `sync` with each name below. A marker file path was put in each command; after every call I checked that it does not exist.

| Remote name | fetch / sync | push | File created |
| --- | --- | --- | --- |
| `--upload-pack=touch <file>` | `Rejected`: invalid refspec `+refs/minifactory/*:refs/remotes/--upload-pack=touch <file>/minifactory/*` | `Rejected`: strange pathname blocked | no |
| `--receive-pack=touch <file>` | same, invalid refspec | strange pathname | no |
| `--exec=touch <file>` | same | strange pathname | no |
| `--upload-pack=touch <file>  #` | same | strange pathname | no |
| `my remote` (space) | invalid refspec | does not appear to be a git repository | no |
| `a\nb` (newline) | invalid refspec | could not read from remote repository | no |
| `-x`, `--frobnicate`, `-`, `--`, `--end-of-options` | strange pathname blocked | strange pathname blocked | no |
| `ext::sh -c touch% <file>` | transport 'ext' not allowed | same | no |
| `-c core.sshCommand=touch <file>` | invalid refspec | strange pathname | no |
| `ssh://-oProxyCommand=touch <file>/x` | invalid refspec | strange hostname blocked | no |
| `-oProxyCommand=touch <file>:x` | invalid refspec | strange pathname | no |
| empty string | invalid refspec | no path specified | no |

Every call returned `StoreError::Rejected` on one line, no file was created, and the local refs were unchanged (the counter and MIS-0001). Nothing ran.

**Every place a caller's string reaches a `git` argument.** `run_git` (`transport.rs:54-72`) is the only `Command` in the library. Its arguments are `--git-dir <path>` (the path is a separate argument after `--git-dir`, so it is never parsed as an option), the static command, the static flags, `--end-of-options`, the remote, and a refspec. For `push` the refspec is built from `layout::ROOT` alone. For `fetch` it also holds the remote, through `tracking_root` (`transport.rs:24-26`), as part of the destination ref name. That refspec comes after `--end-of-options` and git checks it as a ref name, so the worst a crafted name does there is an "invalid refspec" error. It has a functional cost, though (finding 3).

## Changed tests

Read in full, old and new. Line numbers are those of the files at `9db29b2`.

| Test | What changed | Judgement |
| --- | --- | --- |
| `append.rs:40`, `an_entity_is_created_then_appended_to` | MIL-0001 is started by `write_group` on a board of MIS-0001 with `[MIL-0001]`, validated, instead of `append`. | Setup only. Every assertion is kept: parent is the head read, history of 2, tree of two files, clean working tree. The test name no longer describes the event write (nit, finding 5). |
| `append.rs:84`, `the_latest_state_equals_the_replay_for_every_entity_type_written_by_append` | Mission, milestones and fix item histories are written by declarations; the four assertions moved unchanged into `check_written`. | Setup only. The declarations write exactly `mission_history`, `milestone_history(1)`, `milestone_history(2)` and `fix_history(1)` (I checked the events and timestamps), and the mission is checked before FIX-0001's last step adds a second review request. MIL-0002 is now checked too, which the old test did not do. Name is stale (finding 5). |
| `append.rs:106`, `an_event_the_model_refuses_is_not_written` | MIL-0001 created and started through its board. | Setup only. The refused `append` calls and their expected errors (`OutOfOrder`, `Invalid`, `DecisionOutOfOrder`) are unchanged, and still reach the model before `NeedsGroup`. |
| `append.rs:169`, `a_stale_head_is_a_conflict_carrying_the_new_head` | The winning and the stale writes are `write_group` on a one-change group (`running_before_mil1`). | Every assertion kept: conflict names MIL-0001, expects the creation, finds the winner; ref unchanged; recreation is a conflict. The stale write is now on the group path. The stale-head conflict of `append` on an event is covered by the new decision race instead. Not weakened. |
| `append.rs:269`, `of_racing_appends_to_one_entity_exactly_one_wins` | Races `write_group` on a one-change group instead of `append`. | Every assertion kept (one winner, each loser's conflict carries the winner, history of 2, replay equals read). It now races the group path; `append`'s race is the new decision test. Name is stale (finding 5). |
| `group.rs:159-179`, `a_group_with_one_conflicting_ref_leaves_all_refs_as_they_were` | The other writer uses plumbing (`write_foreign`) on the head the board was read at. | Setup only. Same events, same parent; the ref listing comparison and the conflict assertions are unchanged. |
| `group.rs:281-282`, `a_fix_item_created_by_another_writer_meanwhile_is_a_conflict` | FIX-0001 created by plumbing (`write_history`). | Setup only. |
| `sync.rs:63-69`, `start`, and its 7 callers | MIL-0001's start is written with plumbing in the clone, and `start` now asserts the clone's ref is at the head given. | Setup only, with one assertion added. `write_foreign` uses `git update-ref` without an old value, which is acceptable for a test writer standing for another machine. `assert_ne!(a_head, b_head)` still holds because each foreign commit has its own message. |
| `group.rs` helpers `mission_in`, `declare`, `steps`, `before_the_last_done`, `last_done` | Moved to `common.rs`. | Identical bodies (`allocate::<MissionId>` instead of the fully qualified path). |

No assertion was removed or loosened. The fixer's list in `fix-round-1.md` is accurate and complete.

## Tests that fail on the old code

I extracted `9db29b2` (code identical to `e25f871`) with `git archive` into the scratchpad, copied in the round's `tests/store/` and added only the `NeedsGroup` variant to `error.rs` so it compiles, then ran it with a fresh target directory:

```
test append::a_review_request_then_a_verdict_with_milestones_planned_is_refused_by_append ... FAILED
test append::a_fix_item_outside_its_verdicts_group_is_refused_by_append ... FAILED
test append::the_last_milestone_done_alone_is_refused_by_append ... FAILED
test sync::a_remote_named_like_an_option_runs_nothing ... FAILED
test result: FAILED. 42 passed; 4 failed
```

The three item-1 tests fail on `append.rs:540` (the write succeeded). The remote test fails with "fetch --upload-pack=touch .../ran-0 ran the command". At `5039e9f` (item 1 fixed, item 2's test only), only the remote test fails, for the same reason. The two other new tests, `creations_and_decision_events_still_go_through_append` and `of_racing_appends_to_one_decision_exactly_one_wins`, pass on the old code, as they should: they guard what must keep working.

One trap I hit and record for the next reviewer: a target directory shared between two `git archive` extractions served a stale test binary, because the extracted files carry the commit's mtime, older than the binary. Each run above used its own target directory.

## Scope and history

- Commits: `58253fb` (tests) then `0957598` (code) for item 1; `5039e9f` (tests) then `a2860a2` (code) for item 2; `6df01ac` the round's report. The code commits touch no test file. `58253fb` does not compile alone: it names `StoreError::NeedsGroup`, added in `0957598` (I confirmed the E0599). The fixer says so.
- Files touched: `crates/minifactory-store/src/{error,stored,transport,write}.rs`, `crates/minifactory-store/tests/store/{append,common,group,sync}.rs`, and `work/missions/MIS-0003-store/fix-round-1.md`. All inside the mission's touches, plus the round's report. `minifactory-model` is untouched.
- Findings 3 to 12 of the first review: untouched. `transact` (finding 3, 9) changed only by the call before it; `read.rs` (findings 4, 5, 12) unchanged; `allocate.rs` (6) unchanged; no hook test added in `sync.rs` (7); `run_git` environment (10) and `leads_to` (11) unchanged.
- Behaviour changes outside the two items: `Stored` gained a required method, a breaking change for any implementor (there is none outside the crate today), and transport now needs git 2.24 or later for `--end-of-options`. Neither is a problem.

## The coder's report

`report.md:51` says "`append` is per entity ... appending the last milestone's `Done` alone is accepted by `append`". That is now false: it is refused with `NeedsGroup`. `report.md:30` lists `of_racing_appends_to_one_entity_exactly_one_wins` as racing appends, and that test now races `write_group`. It matters little: `fix-round-1.md` states the change in the same folder, and a report is an account of its round, not documentation the code relies on. But a reader who opens `report.md` alone will be misled on the one point the review blocked on. A one-line note at `report.md:51` pointing to `fix-round-1.md` would be enough. It does not block.

## Findings

1. **Blocks. `append` still writes flow events, through a caller's own `Stored` type.** `crates/minifactory-store/src/stored.rs:24-41` declares `Stored` public and unsealed (re-exported at `lib.rs:25`), and `write.rs:240` takes the caller's `S::written_alone` as the gate. A caller implementing `Stored` for a wrapper of `MilestoneSnapshot` with `Id = MilestoneId` writes the last milestone's `Done` alone, and `read_board` accepts the stuck board (proof above). With its own `apply` and `validate`, it writes anything at all on a mission ref, and the model is never consulted. This matters because the first review's standard was "impossible for the store's public API", and because `lib.rs` says "every rule comes from `minifactory-model`": with an open trait, the rule comes from whoever calls. The CLI will not do this by accident, but a store whose guarantee rests on every future caller declining to implement a public trait has not closed the path.
2. **Non blocking. `fetch` writes whatever the authority holds on flow refs, unvalidated.** `transport.rs:117-153` moves each local ref forward to the remote's commit without reading its snapshot or its board. A clone that writes a half transition with plumbing and pushes it reaches every other clone. This is milestone 5's design, the first review accepted `fetch` as a fourth writer under (l), and it belongs with findings 3 to 5 of the first review in the CLI mission. I list it because the brief asks for every path.
3. **Non blocking. `fetch` and `sync` work only with a remote name, not with a URL or a path.** `transport.rs:24-26` builds the tracking ref from the remote string, so any remote that is not a valid ref component (`/srv/my repo.git`, `https://host/x.git`, `../authority.git`, anything with `:`, `..`, `//` or a space) makes `fetch` fail with "invalid refspec", while `push` to the same string succeeds. I showed it with a bare repository at a path with a space. Pre-existing, not part of this round. The CLI mission should either resolve the authority to a configured remote name or derive the tracking prefix from something other than the raw string. By reading only, not run: one remote's name can also be a prefix of another's tracking refs (`a` and `a/minifactory/x`), so fetching `a` would read and prune the other's.
4. **Nit. The tests commit of item 1 does not compile alone.** `58253fb` names `StoreError::NeedsGroup`, which only `0957598` adds, so checking out the tests commit cannot show the tests red. Adding the variant (unused) to the tests commit would have kept the red-then-green history checkable. I reproduced the red state by hand, so nothing is lost this time.
5. **Nit. Three test names no longer say what they test.** `append.rs:120` `..._written_by_append` now writes missions, milestones and fixes with `write_group`; `append.rs:349` `of_racing_appends_to_one_entity_exactly_one_wins` races `write_group`; `append.rs:73` `an_entity_is_created_then_appended_to` starts the milestone by a group. The fixer kept the names to keep the diff a setup change, which is a reasonable call in a fix round. A rename later would help the next reader.
6. **Nit. `report.md:51` and `report.md:30` are out of date** (see the section above).

## What the fixer must change

1. **Seal `Stored`.** Make it impossible to implement `Stored` outside `minifactory-store`, for example with a supertrait in a private module (`mod sealed { pub trait Sealed {} }`, `pub trait Stored: sealed::Sealed + ...`), implemented only for the five store types. `append`, `read`, `history`, `replay` and the test helpers keep their `S: Stored` bounds unchanged. Tests first:
   - a `compile_fail` doc test on `Stored` in the store crate that implements it for a wrapper type, as a caller outside the crate would, with an error code (`compile_fail,E0277` or whichever the sealing produces) so it cannot pass for an unrelated error. Doc tests need no new dependency;
   - say in the fix report that, before the seal, the snippet compiled (so the doc test failed), and that after it the snippet fails with that error code. That shows the test proves the seal and not a typo.

   Do not add a dependency (no `trybuild`). Do not change any other behaviour, and keep findings 2 to 6 above and 3 to 12 of the first review out of the round.
2. **Optional, one line.** Add a note at `report.md:51` that fix round 1 closed `append` to flow events, pointing to `fix-round-1.md`.

## Notebook candidates

- A gate written as a method of a public trait is only as strong as the trait is closed. A rule the store must enforce cannot live in an unsealed trait the caller can implement: seal it, or keep the rule in a function the caller cannot replace. (`crates/minifactory-store/src/stored.rs`, `0957598`)
- `--end-of-options` stops git from reading a caller's string as an option, and git 2.43 also blocks a repository path or ssh host starting with `-` ("strange pathname"). A legitimate path that starts with `-` then needs `./`. (`crates/minifactory-store/src/transport.rs`, `a2860a2`)
- Embedding a remote's string in a ref name (`refs/remotes/<remote>/...`) limits the remote to names that are valid ref components: URLs and paths fail with "invalid refspec". (`crates/minifactory-store/src/transport.rs`, `e25f871`)
- When checking old commits with `git archive`, give each extraction its own `CARGO_TARGET_DIR`: the files carry the commit's mtime, older than an existing build, and cargo then runs a stale test binary without recompiling. (review method)
- A new test that passes on the old code proves only that something still works. To prove a fix, run the new tests on the commit before it and list which fail. (review method, `58253fb`)
