# Report: MIS-0070

Three of the four defects are fixed and tested. NB-0221 (the title printed twice) could not be reproduced, so nothing was changed for it and its test only guards.

## What was done

**NB-0218, untracked files and the merge.** `move_base` now refuses the base worktree only for tracked changes (staged or not) and for untracked files the merge would overwrite. Those are the files at a path the merge writes, an untracked file standing where the merge needs a folder, and an untracked file inside a folder where the merge writes a file. The refusal names these files and no other. `git ls-files --others` lists untracked files one by one, so a collapsed `dir/` never hides a collision. Store tests (`crates/minifactory-store/tests/store/merge.rs`):
- an untracked file elsewhere does not stop the move, and stays;
- an untracked file at a path the branch adds is refused and named;
- the two nesting cases are refused;
- a tracked change, staged or not, is refused and the untracked file beside it is not named.

CLI tests (`tests/cli/merge.rs`): the demo case, two plan files at the root, merges with exit 0 and the files stay; an untracked `work.txt` is refused.

**NB-0220, the worktree after a merge.** `remove_mission_worktree` ignores untracked files once the mission branch is merged into the main worktree's branch, and removes with `--force` only then. Tracked changes still keep the worktree. "Merged" means the branch has no commit the base lacks and is not at the base's tip. Merges are never fast-forwards, so a merged branch is always behind the base. A fresh worktree, still at the base's tip, with a draft in it is therefore not treated as merged (store test `a_fresh_worktree_at_the_bases_tip_with_a_draft_is_kept`). The base is read in the main worktree, since the store may be opened inside the mission's own worktree. Store tests for the untracked, tracked, staged and unmerged cases; CLI tests: a `Cargo.lock` gives no warning and the worktree goes; a tracked change gives one warning, which names the changed file and not the lock.

**NB-0219, the held refusal.** `held_why` and `held_fix` in `run.rs` serve `run --launch` (`fits`) and the loop of `run` and `orchestrate` (`next_step`). Human form: `MIS-0001 is held: <reason>`, then `→ minifactory mission release MIS-0001, then minifactory run MIS-0001`. Plain and JSON: `MIS-0001 held: <reason>` and `fix: …`. Nothing changes in how a hold is left (DEC-0025). Tests in `tests/cli/run_missions.rs`: the three forms for `run`, `run --step` and `run --launch coder`, checking that no session starts and the hold stays.

**NB-0221, the title once.** Not reproduced. The title line exists only in the live screen. Through a terminal made by `script` (`TERM=xterm`, 100 columns), `run MIS-0001 MIS-0002` leaves one title line per mission after the erases, including when MIS-0001 is merged alone first. The plain and human forms without a terminal print no title at all. I have no cause, so no code was changed for it. `carrying_two_missions_prints_each_title_line_once` follows the screen's erase sequences and counts each title row (one for each mission). The plain half runs everywhere. The terminal half is skipped, with a message, when `script` is missing. It passes on the old code too, so it does not guard a fix yet. A cause that needs something the fake agent does not produce is likely: text printed between two drawings (a real agent's, a check's, a warning) would make the erase leave rows behind. The human has the real terminal where it happened and should say what was on screen.

**Guide.** `docs/getting-started.md`: one sentence in the cycle (plan files may stay untracked), and the held refusal with its two commands under "When it stops".

## Rulings

- The two commands of the held refusal are one `fix` string, `…release MIS-0001, then minifactory run MIS-0001`. A failure carries one fix, and `failure.rs`, `ui.rs` and `output.rs` are outside the touches. If a separate `→` line for each is wanted, it needs a change in those files.
- In the plain form `held` comes right after the identifier, so the plain wording differs from the human `is held`. The text is chosen from the reader's form when the refusal is made.
- Merged means "behind the base", as above, so a fresh worktree is never dropped by this rule.

## Outside the mission

- Two existing unit tests had to change their expectation, since they assert the old held wording: `crates/minifactory-cli/src/run/tests.rs` (`a_held_mission_is_refused_to_every_role…`) and `crates/minifactory-cli/src/orchestrate/tests.rs` (`a_held_mission_stops_with_its_reason_and_the_release`). Both files are outside `touches` and `run/tests.rs` is also where MIS-0069 works. The edits are limited to those two tests.
- Two existing tests changed an assertion because the rule changed: store `a_worktree_with_an_untracked_file_is_refused_and_untouched` became `an_untracked_file_elsewhere_does_not_stop_the_move_and_stays`, and CLI `a_dirty_base_worktree_with_an_untracked_file_is_refused_and_untouched` now uses a file at a path the merge writes.
- The store's tests and code are in one commit, not a tests commit then a code commit.

## Evidence

On the final commit: `cargo fmt --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` green: cli unit 433, cli integration 640 (1 ignored, as before), store 303, model 304, others 3. No test writes large output to the runner's stdout or stderr: the terminal run goes through `script` and is read from a pipe.

Old-code run (commit b440b52 with the new test files, own build directory): 5 store tests fail (`an_untracked_file_elsewhere_does_not_stop_the_move_and_stays`, `a_tracked_change_with_an_untracked_file_elsewhere_…`, `an_untracked_file_under_a_path_…`, the two merged-worktree ones), and 6 CLI tests fail (the demo case, the generated file, the tracked change with its warning, and the three held forms). `carrying_two_missions_prints_each_title_line_once` passes there too (NB-0221, not reproduced).

## Notebook candidates

- The live screen draws in place by counting rows. Any line another writer prints between two drawings leaves rows on screen. A fix would draw below a fixed anchor or skip the screen when stdout is shared.
