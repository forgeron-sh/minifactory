# MIS-0005 review 3, after fix round 2

Reviewer: a fresh agent, under DEC-0002. **Commit reviewed: `ea80681d38d0803eb879d04567b03114852a15d2`**, the head of `claude/mis-0005-store-hardening`. My standard is blocking finding 1 of `review-2.md` (on `claude/mis-0005-review-2`) and its part "What the fixer must change", with checklist line 3 behind it. `fix-round-2.md` is the coder's account. I did not edit code or tests. My scratch crate (`breaker`, built twice: against `ea80681` and against `e87155d`) and my worktrees lived in the session scratchpad, outside the repository. Each worktree had its own `CARGO_TARGET_DIR`.

## Verdict

**not valid.**

Review 2's finding is fixed as written. A ref under a good name whose commit holds another entity is refused by `fetch`, and `list` returns it as an `OtherEntity` stray. This holds in every folder, for every target type, and for a commit naming the right type with another number. It holds on the authority, after a push by a clone, and when the ref is stored by hand. Every board of every clone reads, and the clone that pushed the ref can still fetch and push. The three new tests fail on `e87155d` and pass now. No assertion was weakened, and only `read.rs` changed.

But checklist line 3 is still false, for a nearby kind of symbolic ref. Take a symbolic ref under `fixes/` that points at a ref which is **not an entity**: a counter (`refs/minifactory/counters/fixes`) or a code branch. That ref is as easy to make as the ones review 2 tried, and git sends it the same way. The commit names no entity, so `fetch` stores it as "tampered", and then every board of the clone fails, including MIS-0002, which has no fix item. The clone that pushed it cannot fetch again either. That is blocking finding 1.

## Blocking findings

1. **A symbolic ref under `fixes/` to a counter or to a code branch still stops every board in every clone it reaches. The clone that pushed it can no longer fetch.**
   - Where:
     - `crates/minifactory-store/src/read.rs:190-194`: `holds_other_entity` returns `false` when the commit has no `event.json` or `state.json`.
     - `read.rs:416-418`: `read_board` then reads that ref, as one of `list::<FixId>().ids`.
     - `transport.rs:208`: `head_of` refuses the pushing clone's own local symbolic ref, so its `fetch` stops.
   - Measured, with my breaker. The setup is MIS-0001 with MIL-0001, MIL-0002 and FIX-0001; MIS-0002 with MIL-0003 and no fix item; DEC-0001; DRV-0001. Each case starts from a fresh authority and fresh clones.

     | Symbolic ref | On the authority, B fetches, then A fetches | Held by A, A pushes, A fetches, B fetches | Stored by A by hand, A pushes, B fetches |
     | --- | --- | --- | --- |
     | `fixes/FIX-0006 -> counters/fixes` | `fetch` returns Ok with `tampered: has no event.json` and board flags on MIS-0001 and MIS-0002. Then `read_board` of **MIS-0001 and MIS-0002 fails** in B and in A: `Corrupt { fixes/FIX-0006: <oid> has no event.json }` | A's `fetch` fails with `Corrupt { fixes/FIX-0006: is a symbolic ref }`, and so does every later `fetch` of A. B: same as the column on the left. | A pushes it without complaint. B's `fetch` stores it, reports it as tampered and flags both boards, as in the first column |
     | `fixes/FIX-0006 -> refs/heads/codebranch` | same | same | same |

     I got the same results on `e87155d`, so neither round reached this case. A direct ref under `fixes/` to an empty commit gives the same failure (review 2 already listed it). So does FIX-0001 itself, tampered so that its `state.json` does not parse: `missing field item`, and both boards fail.
   - Why it blocks: checklist line 3 says "a symbolic ref ... do[es] not stop any board from reading, and [is] reported". This is a symbolic ref. It is reported, but it stops every board. `fix-round-2.md` says the clone that pushed such a ref "can fetch again". That is true only when the target is an entity.
   - I do not read this as the fixer ignoring review 2. Review 2 asked that "a state that names no entity at all stays 'tampered'", and the fix does exactly that. Milestone 4 allows storing the ref and reporting it. What breaks line 3 is that `read_board` reads every fix ref of the repository, so one fix ref that cannot be read stops every board.
   - What the fixer must change:
     - **Tests first, in `names.rs`.** Use the pattern of the three tests of round 2, with `fixes/FIX-000N` as a symbolic ref to `refs/minifactory/counters/fixes` and to a branch outside `refs/minifactory/`. Cover three cases: on the authority, pushed by a clone, and stored by hand as a direct ref. Assert that every board reads in every clone, that the ref is reported (in `refused`, `tampered` or the listing's strays), and that the pushing clone can still `fetch` and `push`. Each new test must fail on `ea80681`.
     - **Then the code.**
       - A fix ref whose commit cannot be read as a fix item must not stop the boards of the other missions. That covers a commit with no `event.json` or `state.json`, and a `state.json` that names no entity.
       - One way is for `list` to return such a ref among its strays, with a reason of its own. `read_board` would then not read it, and `fetch` could still store it and report it as tampered, as milestone 4 asks.
       - Such a ref names no mission, so no board can claim it. Say in the round report what the board of its own mission shows.
       - `fetch` must not stop on a local symbolic ref that it cannot classify (`transport.rs:208`). It should report that ref and go on with the others.
     - Keep every existing assertion.

## Re-running review 2's cases

The harness reads every board after each step. For each case that means: `list` of each of the five types, `read_board` of MIS-0001 and MIS-0002, `read` of DEC-0001 and DRV-0001, each compared with a clean repository holding the same entities. After each case, A writes a new decision, pushes it, and B fetches it.

| Family | Cases | Result on `ea80681` |
| --- | --- | --- |
| Symbolic ref, every folder to every folder (`fixes/FIX-0006`, `milestones/MIL-0009`, `missions/MIS-0009`, `decisions/DEC-0009`, `drives/DRV-0009`, each pointing at a mission, a milestone, a fix item, a decision and a drive, the same folder included) | 25 × 3 modes | **All contained.** On the authority and after a push, each `fetch` of A and of B refuses the ref as `OtherEntity` and creates nothing. Every board of every clone reads. A keeps its local symbolic ref as a `Symbolic` stray, and A can fetch and push afterwards. Stored by hand, the ref is a `Symbolic` stray locally and is refused by B after A's push. |
| The same 25 refs as direct refs, stored by hand | 25 | All contained. Each type's `list` returns the ref as an `OtherEntity` stray, every board reads, A can push, and B refuses the ref. |
| **My family**: a commit whose `state.json` names the right type with another number. I crafted it from X-0001 with the identifier renamed to X-0042, which was never allocated. I also tried a plain copy of X-0001's commit. Both were placed under X-0009 (FIX-0006 for fixes) in every folder. | 10 × 3 modes | All contained. `fetch` refuses the ref as `OtherEntity`, `list` returns it as a stray, and every board reads. A can fetch and push. |
| A tampered ref of the right entity, wrong state: the title of FIX-0001, DEC-0001 or MIL-0003 changed in a commit on top of its head | 3 × 3 modes | **Stored and reported**, as milestone 4 asks: `tampered` says `is created twice`. The board of the owning mission shows the edited title. The other boards and reads are as in the clean repository. Same on `e87155d`. |
| FIX-0001 tampered so that it names MIS-0002 | 3 modes | Stored and reported, and both boards fail, each with its own board error. The item moved between the two boards, so this is the expected harm. |
| Symbolic ref to a counter or a code branch, under `milestones/`, `missions/`, `decisions/` and `drives/` | 4 × 3 targets × 3 modes | Stored and reported as tampered. No board fails, but the bad name is **listed as an entity** (for example `list::<MissionId>` returns MIS-0009, which `fetch` also flags in `boards`). The pushing clone cannot fetch again, as in finding 1. Same on `e87155d`. |

## Other ways a ref under a good name stops a read

- **A ref at a blob, a tree or an annotated tag** under `fixes/`, `missions/` or `decisions/`. This is a change in behaviour from this round.
  - On the authority: every clone's `fetch` fails with `Git { cannot read a commit }` before it stores anything. That was already true on `e87155d`, and review 2 reported it.
  - Stored by hand, or held by the clone that pushed it: on `ea80681`, **`list` of that type fails** with the same `Git` error. That means `list::<MissionId>` or `list::<DecisionId>` fail, not just a board. On `e87155d`, those listings returned the bad name and did not fail. The cause is that `list` now calls `holds_other_entity`, and that function passes on any error that is not about content (`read.rs:193`).
  - Under `fixes/`, every board fails on both commits.
  - I do not make this blocking. The ref cannot arrive through `fetch`, and `read_board` of a known mission still reads. But it is a new way for one ref to stop a listing, and the change asked for in finding 1 should treat it in the same way.
- **`counters/fixes -> fixes/FIX-0001`** (a symbolic counter): B stores it and reports `has no last`, and every board reads. No board is involved, so this is out of this mission's line 3.

## The fix commits, and what else changed

`e87155d..ea80681` holds three commits, and `fix-round-2.md` names all three.

| Commit | What | Judgement |
| --- | --- | --- |
| `cd95c01` | Tests: three tests in `names.rs` and their helpers, 223 added lines, no line changed | Tests come before the code. The commit compiles on its own: in a worktree at `cd95c01` with its own target, the three new tests fail and the other five `names::` tests pass. |
| `a3bd056` | Code, `read.rs` only: `identity`, `holds_other_entity` by identity, the `OtherEntity` stray in `list`, and `read_board` taking its fix items from `list` | Touches no test file |
| `ea80681` | `fix-round-2.md` | |

**Findings 2 to 10 of review 1 were not touched.** `git diff e87155d..ea80681` changes nothing in `lock.rs`, `group.rs`, `allocate.rs`, `write.rs`, `error.rs`, `transport.rs`, `layout.rs`, `stored.rs`, `lib.rs` or the model crate. `fetch`, `report` (findings 2 and 8) and `push` are as they were.

Behaviour that changed beyond the finding, all in `read.rs`:

- **`list` now reads the commit of every ref it lists**, of every type, not only fix items. This is what produces the `Git` error described above.
- **The claim about cost is not accurate.** `fix-round-2.md` says round 1's second read of every fix ref "is gone", which would undo the extra cost review 2 noted against finding 7. In fact `read_board` still reads each fix commit twice: once in `list` (`read.rs:365`) and once in `read` (`read.rs:417`). And every `list` of the other types now reads each commit once. This is not blocking.

## New tests on the old code

The worktree was at `e87155d`, with its own `CARGO_TARGET_DIR`. I added only `names.rs` from `ea80681`, and it compiled unchanged. `cargo test -p minifactory-store --test store names::` gave:

| Test | On `e87155d` |
| --- | --- |
| `refs_holding_another_kind_of_entity_on_the_authority_do_not_stop_a_board_from_reading` | **fails**, `names.rs:344`, the first board read: `Corrupt { fixes/FIX-0006: state.json does not parse: unknown variant running ... }` |
| `refs_holding_another_kind_of_entity_pushed_by_a_clone_do_not_stop_a_board_from_reading` | **fails**, `names.rs:417`, the pushing clone's own `fetch`: `Corrupt { decisions/DEC-0009: is a symbolic ref }` |
| `refs_holding_another_kind_of_entity_stored_by_hand_do_not_stop_a_board_from_reading` | **fails**, `names.rs:442`, the first board read, with the same `FIX-0006` error |
| the five earlier `names::` tests | pass |

This matches `fix-round-2.md`. Two of the tests fail on the board read itself, which is the defect. The third fails on the pushing clone's fetch, which is the side effect review 2 reported.

## Changed tests

- `names.rs` only adds lines, all after line 264: one constant (`ACROSS`), three helpers and three tests. No existing line changed.
- The assertions are strong:
  - `assert_every_board_reads` compares the whole `BoardRead` of both boards with the writer's, and the decision's snapshot.
  - `assert_across_kept_out` checks that each ref is in `refused` as `OtherEntity`, that no such local ref exists, and that `tampered` is empty.
  - The stored-by-hand test checks the full `Listing` of all five types.
- One gap: there is no drive entity in the setup, so a ref pointing *at* a drive is not tested. My breaker covered that case, and it is contained.
- **No assertion was weakened.**

## Commands, on `ea80681`

Toolchain 1.93.0 (pinned), git 2.43.0, 4 CPUs. The global git config has `push.negotiate=true`. My breaker ran at the same time as parts of these commands.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. Model: 141 passed. Store integration binary: 67 passed in 89.8 s. Store doc tests: 1 + 2 `compile_fail` passed. CLI: 0. Nothing failed or was ignored. Wall time 1 min 49 s. |
| `cargo test -p minifactory-store`, run 1 | 67 passed in 94.2 s, doc tests 1 + 2. Wall time 1 min 35 s. |
| `cargo test -p minifactory-store`, run 2 | 67 passed in 82.3 s, doc tests 1 + 2. Wall time 1 min 23 s. |

## Notebook candidates

- Deciding "another entity" by identity closes the case of refs that point at entities. But a symbolic ref can point at anything a repository holds: a counter, a branch, a tag. When a reader cannot tell what a ref holds, the containment has to be by "cannot be read as mine", not by "is someone else's". (`crates/minifactory-store/src/read.rs:183-195`, `ea80681`)
- `read_board` reads every fix ref of the repository. As long as it does, any fix ref the store cannot read stops every board. An index from a mission to its fix items, or a stray reason for unreadable refs, would remove the whole class. (`read.rs:416`, `ea80681`)
- A check that reads content inside `list` turns `Git` errors (a ref at a blob, a tree or a tag) into a failure of the whole listing. Errors that come from what a ref points at should be contained like content errors. (`read.rs:190-194`, `ea80681`)
- When a fix round report states a cost or a capability ("the second read is gone", "can fetch again"), it should be checked against the code and against the targets that were not tested. Here both claims hold only in part. (review method)
- A symbolic ref pushed by a clone lands on the authority as a direct ref, and `push` sends it without a check. Every other clone then has to refuse it on every fetch. A check in `push` would stop it at the source. (`transport.rs`, `push`, out of this round's scope)
