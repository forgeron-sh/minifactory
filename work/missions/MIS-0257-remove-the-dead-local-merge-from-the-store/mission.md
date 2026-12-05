+++
id = "MIS-0257"
title = "Store: remove the dead local merge (`prepare_merge`, `move_base`, `remove_merge_worktree`) and its tests, listed under \"Tests removed\""
status = "draft"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0109", "DEC-0110"]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0158-review-after-checks/report.md",
  "work/missions/MIS-0250-check-mission-accepts-tests-removed-in-the-report/report.md",
  "crates/minifactory-store/src/merge.rs",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/src/worktree.rs",
]
touches = [
  "crates/minifactory-store/src/merge.rs",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/src/worktree.rs",
  "crates/minifactory-store/tests/store/main.rs",
  "crates/minifactory-store/tests/store/merge.rs",
  "crates/minifactory-store/tests/store/worktree.rs",
  "crates/minifactory-cli/src/state.rs",
]
drives = []
+++

## Objective

MIS-0158 left the store's local merge in place: a done mission is now merged by the server, so nothing outside the store's own tests calls `Store::prepare_merge`, `Store::move_base` or `Store::remove_merge_worktree`. After this mission they are gone with the types they return (`Prepared`, `PreparedMerge`), their tests, and any function or export that only they used. The code the store still needs (the mission worktree) is untouched.

## Scope

**Out of scope.**
- The mission worktree functions (`add_mission_worktree`, `remove_mission_worktree`) and their tests, unless a function there is left unused by the removal and only then.
- Any change to the server's merge or to the model's merge rules.

**Accepted risks.**
- The removed tests go with the behaviour they test; each is listed in the report under "Tests removed", with the reason.

**Review focus.**
- A function kept alive only by a removed one, left behind: milestone 1.
- A test removed that was not about the local merge, and a removed test missing from the report's section: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The local merge goes.** Remove `crates/minifactory-store/tests/store/merge.rs` and its `mod merge;` line, then `merge.rs` with its `mod merge;` and `pub use merge::{Prepared, PreparedMerge}` in `lib.rs`. Then search the workspace for what is left unused (`branch_merged`, `committed_text`, `is_tracked`, the `NAMED` constant, `Removal`, and any helper in `common.rs` of the store tests), and remove each one that no remaining code or test calls; keep and say why for each one that is still called. The report's "Tests removed" section lists every removed test function by name with the reason "the local merge it tests was removed, the server merges".

## Checklist

- [ ] `prepare_merge`, `move_base`, `remove_merge_worktree`, `Prepared` and `PreparedMerge` no longer exist, shown by `grep -rn` over `crates/` finding none.
- [ ] No function, constant or export of the store is left without a caller because of the removal, shown by `cargo clippy -p minifactory-store --all-targets -- -D warnings` passing without any `#[expect]` added.
- [ ] Every removed test is named in the report under "Tests removed" with its reason, and `minifactory check mission MIS-0257` passes.
- [ ] `cargo fmt`, `cargo test -p minifactory-store` and the workspace build pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0158 and MIS-0250 are merged.
- Name the branch `claude/mis-0257-...` so CI runs `check mission`.
- Delete, do not comment out. If the worktree tests share a helper with the merge tests, keep the helper and move nothing else.
