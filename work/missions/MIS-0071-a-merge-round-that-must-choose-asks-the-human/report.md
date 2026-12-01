# MIS-0071 report

A merge round whose two sides cannot both stand now asks the human, the reviewer blocks one that did not, and a merge round coder has a folder for its notes. Cites NB-0224 (the choice made alone) and NB-0223 (the notes that could not be written).

## What changed

- `coder.md`: in "A merge round", when both intents can stand together the coder merges without asking; when keeping one side's behaviour drops the other's, it does not choose. It finishes what does not depend on the answer, notes it, and runs `minifactory question ask` naming both missions and both outcomes, with its recommendation first. It ends, and when `MINIFACTORY_ANSWERS` is set it finishes the round as answered. A short `greet` example is in the text.
- `reviewer.md`: a merge round that drops either side's intent without an answer from the human is a blocking finding, with the same example.
- Instruction set 1.3.0 to 1.4.0, with its changelog entry.
- `content.rs`: the imposed layout of a mission drive allows `fixes/merge-<n>/`, `n` from 1 to `MAX_MERGE_ROUNDS`. The refusal message names it.
- `docs/getting-started.md`, agent configuration part only: one line saying notes are written with `Write` and `Edit`, which create folders, so `Bash(mkdir *)` is not needed.

## Cause of NB-0223

Established from the code and a test: a merge round's item has `round` 0 and `merge_round` n (`fixes/0/` is refused by the layout, `is_round` accepts 1 to `MAX_FIX_ROUNDS`). The instructions said `fixes/<round>/` and a merge round has no such number, so the only folder a coder could guess was refused by `drive save`. The drive is not restored read-only for the coder: it is one of the drive's writers, and `worktree` restores it as the human. The new test shows the coder creating the folder and the file in the worktree, then `drive save` refusing `fixes/merge-1/notes.md` as outside the layout before the fix (exit 105, the message in the log of that run), and succeeding after.

Not established: the session log of 2026-12-01 is not in this repository, so I could not confirm which tool call was denied. The guide's example `--allowedTools` has `Edit` and `Write` but no `mkdir` or shell redirection; a coder that tried `mkdir` or `>>` would be refused. The instructions now tell the coder to write notes with the file tools, and the guide says which permissions that needs. That part is a reading of the guide, not a measurement.

## Tests

- `content/tests.rs`: `fixes/merge-1/` and `fixes/merge-2/` allowed; `merge-0`, `merge-3`, `merge-01`, `merge-`, `merge-one`, `merge`, and a bare `fixes/merge-1` refused. Both new tests failed before the change.
- `merge_round.rs`: a merge round coder saves `fixes/merge-1/notes.md`, `drive save` keeps it (the drive shows one file; restored after deleting the folder, the text is back). It exited 105 with the layout refusal before the change. A second test: the merge round coder asks, `run` stops on QST-0001 with the base unmoved, `status` (human form) shows it under "needs you", `answer` then `run` launch coder then reviewer, and the merge lands. This one covers existing machinery with a new agent; it did not fail for lack of code, and I say so rather than pretend.
- `instructions.rs`: the coder's merge round section and the reviewer's carry the new text.
- Final checks on the last commit: `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace`: 641 (cli integration, 1 ignored before this mission), 438, 306, 294, 2 and 1 passed, 0 failed.

## Rulings

- The merge round's folder is `fixes/merge-<n>/`, not `fixes/<n>/`: `fixes/<n>/` would share a name with fix round n of the same mission. Cost if wrong: a layout with one more folder to keep.
- The fake coder of the asking test is a wrapper in `merge_round.rs` that delegates every other case to the shared fake agent, because `orchestrate.rs` is outside the touches.
- `run.rs` was not touched: the cause of NB-0223 is not there.
- Milestone 1's instructions and their test are one commit, not tests first; the tests of milestones 2 and 3 are in their own commit.

## Points outside the mission

- A real agent's log was not available, see above.
- `status`'s human form says "needs you", not "NEEDS YOU" (that wording is in the screen sections); the test is case-insensitive so MIS-0068 can change the screen.

## Notebook candidates

None.
