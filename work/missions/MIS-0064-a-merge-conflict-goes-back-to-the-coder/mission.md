+++
id = "MIS-0064"
title = "A merge conflict opens a merge round that the coder works and the reviewer judges (DEC-0042)"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0042", "DEC-0040", "DEC-0025", "DEC-0022", "DEC-0021", "DEC-0031", "DEC-0041"]
context = ["CLAUDE.md", "work/decisions/DEC-0042-a-merge-conflict-goes-back-to-the-coder.md", "work/decisions/DEC-0025-a-stopped-mission-is-held.md", "work/decisions/DEC-0022-a-worktree-and-a-branch-per-mission.md", "work/FLOW.md", "crates/minifactory-model/src/flow.rs", "crates/minifactory-store/src/merge.rs", "crates/minifactory-cli/src/merge.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/fix.rs", "crates/minifactory-cli/instructions/coder.md", "crates/minifactory-cli/instructions/reviewer.md"]
touches = [
  "crates/minifactory-model/src/**",
  "crates/minifactory-store/src/merge.rs",
  "crates/minifactory-store/src/error.rs",
  "crates/minifactory-store/tests/store/merge.rs",
  "crates/minifactory-cli/src/**",
  "crates/minifactory-cli/tests/cli/**",
  "crates/minifactory-cli/instructions/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Build DEC-0042 (accepted). Today a conflict at the merge of a `done` mission holds it and leaves the human to merge by hand, outside any review. After this mission, `run` and `orchestrate` send the mission back to its coder for a merge round, the reviewer judges that round, and the merge is tried again; only the third conflict of a mission holds it. The demo case to keep in mind: two missions changed the same two files, the second one's merge conflicted.

## Milestones

1. **The model.** A mission event `Conflicted { mission, base, paths, fix }` (names may differ, content may not): accepted only on a `done` mission, it moves it to `running`, opens a round whose only fix item is `fix`, and increments a count of merge rounds on the snapshot, kept apart from `round` (the fix rounds). A `ReviewRequested` that closes it moves to `review` as for a fix round; a `valid` verdict goes to `done`; a `not valid` one opens an ordinary fix round counted as today. Snapshots stored before this read back with a count of 0. Every exhaustive match on events and on what an event does gets its arm. Unit tests on the transitions, including a conflict on a mission in each other state (refused), and two merge rounds then a fix round in one history.

2. **The conflict opens the round.** Where `run` and `orchestrate` merge a `done` mission and the store returns a conflict, and the mission has had fewer than two merge rounds: create the fix item (title `Merge <base> into minifactory/<MIS-ID>`, body naming the base commit and each conflicting path and saying the intent of both sides is kept and the checks pass), record `Conflicted` as the human the orchestrator acts for, and carry on: the coder is launched for the round (resumed when its session can be, fresh otherwise; never the fixer), then the reviewer, then the merge again. On the third conflict, hold the mission as `done` (DEC-0025) with the paths in the reason and, as the next command, `resolve on minifactory/<MIS-ID>, then minifactory mission release <MIS-ID> and minifactory run <MIS-ID>`. Another merge failure holds it as today. Integration tests with real git repositories, as the existing merge tests do: two missions on the same lines, the second one's conflict opens a round with a fake agent that merges and closes the item, a fake reviewer that says valid, and the merge lands; a third conflict holds; a check that fails on the merged result still holds.

3. **No hidden command in a refusal.** Every refusal, hold reason or next step that names `minifactory merge` names `minifactory run` instead (DEC-0040, DEC-0042). A test on the conflict refusal of `--step` if `--step` still reaches the merge directly.

4. **The instructions.** In `crates/minifactory-cli/instructions/`: `coder.md` (and `fixer.md` where it describes rounds) says what a merge round is: merge the base named in the item into the mission branch with a merge commit (no rebase, no force push), resolve keeping both intents, run `minifactory checks`, commit, `fix done`. `reviewer.md` says how to judge it: the merge commit and the diff since the last verdict, against the mission and the base's changes, blocking only under the usual tests. Bump the set's version and `CHANGELOG.md` the way the set's README says.

5. **Screens and guide.** `run`'s live screen and `show`/`view` show the merge round (one more coder and reviewer line, and `merge round 1` where the round is shown), in the three forms of DEC-0041; the plain form gains a keyword line `merge_round <n>` only when n > 0. `docs/getting-started.md` says in a few lines what happens on a conflict. Tests on each form.

## Checklist

- [ ] The base never moves on a merge no reviewer judged: a test where the reviewer says not valid on the merge round shows the base unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder.

## Scope

- Out of scope: several missions at once; resolving conflicts without an agent; rebasing; the order of the queue.
- Accepted risk: a base that moves again during a merge round gives one more conflict, counted as a merge round.
- Review focus: the state machine (no path from a conflict to `done` without a verdict), the count of merge rounds, and the real-git integration test.
