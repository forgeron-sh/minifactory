+++
id = "MIS-0070"
title = "What the test from scratch found: untracked files do not stop a merge or keep a worktree, a held mission says it is held, a carried mission's title is printed once"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0022", "DEC-0025", "DEC-0041", "DEC-0042"]
context = ["CLAUDE.md", "work/notebook/NB-0218-untracked-files-block-the-merge.md", "work/notebook/NB-0219-a-held-mission-repeats-its-old-reason.md", "work/notebook/NB-0220-a-generated-file-keeps-the-mission-worktree.md", "work/notebook/NB-0221-run-prints-a-mission-title-twice.md", "crates/minifactory-store/src/merge.rs", "crates/minifactory-store/src/worktree.rs", "crates/minifactory-store/src/error.rs", "crates/minifactory-cli/src/merge.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/live.rs"]
touches = [
  "crates/minifactory-store/src/merge.rs",
  "crates/minifactory-store/src/worktree.rs",
  "crates/minifactory-store/src/error.rs",
  "crates/minifactory-store/tests/store/merge.rs",
  "crates/minifactory-store/tests/store/worktree.rs",
  "crates/minifactory-cli/src/merge.rs",
  "crates/minifactory-cli/src/merge/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/tests/cli/merge.rs",
  "crates/minifactory-cli/tests/cli/run_missions.rs",
  "crates/minifactory-cli/tests/cli/orchestrate.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

On 2026-12-01 the human tested Minifactory from scratch on a new project (two missions, `run --step`, then `run MIS-0001 MIS-0002`) and hit four defects (NB-0218 to NB-0221). Fix them. The supervisor rules, on the human's delegation:

- **Untracked files.** Only tracked changes in the base worktree, or untracked files at a path the merge would write, stop the merge of a mission. Other untracked files (a plan file the human left at the root) do not.
- **The mission's worktree after a merge.** Once the mission branch is merged, removing its worktree ignores untracked files there (a `Cargo.lock` the checks generated): they are build output of a branch that is now in the base. Tracked changes that are not committed still keep the worktree, with the warning as today.
- **A held mission.** A refusal of `run` on a held mission says it is held before the reason: `MIS-0001 is held: <reason>`, then `→ minifactory mission release MIS-0001`, then `minifactory run MIS-0001`. In the plain form, `held` is the first word after the identifier. DEC-0025 is unchanged: nothing but `mission release` leaves `held`.
- **The title once.** When `run` or `orchestrate` carries several missions, each mission's title line is printed once.

Another mission (MIS-0069) changes the resume code in `run.rs` at the same time: in `run.rs`, change only the held refusal.

## Milestones

1. **Untracked files and the merge.** Store tests with a real repository: an untracked file elsewhere does not stop the merge; an untracked file at a path the merged branch adds stops it, naming the file; a tracked change stops it as today. A CLI test of the demo case (two plan files at the root).

2. **The worktree after a merge.** Store or CLI tests: after a merge, a worktree with an untracked `Cargo.lock` is removed with no warning; one with a tracked uncommitted change is kept with the warning.

3. **The held refusal.** Tests in the three forms of DEC-0041, for `run` and `run --step`.

4. **The title once.** A test that carries two missions in the plain and human forms and counts each title line.

5. **Guide.** In the cycle of `docs/getting-started.md`, one sentence: plan files may stay in the working tree, untracked; and in "When it stops", the held refusal and its two commands.

## Checklist

- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder, citing NB-0218 to NB-0221.

## Scope

- Out of scope: releasing a hold automatically, the resume code, the view.
- Review focus: the merge's untracked-file rule (a file the merge would overwrite must still stop it), and that a tracked uncommitted change still keeps a worktree.
