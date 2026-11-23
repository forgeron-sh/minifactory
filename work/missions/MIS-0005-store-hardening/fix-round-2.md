# MIS-0005 fix round 2

I am the coder of MIS-0005, working the blocking finding of review 2 at `e87155d` (`review-2.md` on `claude/mis-0005-review-2`) on `claude/mis-0005-store-hardening`. Findings 2 to 10 of review 1 and the non-blocking findings of review 2 are not touched. The tests commit comes first, then the code commit, then this report.

## What was wrong

Round 1 decided "another entity" by parsing the commit's `state.json` as the folder's own type, then comparing identifiers. A ref under `fixes/` that holds a mission's, a milestone's or a decision's commit does not parse as a fix item, so the check took it for the fix item's own ref, tampered.

`fetch` stored such a ref, and `read_board` read it. Every board of the clone then failed, even that of a mission with no fix item. A symbolic ref across folders (`fixes/FIX-0006 -> missions/MIS-0001`) is as easy to make as one inside a folder, and git sends it the same way. The clone that held such a ref could not even fetch any more, because `fetch` reached its local symbolic ref and stopped.

## What changed

All of it is in `crates/minifactory-store/src/read.rs`.

**Identity, whatever the type.** A new function, `identity`, reads the entity a `state.json` is the snapshot of by trying each stored type in turn: mission, milestone, fix item, decision, drive. Each type's identifier refuses another type's prefix, so at most one type reads a snapshot. `holds_other_entity` now says a ref holds another entity when that identity exists and is not the ref's own, in every folder. A `state.json` that names no entity, or a commit without one, is still the ref's own entity tampered. Such a ref is stored by `fetch` and reported by `verify`, as milestone 4 asks. The same goes for the right entity with a wrong state.

**Three places use it:**

- **`fetch`** refuses such a ref in every folder and reports it in `Fetched::refused` as `OtherEntity`. The check runs before `fetch` looks at the local ref. So a clone that holds a symbolic ref across folders, and pushed it, can fetch again.
- **`list`** returns such a ref among its strays, as `OtherEntity`, instead of listing it as an entity. That is the containment the brief asks for: refused by `fetch`, skipped by `read_board`, and returned among the strays. It also removes the phantom missions and decisions review 2 saw in listings.
- **`read_board`** takes its fix items from `list`, so it skips them with no check of its own. Round 1's second read of every fix ref is gone, which also undoes the extra cost review 2 noted against finding 7.

`list` now reads the `state.json` of each ref it lists. In round 1 I had kept it to names, for cost. The brief now asks for these refs among the strays, and a listing that names a phantom entity is the larger harm.

## Tests, and how they fail on `e87155d`

There are three new tests in `crates/minifactory-store/tests/store/names.rs`. They use seven refs, each a good name pointing at an entity of another type, covering every folder:

- `fixes/` to a mission, to a decision and to a milestone;
- `milestones/` to a fix item;
- `missions/` to a milestone;
- `decisions/` to a mission;
- `drives/` to a decision.

The setup has two boards, one of them (MIS-0002) without any fix item, and a decision.

- `refs_holding_another_kind_of_entity_on_the_authority_do_not_stop_a_board_from_reading`: the refs are symbolic on the authority. After `fetch`, both boards and the decision read in the fetching clone as they do in the writer. Each ref is in `refused` as `OtherEntity`, none was created, and nothing is reported as tampered.
- `refs_holding_another_kind_of_entity_pushed_by_a_clone_do_not_stop_a_board_from_reading`: a clone holds the same symbolic refs. It still reads, pushes and fetches. A second clone then fetches, with the same assertions there.
- `refs_holding_another_kind_of_entity_stored_by_hand_do_not_stop_a_board_from_reading`: the refs are written as direct refs by hand. Both boards read as in a clean repository, and each type's listing holds its real entities with these refs among its strays as `OtherEntity`.

I checked them on `e87155d` in a git worktree outside the repository, with its own `CARGO_TARGET_DIR`, adding only the new `names.rs`. All three fail:

- on the authority: at the first board read, `Corrupt { fixes/FIX-0006: state.json does not parse: unknown variant running ... }`;
- pushed by a clone: at the pushing clone's own `fetch`, `Corrupt { decisions/DEC-0009: is a symbolic ref }`;
- stored by hand: at the first board read, the same `FIX-0006` error.

The seven earlier tests of `names.rs` pass there. No existing test or assertion changed. I ran `cargo fmt` before the tests commit, and the code commit touches only `read.rs`.

## What I decided

- **Identity by trying the five types rather than reading an identifier field.** The snapshots keep their identifier in different places (`mission.id`, `milestone.id`, `item.id`, `id`), and each typed parse checks the prefix. Trying the types reuses the model's own formats and cannot mistake one kind for another.
- **A plan that lists a milestone whose ref holds another entity still fails that one board.** The board cannot be read correctly, and `fetch` now keeps such a ref out. This is as in round 1.
- **Out of scope, as the brief says.** Review 2 also found that a ref on the authority pointing at a tree or a blob makes every fetch fail. It found too that a commit with no `state.json` under `fixes/` is stored as tampered, then stops every board. I did not change either: the first is not a ref holding another entity, and the second is the "names no entity" case the brief keeps as tampered. `push` is unchanged.

## Commands

- `cargo fmt --all -- --check`: no output.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: model 141 passed; store 67 passed (64 before this round plus 3); store doc tests 1 + 2 passed; nothing failed or ignored.
- `cargo test -p minifactory-store --test store`, twice more in a row: 67 passed each time, in 96 s and 106 s.
