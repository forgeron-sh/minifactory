# MIS-0005 fix round 1

I am the coder of MIS-0005, working the one blocking finding of the review at `60a9e39` (finding 1 of `review.md` on `claude/mis-0005-review`). I worked on `claude/mis-0005-store-hardening`. Findings 2 to 10 are not touched. The tests commit is `b024c6c` and the code commit follows it.

## What was wrong

A symbolic ref under a name the layout produces, such as `fixes/FIX-0005 -> FIX-0001`, does no harm in the clone that holds it, because `list` skips it. But git sends a symbolic ref as a direct one, through `fetch` from the authority, or through `push` from a clone and then `fetch` by another. It therefore arrives elsewhere under a good name holding another entity's commit. `read_board` reads every fix ref, so in that clone it stopped on `FIX-0005 holds the state of FIX-0001`, for every mission. My milestone 2 test put the symbolic ref in the repository but not on the authority, so it missed this.

## What changed

**`fetch` keeps the damage out.** For a remote ref whose name the layout gives an entity, `fetch` reads the remote commit's `state.json`. If the snapshot parses and names another entity, `fetch` does not create or move the local ref. It reports the ref in `Fetched::refused` with a new reason, `StrayReason::OtherEntity`. This runs before the forward or diverged decision, so it also covers a local ref that such a commit would have moved.

**`read_board` contains damage already stored.** A fix ref whose commit holds another fix item is skipped, so a ref stored by an older store or by another hand stops no board either.

Both use one check, `Store::holds_other_entity`. A `state.json` that does not parse, or a commit without one, is not counted as another entity. Such a ref is the entity's own ref, tampered, so it is still stored and reported as tampered, as milestone 4 asks. The same applies to a ref of the right entity whose state is wrong.

## Tests, and how they fail on the old code

There are three new tests in `crates/minifactory-store/tests/store/names.rs`:

- `symbolic_refs_on_the_authority_do_not_stop_a_board_from_reading_after_fetch`: a symbolic `fixes/FIX-0005 -> FIX-0001` and a symbolic `milestones/MIL-0009 -> MIL-0001` on the authority. After `fetch`, the second clone's board reads, its fix listing is clean, and both refs are in `refused` as `OtherEntity` and were not created.
- `a_symbolic_ref_pushed_by_a_clone_does_not_stop_a_board_from_reading_in_another`: one clone holds a local symbolic fix ref, still reads its own board, and pushes. A second clone fetches, with the same assertions there.
- `a_fix_ref_holding_another_items_commit_does_not_stop_a_board_from_reading`: a fix ref holding another item's commit, written locally by hand. The board still reads.

I checked them on `60a9e39` in a git worktree outside the repository, with its own `CARGO_TARGET_DIR`. I added only the new `names.rs` and the `OtherEntity` variant. All three fail, each at its first board read, with `Corrupt { reference: "refs/minifactory/fixes/FIX-0005", reason: "<commit> holds the state of FIX-0001" }`. The four milestone 2 tests that were already there pass. The board assertions come before the report assertions in the helper, so the old code fails on the board itself, the defect the review found, and not only on the missing report.

No existing test or assertion changed. I ran `cargo fmt` before the tests commit, so the code commit touches no test file.

## What I decided

- **Both containments.** I did both, as the review prefers. The `fetch` refusal keeps the ref out, and the `read_board` skip contains a ref already stored.
- **`list` stays a listing of names.** Making `list` report these refs among its strays would mean reading the commit of every ref of a type on every listing. `read_board` already reads each fix ref, so the skip costs it nothing more. `fetch`'s report is where such a ref is named. A local one written by hand is still listed by `list` under its good name, and `read` refuses it as before.
- **A milestone ref in the plan.** A milestone ref holding another milestone, when the plan lists it, still makes that one board fail. The plan names a milestone that this ref does not truly hold, so the board cannot be read correctly, and refusing it is right. `fetch` now keeps such a ref from arriving in the first place.
- **`push` is unchanged.** It still sends every ref under `refs/minifactory/`, a local symbolic ref included, as a direct ref. The receiving clones refuse it at `fetch`. Changing `push` to send only direct refs the layout names is review finding 4, left to the CLI mission.

## Commands

- `cargo fmt --all -- --check`: no output.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: model 141 passed; store 64 passed (61 before this round plus 3); store doc tests 1 + 2 passed; nothing failed or ignored.
- `cargo test -p minifactory-store --test store`, twice more in a row: 64 passed each time, in 88 s and 91 s.
