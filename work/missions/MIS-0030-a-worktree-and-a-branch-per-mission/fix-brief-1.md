# Fix brief 1: MIS-0030

Mission MIS-0030, reviewed commit `86cb763`, round 1 of 3.

Items, in working order: 1.1 (only one).

Everything not listed here is a note in the notebook and is not to be touched in this round.
Keep every existing assertion.

### Item 1.1: Restore the mission's own drive in the worktree, and check it on remove

- **Blocks because:** DEC-0022, a decision the mission lists as decided: "The mission's drives are restored there, so DEC-0020's saves work unchanged." The Objective says the same: "with the mission's drives restored in that worktree". The mission's own drive (`mission.drive`, created with every mission by `mission new`) is a drive `run` watches (`run.rs`, `watch`), so DEC-0020's saves do not work unchanged for it in the worktree.
- **Evidence:** at `86cb763`, in a scratch repo: `mission new`, `mission ready`, `drive restore DRV-0001`, write `milestones/MIL-0001/a.md`, `drive save DRV-0001` (saved, 1 file). Then `minifactory worktree MIS-0001`. In the worktree: `.minifactory/drives` does not exist, `drive status DRV-0001` fails with "the folder of DRV-0001 ... does not exist". After a session writes `milestones/MIL-0001/b.md` there, `drive save DRV-0001` fails with "refs/minifactory/drive-content/DRV-0001 moved since the folder was restored at nothing ... nothing was saved", and `drive restore` is then refused because of the unsaved file. The earlier session's files are not present either.
- **Actor:** the orchestrator or a human runs `worktree <MIS-ID>` before `run <MIS-ID> reviewer|fixer|coder` in the worktree. Every mission made by `mission new` has its own drive, so this is normal use.
- **Expected:** after an add, every drive of the mission, its own `mission.drive` first and then each of `mission.drives` (once each, in that order), is handled by the same rules (restored when its folder is absent, left alone when present, skipped with one warning when cleaned, missing or unreadable). `--remove` applies its unsaved-changes check to the same set, so unsaved files in the mission's own drive folder refuse the removal, naming the drive and `minifactory drive save`. `--json` lists the own drive among the drives restored.
- **Scope:** `crates/minifactory-cli/src/worktree.rs`, `crates/minifactory-cli/tests/cli/worktree.rs`.
- **Proof of done:** tests written first in `tests/cli/worktree.rs`, failing at `86cb763`, using a mission created with `mission new` (so it has its own drive):
  - an add restores the own drive: the saved file is present in the worktree's `.minifactory/drives/<DRV-ID>`;
  - a second add leaves an unsaved file in that folder in place;
  - a cleaned own drive gets one warning naming it;
  - `--remove` is refused with an unsaved file in the own drive's folder, naming the drive and `minifactory drive save`; it succeeds once saved;
  - a mission whose own drive is also listed in `drives` is restored once;
  - `--json` of an add includes the own drive.
  Commands: `cargo test -p minifactory-cli --test cli worktree`, then fmt, clippy `-D warnings` and `cargo test --workspace`.
- **Non-goals:** sharing the folder and marker logic with `drive restore` (see the notebook candidate on `drive.rs`).
- **Depends on:** none.
