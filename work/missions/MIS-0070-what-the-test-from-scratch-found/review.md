# Review: MIS-0070

**Reviewed head:** `93e2cc7` (base `b440b52`). **Verdict: not valid.** One blocking finding; fix brief in `fix-brief-1.md`. No chores.

## Blocking finding

**1. A never-merged branch behind the base is treated as merged; its untracked files are deleted.** Line broken: "Once the mission branch is merged, removing its worktree ignores untracked files there". `merged_into_main_base` (`worktree.rs`) answers true for a branch with no commit the base lacks and not at the base's tip. Reproduced at `93e2cc7`: worktree added, the base gets a commit, an untracked `draft.txt` is written in the worktree, `remove_mission_worktree` returns `Ok(removed: true)` and the file is gone (old code refused). Actor: a queue where mission A merges while mission B's coder left uncommitted files and no commit; then `worktree remove MIS-B`. In scope: introduced by this mission, fix inside `worktree.rs`. Cheap.

## Commands (at `93e2cc7`)

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 433, cli integration 640 (1 ignored), store 303, model 304, others 3; all pass.

## Checklist

| Line | Covering test |
| --- | --- |
| No test writes large output to the real stdout/stderr | Read: the pty test runs through `script`, output captured via `Command::output`; other new tests use `assert_cmd` captures. None writes to the runner's streams. |
| fmt, clippy, test | Run above. |
| `report.md` citing NB-0218 to NB-0221 | Present, cites all four. |
| M1 untracked and merge | store `an_untracked_file_elsewhere_does_not_stop_the_move_and_stays`, `an_untracked_file_under_a_path_…`; CLI demo case and refusal in `tests/cli/merge.rs`. |
| M2 worktree after merge | store `a_merged_missions_worktree_with_an_untracked_file_is_removed`, `…tracked_change_is_kept`, `…staged_file_is_kept`; CLI Cargo.lock and tracked-change tests. Gap: finding 1. |
| M3 held refusal, three forms | `tests/cli/run_missions.rs`, `run`, `run --step`, `run --launch`. |
| M4 title once | `carrying_two_missions_prints_each_title_line_once`: passes on old code too, so it guards nothing (NB-0221 not reproduced). |
| M5 guide | `docs/getting-started.md`, both additions present. |

## What I tried to break

- **Untracked file at a path the merged branch adds** still stops the merge and is named (store test and CLI test); the nesting cases (a file where a folder goes, files inside a folder that becomes a file) are handled by `overwritten_untracked`. Held.
- **Tracked change keeps the worktree** (unstaged and staged tests), and the warning names the changed file, not the lock. Held.
- **Behind-base branch with a draft:** broke it (finding 1).
- **Held refusal:** human `MIS-0001 is held: <reason>`, plain/JSON `MIS-0001 held: <reason>`; DEC-0025 unchanged (no state change). Held.
- **NB-0221 in a pty**, via the coder's `script` harness, varying size: 100x40, 100x10, 100x7, 30x24 all show one title row per mission; 20x40 fails only because the title is clipped to `Orchestr…`, not duplicated. I did not vary the warning line or merge rounds beyond what the fake agent produces, and the fake agent prints no tail between drawings. **Not reproduced, no cause found.** Reading `Screen`: it erases `drawn` rows with `ESC[nA ESC[J`, so any line written to the terminal between two drawings (the `! … worktree kept` warning on stderr, stdout `carrying …`) that is not counted leaves the old frame's rows behind; a frame taller than the screen does the same. I could not show either. A note, not a block.
- Scratch probe test removed; the checkout is as committed.

## Process checks

- Touches: the two unit tests `crates/minifactory-cli/src/run/tests.rs` and `crates/minifactory-cli/src/orchestrate/tests.rs` are outside `touches`. Judged: each edit only changes the expectation of the old held wording (and adds `held` to the check); no assertion weakened. Acceptable, flagged since MIS-0069 also edits `run/tests.rs` (small conflict risk).
- The single `fix` string `…release MIS-0001, then minifactory run MIS-0001` departs from the objective's separate `→` line and `minifactory run MIS-0001` line. The coder's reason (one fix per failure, `failure.rs`, `ui.rs`, `output.rs` outside touches) holds; the objective is met in substance. Note for the human.
- Store tests and code are in one commit (`b6d5da3`), not tests first. Note.
- No dependency added. Old-code run of the new tests was taken from the report, not re-run.

## Notebook candidates

```markdown
+++
id = "NB-0222"
status = "open"
source = "MIS-0070 review 1"
file = "crates/minifactory-cli/src/live.rs"
commit = "93e2cc7"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

NB-0221 is not reproduced (coder and reviewer, in a pty at five sizes). `Screen` erases the rows it counted, so any line written to the terminal between two drawings, or a frame taller than the screen, leaves rows behind. The human's macOS terminal and what was printed before the title are the missing facts.

A later mission asks the human for the terminal size and the exact output, then draws below a fixed anchor or skips the screen when output is shared; small.
```

```markdown
+++
id = "NB-0223"
status = "open"
source = "MIS-0070 review 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "93e2cc7"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The held refusal carries its two commands in one `fix` string (`release …, then minifactory run …`), so the human form shows one `→` line, not the two lines the objective names. A failure holds one fix, and `failure.rs`, `ui.rs`, `output.rs` were outside the touches.

A later mission lets a failure carry several fixes; small.
```

## Notebook upkeep

- NB-0218, NB-0220, NB-0219: propose `fixed` once the fix round for finding 1 is valid (commits `b6d5da3`, `93e2cc7`).
- NB-0221: stays `open`.
