# MIS-0005 review 2, after fix round 1

Reviewer: a fresh agent, under DEC-0002. Commit reviewed: `e87155d8a4d9d79f1ca94cfeffc21fbc1dc80554`, the head of `claude/mis-0005-store-hardening`. The previous review is `review.md` on `claude/mis-0005-review`, at `60a9e39`. Its finding 1 and its section "What the fixer must change" are my standard. I did not edit code or tests. My scratch crate (`breaker`, built twice: once against `e87155d`, once against `60a9e39`) and my worktrees lived in the session scratchpad, outside the repository, and each worktree had its own `CARGO_TARGET_DIR`.

## Verdict

**not valid.**

The fix does what it set out to do for the case the first review described. A symbolic ref from one fix item to another, or from one milestone to another, is now kept out by `fetch` and skipped by `read_board`, in every clone, whether it sits on the authority or comes through a push. The three new tests fail on `60a9e39` and pass now. No existing assertion changed.

But the check decides "another entity" by parsing the commit as the folder's own type. A ref under `fixes/` that holds a **mission's**, a **milestone's** or a **decision's** commit does not parse as a fix item, so it counts as "not another entity". `fetch` stores it, and then **every board of the clone fails**, just as finding 1 did. A symbolic ref across folders (`fixes/FIX-0006 -> missions/MIS-0001`) is as easy to make as one inside a folder, and git sends it the same way. The standard was "no ref under a valid name that holds another entity's commit may stop a board from reading". This fix meets it for one kind of entity, the fix item's own, and not for the others. That is blocking finding 1 below.

## Blocking findings

1. **A ref under `fixes/` holding another kind of entity's commit still stops every board, in every clone it reaches.**
   - Where: `crates/minifactory-store/src/read.rs:192` (`serde_json::from_slice::<S>(&state).is_ok_and(|snapshot| snapshot.id() != id)`). The check is used by `fetch` at `transport.rs:200` and by `read_board` at `read.rs:404`.
   - What happens: `holds_other::<FixSnapshot>` cannot parse a mission's `state.json` as a fix item, so it returns `false`. That is the "tampered, own entity" branch. `fetch` creates the ref and lists it in `tampered`. `read_board` does not skip it, and `read::<FixSnapshot>` at `read.rs:408` fails with `Corrupt { "state.json does not parse ..." }`.
   - Measured, in my scratch crate. Setup: MIS-0001 with MIL-0001, MIL-0002 and FIX-0001; MIS-0002 with MIL-0003 and no fix item; DEC-0001. Each case starts from a fresh authority and clones. "Every board" means `read_board` of every mission in `list::<MissionId>`, plus `read` of every decision.

     | Symbolic ref | On the authority, clone B fetches | Held by clone A, pushed, clone B fetches | Stored by hand in A |
     | --- | --- | --- | --- |
     | `fixes/FIX-0006 -> missions/MIS-0001` | stored, `tampered`; MIS-0001 **and MIS-0002** fail in B, and in A after its own fetch | stored, `tampered`; MIS-0001 and MIS-0002 fail in B | MIS-0001 and MIS-0002 fail |
     | `fixes/FIX-0007 -> decisions/DEC-0001` | same, `missing field item` | same | same |
     | `fixes/FIX-0008 -> milestones/MIL-0001` | same | same | same |

     The result is identical on `60a9e39`, so the round did not reach these cases.
   - Why it blocks: this is checklist line 3 and finding 1 of review 1, through another path. MIS-0002 has no fix item at all, and its board still fails.
   - What the fixer must change:
     - Tests first, in `names.rs`. Use the same pattern as `symbolic_refs_on_the_authority_do_not_stop_a_board_from_reading_after_fetch` and `a_symbolic_ref_pushed_by_a_clone_...`, with `fixes/FIX-000N` pointing at `missions/MIS-0001`, at `milestones/MIL-0001` and at a decision. Assert that every board reads in the fetching clone and that each ref is in `refused`. Do the same in the stored-by-hand test. Each new test must fail on `e87155d`.
     - Then the code. "Another entity" must be decided by identity, not by whether the state parses as the folder's type. One way is to try each `Stored` type, or read the snapshot's identifier without the type. Then, if the snapshot names any entity other than the ref's, the ref is `OtherEntity`. A state that names no entity at all stays "tampered", as milestone 4 asks.
     - Keep every existing assertion.

## The fix commits, and what else changed

`60a9e39..e87155d` holds five commits:

| Commit | What | Judgement |
| --- | --- | --- |
| `06a6f95` | `run_git` passes `-c maintenance.auto=false -c gc.auto=0` (`transport.rs:93`) | **A behaviour change outside the fix round.** `fix-round-1.md` does not mention it. `report.md` ("After the pull request: CI on git 2.55") explains it as a CI fix. It is inside the mission's touches and I think it is right: a fetch no longer starts gc in a repository the store is writing. With a global `gc.auto = 1`, all 64 store tests passed once in 71 s. Non blocking, but a human should know that the round carries it. |
| `972de9f` | Test authority `Pair` sets `gc.auto 0`; `report.md` section added | Setup only. No assertion touched. |
| `b024c6c` | Tests: three in `names.rs`, plus the `StrayReason::OtherEntity` variant | Tests before code. It compiles on its own, and the three new tests fail there (in a worktree at `b024c6c`, with its own target). |
| `5fd1bda` | Code: `holds_other_entity`, the `fetch` refusal, the `read_board` skip | Touches no test file. |
| `e87155d` | `fix-round-1.md` | |

**Findings 2 to 10 of review 1 were not touched.** `lock.rs`, `group.rs`, `allocate.rs`, `write.rs` and `error.rs` are unchanged. `push` is unchanged. In `fetch`, the `Missing`-counted board report (finding 2) and `if let Ok(Some(mission)) = self.mission_of(id)` (finding 8) are as they were. One side effect on finding 7: `read_board` now reads the commit of every fix ref twice, once in `holds_other_entity` and once in `read`. That doubles the cost finding 7 measured.

## New tests on the old code

The worktree was at `60a9e39`, with its own `CARGO_TARGET_DIR`. I added only `names.rs` from `e87155d` and the `OtherEntity` variant (two lines in `read.rs`). `cargo test -p minifactory-store --test store names::` gave:

| Test | On `60a9e39` |
| --- | --- |
| `symbolic_refs_on_the_authority_do_not_stop_a_board_from_reading_after_fetch` | **fails**, `names.rs:176`, the first board read: `Corrupt { fixes/FIX-0005: ... holds the state of FIX-0001 }` |
| `a_symbolic_ref_pushed_by_a_clone_does_not_stop_a_board_from_reading_in_another` | **fails**, `names.rs:176`, same error |
| `a_fix_ref_holding_another_items_commit_does_not_stop_a_board_from_reading` | **fails**, `names.rs:265`, same error |
| `stray_refs_do_not_stop_a_board_from_reading_and_are_reported`, `fetch_creates_no_ref_the_layout_would_not_name_and_reports_it` | pass (existing) |

This matches `fix-round-1.md`. Each new test fails on the board read itself, which is the defect, and not only on the missing report.

## Changed tests

- `names.rs`: three tests and two helpers (`symbolic`, `assert_kept_out`) added. No existing line changed. `assert_kept_out` checks four things: that the fetching clone's board equals the pushing clone's; that `list::<FixId>` holds only FIX-0001; that each name is in `refused` as `OtherEntity`; and that no such local ref exists. These are strong assertions.
- `common.rs`: one setup line (`gc.auto 0` on the test authority). No assertion changed.
- **No assertion was weakened.**

## Commands, on `e87155d`

Toolchain 1.93.0 (pinned), git 2.43.0, 4 CPUs. The global git config has `push.negotiate=true`.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. Model 141 passed; store integration binary 64 passed in 64.3 s; store doc tests 1 + 2 `compile_fail` passed; CLI 0. Nothing failed or ignored. Wall 65 s. |
| `cargo test -p minifactory-store`, run 1 | 64 passed in 80.4 s, doc tests 1 + 2, wall 81 s. My breaker and the old worktree build ran at the same time. |
| `cargo test -p minifactory-store`, run 2 | 64 passed in 70.0 s, doc tests 1 + 2, wall 71 s |
| store tests with a global `gc.auto = 1` | 64 passed in 71.2 s |

## Re-verifying finding 1 of review 1, from my own crate

For each case: a fresh bare authority; clone A populated through the store and pushed; clone B fetches. Then A fetches too. Every board of each clone is read afterwards.

- **On the authority:** symbolic `fixes/FIX-0005 -> fixes/FIX-0001` and `milestones/MIL-0009 -> milestones/MIL-0001`.
  - B's fetch refuses both as `OtherEntity` and creates neither, and every board of B reads.
  - A's fetch does the same, and every board of A reads.
  - On `60a9e39`, both were stored, and MIS-0001 and MIS-0002 failed in both clones.
- **Pushed by a clone:** A holds both refs as local symbolic refs, and every board of A still reads. A pushes, and the authority holds them as direct refs (`for-each-ref` shows no `symref`).
  - B's fetch refuses both, and every board of B reads.
  - A's own fetch refuses them too, and every board of A reads. On `60a9e39` that same fetch failed outright with `Corrupt { "is a symbolic ref" }`.
- **Stored by hand:** a direct `fixes/FIX-0005` at FIX-0001's commit. Every board reads.

**Finding 1 as review 1 described it is fixed.**

## Beyond the finding: other folders

Same harness, one symbolic ref per case. "Fetch" means B's fetch from the authority, and the push path gave the same results.

| Ref | Fetch | Boards and reads afterwards | Stored by hand |
| --- | --- | --- | --- |
| `milestones/MIL-0009 -> MIL-0001` | refused `OtherEntity` | all read | all read (not in any plan) |
| `missions/MIS-0009 -> MIS-0001` | refused `OtherEntity` | all read | only `read_board(MIS-0009)` fails, on its own name |
| `decisions/DEC-0009 -> DEC-0001` | refused `OtherEntity` | all read | only `read(DEC-0009)` fails |
| `fixes/* -> missions/, milestones/, decisions/` | **stored**, `tampered` | **every board fails** | **every board fails** (blocking finding 1) |
| `milestones/MIL-0008 -> fixes/FIX-0001` | stored, `tampered` | all read (not in any plan) | all read |
| `missions/MIS-0008 -> milestones/MIL-0001`, `missions/MIS-0007 -> fixes/FIX-0001` | stored, `tampered`, and flagged in `boards` | `list` now names MIS-0008 or MIS-0007 as a mission whose board fails. The others read. | same |
| `decisions/DEC-0008 -> missions/MIS-0001`, `decisions/DEC-0007 -> fixes/FIX-0001` | stored, `tampered` | `read` of that decision fails. The others read. | same |

So within one folder, the fix covers missions, milestones and decisions, and the stored damage is limited to the read of the bad name. Across folders, `fetch` stores the ref everywhere. Under `fixes/` that breaks every board. Under `missions/` and `decisions/` it puts a phantom entity into `list`. The code change that blocking finding 1 asks for closes all of these.

Two more observations, both non blocking:

- **Clone A cannot fetch while it holds a cross-folder symbolic ref.** After pushing a symbolic ref across folders, A's own fetch fails outright: `head_of` at `transport.rs:208` returns `Corrupt { "is a symbolic ref" }`, so A cannot sync until a human removes the ref. Same-folder refs no longer reach that line. On `60a9e39` it was true of every symbolic ref, so this round narrowed it. Closing finding 1 closes it.
- **A ref on the authority that points at a tree or a blob makes every fetch fail.** `fixes/FIX-0005` at a tree or at a blob: B's fetch fails with `Git { "cannot read a commit" }`. Now it fails before storing the ref, so B's boards still read. On `60a9e39` it stored the ref first, and then every board of B failed with the same error. So this round improved it, but one bad object on the authority still stops every clone's fetch. A commit with an empty tree is stored and flagged, and then every board fails (`has no event.json`). That is milestone 4's "tampered, stored and reported", but under `fixes/` it has the harm of finding 1. See the notebook.

## Notebook candidates

- Deciding "is this ref another entity's" by parsing it as the folder's own type misses every other type: a parse failure looks like "own entity, tampered". Decide by the identifier the content names, whatever its type. (`crates/minifactory-store/src/read.rs:192`, `e87155d`)
- When a check guards against refs that hold another entity, test it across folders as well as within one. A symbolic ref can point anywhere under `refs/minifactory/`. (review method)
- `read_board` reads every fix ref of the repository, so under `fixes/`, any ref the store cannot read (another kind's commit, an empty commit, a tree) stops every board, not just one. Skipping only the refs that one check recognises leaves the others. Containing every unreadable fix ref, and reporting it, would remove the whole class. (`crates/minifactory-store/src/read.rs:401-412`, `e87155d`)
- A fix round can carry commits made for another reason, such as the CI fix `06a6f95` here. The fixer's round report should list every commit since the reviewed one, not only the ones for the findings. (review method)
