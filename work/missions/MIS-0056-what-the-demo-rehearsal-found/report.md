# MIS-0056 report

All five milestones are done, each as a tests commit followed by a code commit. Final checks on the last code commit: `cargo fmt --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace`: 321 + 471 (1 ignored) + 278 + 276 + 1 + 2 passed, 0 failed. The race, orchestrate and merge binary tests (57) ran three times in a row, all green.

## Evidence per checklist line

- Relative URL (milestone 1, three lines): `tests/store/sync.rs` `a_relative_url_*` (push, push_one, sync from the main root, a subdirectory and a mission worktree; fetch from each). They failed before the code commit with "'../authority.git' does not appear to be a git repository". The fix is in `git_in` (`transport.rs`): a store with a working tree runs git in the main root. Existing absolute-URL tests pass unchanged. End to end: `run_push::a_relative_authority_url_takes_the_session_pushes_of_a_coder_run_in_its_worktree` and `sync::sync_from_a_subdirectory_reads_a_relative_authority_url_against_the_main_root`. These two were written after the store fix, so they were not seen failing on the old code.
- merge pushes (milestone 2): `tests/cli/merge.rs` (HEAD on base; HEAD on `trunk`; HEAD on a missing branch; diverged branch on the authority; unreachable authority; authority that is no remote; no authority, JSON `"pushed": []`; run in the mission worktree names `cd <main root>, then minifactory merge MIS-0001`), `tests/cli/orchestrate.rs` (push lines after the merge line; refused push is one stderr warning, exit 0), `tests/store/merge.rs` (branch push refuses a non-fast-forward and leaves it; default branch `main`, `trunk`, none), `src/merge/tests.rs` (push runs once after the move, never after an interrupt seen after it, never when the base did not move).
- Queue (milestone 3): store tests for `branch_merged` (no branch, ahead, no own commit, after `move_base`, detached or on a mission branch); `queue/tests.rs`; `tests/cli/orchestrate_queue.rs` (two merged missions: `nothing to orchestrate`, no `carrying`, `queued 0`; a done mission with its own commit is queued 1 and merged); `tests/cli/overview.rs`.
- run warning (milestone 4): `tests/cli/run.rs` (coder, reviewer, fixer from the main tree as launch and as `--dry-run`; coder from the worktree and a subdirectory; author from the main tree).
- Lines (milestone 5): `tests/cli/agents.rs`, `init.rs`, `sync.rs` (all ten gates, text and JSON, authority refs unchanged; without an authority; `drive clean` prints none).

Each new test was seen failing before its code commit, except where noted above and the preserved-behaviour guards (the "does not run" merge unit tests, the missing-default-branch store read, the author and worktree `run` cases). I did not run the new tests against a checkout of `1cc6bd1`.

## Rulings

- A failed read of the authority's default branch (unreachable) is a stderr warning for the base, not a stdout line. This gives one warning per branch not pushed when the authority is unreachable. A HEAD that names no branch gives the stdout line.
- `orchestrate` says the first merge line plus the push lines, through `merge::run_said`; `merge::run` is unchanged for `main.rs`.
- `output.rs` is not in `touches`, so the human-gate line is added by rebuilding the `Output` in `sync::unsent` (text, JSON, warnings, code kept; a failed output is returned as is).
- Existing tests: the `run` tests drop the new line through `Run::without_worktree_warning` (`common.rs`), applied once in `Setup::run_with` and in two tests that spawn the binary by hand. `assert_one_line` in `common.rs` does not count the three new notes, so every test that runs `init` or a gate with an authority through `step` is unchanged. Only the one-line assertions of `agents.rs` and `init.rs` (three assertions) changed to expect the new line. `flow.rs`, `race.rs` and `questions.rs` needed no change.
- `branch_merged` reads the branch first, so a repository with no commit gives false instead of an error (found by the `view` unit tests).

## Notebook candidates

- `orchestrate` now writes the merge's own warnings (for example "worktree kept") on stderr; before they were dropped.
