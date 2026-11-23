# MIS-0005 review 4, after fix round 3

Reviewer: a fresh agent, under DEC-0002. **Commit reviewed: `eaa33c4a57e125efe04a5a3e4e799d1adf5c4fb3`**, the head of `claude/mis-0005-store-hardening`. My standard is blocking finding 1 of `review-3.md` (on `claude/mis-0005-review-3`), its part "What the fixer must change", and checklist line 3 behind it. `fix-round-3.md` is the coder's account. I did not edit code or tests. My scratch crate (`breaker`, built twice: against `eaa33c4` and against `ea80681`) and my worktrees lived in the session scratchpad, outside the repository. Each worktree and each breaker build had its own `CARGO_TARGET_DIR`.

## Verdict

**not valid.**

Review 3's cases are fixed. A symbolic ref under any folder pointing at a counter or a code branch, on the authority, pushed by a clone, or stored by hand, no longer stops any board or any listing. It is reported every time: in `tampered` after the fetch that stores it, and as an `Unreadable` stray in its type's listing. The clone that pushed it fetches and pushes again. Blobs, trees and annotated tags are refused by `fetch` and are strays in `list`. The four new tests fail on `ea80681` and pass now, and no assertion was weakened.

But the new classification is not total, and checklist line 3 is still false for two kinds of symbolic ref that review 3 asked to contain ("a fix ref whose commit cannot be read as a fix item must not stop the boards of the other missions"). That is blocking finding 1. Separately, round 3 turned one failure from loud into silent: a fix item of a mission whose own commit becomes unreadable now disappears from that mission's board, and the flow then advances past it. It does not make a checklist line false, so it is not blocking, but it should be fixed with finding 1 (see "Other findings").

## Blocking findings

1. **A symbolic ref whose target commit cannot be read as an entity, but which `holds` does not classify as `NoSnapshot`, still stops every board in every clone it reaches.** Two such targets:
   - **(a) A commit whose `event.json` or `state.json` is a gitlink** (tree mode `160000`, a submodule entry) to an object the repository does not have. Git sends such a commit, and the authority accepts it, since gitlinks are not followed.
   - **(b) A commit whose `state.json` deserializes as the ref's own entity but does not validate**, for example `FIX-0006` with `round: 0`.
   - Where:
     - (a) `crates/minifactory-store/src/read.rs:172`: `commit` reads each file with `find_object`, which fails with a `Git` error for a missing object. `holds` (`read.rs:213-214`) only turns content errors into `NoSnapshot` and passes every other error on. So `list` fails (`read.rs:393`), and so does `fetch`, before it stores anything (`transport.rs:203`).
     - (b) `holds` decides `Own` from `identity` (`read.rs:123-134`), which only deserializes. `read` also validates (`read.rs:239`). So the ref is listed as an entity (`read.rs:218`), and `read_board` reads every listed fix item (`read.rs:447-448`), which fails.
   - Measured with my breaker. The setup is MIS-0001 in round 1 with FIX-0001 and FIX-0002; MIS-0002 with MIL-0003 and no fix item; DEC-0001; DRV-0001. The bad ref is `refs/minifactory/fixes/FIX-0006`, a symbolic ref to `refs/heads/odd`, which holds the commit. Each case starts from a fresh authority and fresh clones. A is the writer, B a second clone made after the bad ref reached the authority.

     | Target of `fixes/FIX-0006` | On the authority (mode 1) | Symbolic in A, A pushes (mode 2) | Stored by hand in A, A pushes (mode 3) |
     | --- | --- | --- | --- |
     | (a) gitlink `event.json` | A's and B's `fetch` fail: `Git { cannot read a blob: An object with id … could not be found }`, every time. B stores nothing: **both boards fail with `missions/MIS-0001 does not exist`**, every listing is empty. | A reads, and pushes without complaint. Then **A's `fetch` fails** as in mode 1, and so does every later `sync` of A. B as in mode 1. | In A, `list::<FixId>` and **both boards fail** with the same `Git` error. A pushes, then cannot fetch. B as in mode 1. |
     | (b) FIX-0006, `round: 0` | B's `fetch` returns Ok, with `tampered` and `boards` naming FIX-0006 for MIS-0001 and MIS-0002. Then **`read_board` of MIS-0001 and MIS-0002 fails in B and in A**: `fixes/FIX-0006: FIX-0006 claims round 0, outside rounds 1 to 3`. `list::<FixId>` returns FIX-0006 as an entity. | A reads and fetches (its local ref is a `Symbolic` stray). B as in mode 1: both boards fail. | Both boards fail in A at once, and in B after its fetch. |

   - The same gitlink commit under `missions/`, `milestones/`, `decisions/` or `drives/`, on the authority or stored by hand, gives the same failed `fetch` in every clone, and in the clone holding it the listing of that type fails. A gitlink `state.json` behaves like a gitlink `event.json`. All 20 gitlink cases of the matrix fail.
   - Neither kind is new: `ea80681` fails the same cases in the same way. Round 3 did not reach them.
   - Why it blocks: checklist line 3 says a symbolic ref does "not stop any board from reading". Review 3 asked for exactly this kind of target: "a fix ref whose commit cannot be read as a fix item must not stop the boards of the other missions", and its notebook asked that errors from what a ref points at be contained like content errors. These targets are crafted, so they are less likely than a counter or a branch. But a symbolic ref can point at anything a repository holds, and this round's `Holds` claims to classify all of it.
   - What the fixer must change:
     - **Tests first, in `names.rs`**, on the pattern of this round's four tests: `fixes/FIX-0006` as a symbolic ref to a branch holding (a) a commit with a gitlink `event.json`, and (b) a commit whose `state.json` is FIX-0006 with `round: 0`. Cover on the authority, pushed by a clone, and stored by hand as a direct ref. Assert that every board reads in every clone, that the ref is reported, and that the pushing clone can still `fetch` and `push`. Each test must fail on `eaa33c4`.
     - **Then the code.** `holds` must be total over what a commit can hold:
       - an error reading a file of the commit (a missing object, a gitlink, a tree where a blob should be) is `NoSnapshot`, not an error;
       - a snapshot of the ref's own entity that does not validate is not `Own` for `list`. Either `holds` validates, or `read_board` must not let one fix item it cannot read stop the boards of other missions.
     - Keep every existing assertion.

## Other findings, not blocking

- **A mission's own fix item whose latest commit becomes unreadable disappears from that mission's board, silently, and the flow goes on without it.** This is new in round 3.
  - Measured: FIX-0001 started, FIX-0002 pending. On the authority, FIX-0002 is moved forward to a child commit with no files.
    - B's `fetch` returns Ok, with FIX-0002 in `tampered` (`has no event.json`) and `boards` empty. `mission_of` cannot read FIX-0002, so the board of MIS-0001 is not checked (`transport.rs:267`).
    - B's `read_board(MIS-0001)` reads, with one fix item, FIX-0001.
    - B declares FIX-0001 done. `decide` sees every item done and adds the review request. `write_group` writes it: **MIS-0001 is in `Review`, round 1, with FIX-0002 never done.** B pushes; A fetches and reads MIS-0001 in `Review`.
    - On `ea80681` the same tampering made B's board fail (`fixes/FIX-0002: … has no event.json`), so no write was possible.
  - The same holds for FIX-0001 tampered with two items on the board, and for a `state.json` that does not parse.
  - `fix-round-3.md` says that in this case "its own mission's board reports the gap" (`EmptyRound`). That is only true when the dropped item was the round's last one. With two items, the board reports nothing.
  - It is not blocking because no checklist line covers a tampered ref of a real entity, and `fetch` does report it in `tampered`. But the store now writes a flow transition over an open item that it cannot read, which is the opposite of what milestone 4 is for. The change asked in finding 1 is the place to fix it: a fix ref the store cannot read must not stop other boards, but a board whose own items cannot all be read should not read as if complete.
- **A ref under an entity's name that diverged from a local junk ref blocks every push of that clone.** A holds `fixes/FIX-0006` at one empty commit, the authority at another. A's `fetch` lists it in `diverged`, and every `push` of A fails, as an atomic push must. Same on `ea80681`. Contrived, and out of line 3.

## Re-running review 3's cases, and more

The harness reads, after each step: `list` of each of the five types, `read_board` of MIS-0001 and MIS-0002, `read` of DEC-0001 and DRV-0001, each compared with the writer's clean reads. After each case, A syncs, writes DEC-0002 and pushes, and B fetches it. Bad names: `fixes/FIX-0006`, `milestones/MIL-0009`, `missions/MIS-0009`, `decisions/DEC-0009`, `drives/DRV-0009`.

| Family | Cases | `eaa33c4` | `ea80681` |
| --- | --- | --- | --- |
| Symbolic ref to `counters/fixes`, `counters/missions`, `refs/heads/codebranch` | 5 names × 3 targets × 3 modes = 45 | **All contained.** Every board and listing reads as the writer's in A and B. Stored and reported in `tampered` (`has no event.json`), and an `Unreadable` stray in its listing. Under `missions/`, `boards` also flags MIS-0009. The pushing clone reports its own ref as `Symbolic` in `refused` and goes on: A fetches, syncs, writes and pushes; B receives DEC-0002. | 15 of 45 fail: every `fixes/` case stops both boards, and in mode 2 A's fetch fails with `is a symbolic ref`. |
| Symbolic ref to another entity (`MIS-0001`, `MIL-0001`, `FIX-0001`, `DEC-0001`, `DRV-0001`) | 5 × 5 × 3 = 75 | All contained, refused as `OtherEntity`. | All contained. |
| Direct ref, on the authority or by hand, at: an empty commit, a commit with only `state.json`, a `state.json` that does not parse, one naming `XYZ-0001`, a tree as `state.json`, a code commit, the counter's commit | 5 × 7 × 2 = 70 | All contained: stored, reported in `tampered`, `Unreadable` stray. | 14 fail: every `fixes/` case stops both boards. |
| Direct ref at a blob, a tree, an annotated tag | 5 × 3 × 2 = 30 | All contained: refused by `fetch` as `Unreadable`, a stray in the listing of the clone that holds it. | 30 fail: `list` of that type fails in the holder; `fetch` fails on the authority. |
| Direct ref at a commit with a gitlink `event.json` or `state.json` | 5 × 2 × 2 = 20 | **All 20 fail**, finding 1 (a). | All 20 fail. |
| Symbolic ref to a branch holding a gitlink commit, or FIX-0006 `round: 0`, and FIX-0006 `round: 1` of MIS-0002 | 3 × 3 modes | (a) and (b) fail in every mode, finding 1. FIX-0006 of MIS-0002 round 1 stops only MIS-0002 (`claims round 1, but only 0 rounds are opened`), which is its own board. | Same. |

## Trying to break the new classification

- **A `NoSnapshot` ref that a mission's own fix item becomes**: see "Other findings". Moved forward to a commit with no files or a state that does not parse, the item leaves its listing and its board, and the board reads. Moved forward to a state that parses and does not validate (`round: 0`), every board of every clone fails, as on `ea80681` (finding 1 (b)). Moved forward to a valid state naming MIS-0002, only MIS-0002 fails.
- **A ref that flips between kinds on the authority**, with B fetching after each flip: `fixes/FIX-0006` as a symbolic ref to the counter (B stores it, `tampered`); then the counter moves with A's allocation, and the symbolic ref with it (B moves it forward, `tampered` again); then a symbolic ref to FIX-0001 (refused, `OtherEntity`, B keeps its stale ref); then a blob (refused, `Unreadable`); then an unrelated empty commit (reported in `diverged`, left as it is); then deleted (nothing reported, B's ref stays). **At every step every board of B read as the writer's, and B's stale ref stayed an `Unreadable` stray.**
- **Local versus fetched**: A holds `missions/MIS-0009` as a symbolic ref to its counter while the authority holds a blob under that name: `fetch` refuses the blob and skips the local ref, no failure. A holds `decisions/DEC-0009` as a dangling symbolic ref while the authority holds an empty commit: reported as `Symbolic`, skipped, fetch goes on. On `ea80681` both fetches failed.
- **A squatted identifier**: the authority holds `fixes/FIX-0001` at an empty commit before any fix exists. A fetches it, then declares `NotValid` with the FIX-0001 it allocated: `write_group` fails with `fixes/FIX-0001 moved: expected nothing, found …`, and nothing is written. The next allocation gives FIX-0002, so the writer can go on. Acceptable.
- **`verify` output**: for each stored `NoSnapshot` ref, `tampered` carries the content error of `verify` (`… has no event.json`, `state.json does not parse: …`). It names the ref and the cause on one line.

## The fix commits, and what else changed

`ea80681..eaa33c4` holds three commits, and `fix-round-3.md` names all three.

| Commit | What | Judgement |
| --- | --- | --- |
| `3ff84b4` | Tests: four tests in `names.rs` and their helpers (167 added lines, none changed), and the `Unreadable` variant in `read.rs` (3 lines) | Tests come before the code. The variant is needed to compile the round, though the tests do not name it. In a worktree at `3ff84b4` with its own target, it compiles, the four new tests fail, and the eight other `names::` tests pass. |
| `feb9dfe` | Code: `read.rs` (`Holds`, `holds`, `list`) and `transport.rs` (`fetch_locked` only) | Touches no test file |
| `eaa33c4` | `fix-round-3.md` | |

**Findings 2 to 10 of review 1 were not touched.** `git diff ea80681..eaa33c4` changes nothing in `lock.rs`, `group.rs`, `allocate.rs`, `write.rs`, `error.rs`, `layout.rs`, `stored.rs`, `lib.rs` or the model crate. In `transport.rs` only the loop of `fetch_locked` changed; `report`, `tampering`, `mission_of`, `push`, `push_locked` and `sync` are as they were.

The new code follows `CLAUDE.md`: the matches on `Holds`, `Named` and `StrayReason` are exhaustive with no `_`, there is no `unwrap` or `let _ =`, and the model crate is untouched.

## New tests on the old code

`ea80681` with only the new `names.rs` copied in (its own `CARGO_TARGET_DIR`), `cargo test -p minifactory-store --test store names::`: 8 passed, 4 failed.

| Test | On `ea80681` |
| --- | --- |
| `fix_refs_to_a_counter_or_a_branch_on_the_authority_do_not_stop_a_board_from_reading` | **fails**, `names.rs:344`, first board read: `Corrupt { fixes/FIX-0006: … has no event.json }` |
| `fix_refs_to_a_counter_or_a_branch_pushed_by_a_clone_do_not_stop_a_board_from_reading` | **fails**, `names.rs:581`, the pushing clone's `fetch`: `Corrupt { fixes/FIX-0006: is a symbolic ref }` |
| `fix_refs_to_a_counter_or_a_branch_stored_by_hand_do_not_stop_a_board_from_reading` | **fails**, `names.rs:344`, `has no event.json` |
| `refs_at_a_blob_a_tree_or_a_tag_do_not_stop_a_listing_or_a_board` | **fails**, `names.rs:344`, `Git { cannot read a commit: … was kind blob }` |

The same four fail at `3ff84b4`, with the same lines. This matches `fix-round-3.md`.

## Changed tests

`git diff ea80681..eaa33c4 -- crates/minifactory-store/tests` adds 167 lines to `names.rs`, all after line 487, and removes none. No existing assertion was weakened. The assertions are strong enough for what they cover: `assert_every_board_reads` compares the whole `BoardRead` of both boards, `assert_fixes_contained` checks the fix listing's ids exactly. One gap: `assert_reported` accepts the ref in `refused` or in `tampered`, so it does not pin which; my breaker checked it (counter and branch in `tampered`, blob, tree and tag in `refused`).

## Commands, on `eaa33c4`

Toolchain 1.93.0 (pinned), git 2.43.0, 4 CPUs.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. Model: 141 passed. Store integration binary: 71 passed in 102.2 s. Store doc tests: 1 + 2 `compile_fail` passed. CLI: 0. Nothing failed or was ignored. Wall time 125 s. |
| `cargo test -p minifactory-store --test store`, runs 2 to 5 in a row (the racing, lock, allocation, group and sync tests included) | 71 passed each time, in 85.8 s, 77.3 s, 83.1 s and 80.8 s |

## Notebook candidates

- A classification that says what a ref "holds" has to be total: every error from reading what the ref points at, not only content errors, is an answer, and "own" has to mean "readable as own", with the same checks as `read`. (`crates/minifactory-store/src/read.rs:198-221`, `eaa33c4`)
- Leaving an unreadable item out of a listing protects the other boards but hides the item from its own. A board needs to know which of its own items it could not read, which needs an index from mission to fix items, or the fix ref's history read for its `mission`. (`read.rs:447`, `eaa33c4`)
- `fetch` reads the boards of the missions its moved refs belong to, but finds the mission by reading the ref it just stored. A ref it cannot read therefore triggers no board check at all. (`transport.rs:267`, `eaa33c4`)
- A check in `push` that refuses a symbolic ref, or a ref the store cannot classify, would stop these refs at the source instead of at every reader. (`transport.rs`, `push`, out of this round's scope)
- A junk ref that diverges between a clone and the authority blocks every atomic push of that clone. (`transport.rs`, out of this round's scope)
