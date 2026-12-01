# MIS-0071 review 1

Reviewed head: 3a80ce4 (base e1ac354). Lane: full.

**Verdict: valid.** No blocking finding. No chores.

## Commands

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 438, cli integration 641 (1 ignored, already was), 306, 294, 2 and 1; 0 failed.

## NB-0223: the cause, checked

I copied the new tests into a worktree at e1ac354 with its own build directory. On the old code:
- `a_merge_round_coder_saves_its_notes_under_fixes_merge_and_the_drive_keeps_them` fails: the coder phase exits 105, `drive save` refuses `"fixes/merge-1/notes.md" is outside the imposed layout, which allows only milestones/<MIL-NNNN>/, fixes/<round>/ and findings/`.
- The two layout tests in `content/tests.rs` fail. So does the asking test (it saves notes before asking) and the instructions test.

So the refusal is reproduced: a merge round's item has round 0, `fixes/<n>` needs a fix round 1..=`MAX_FIX_ROUNDS`, and the instructions named no folder a merge round could use. The coder's own limit stands and is stated in its report: the 2026-12-01 session log is not in the repository, so whether the real agent was also refused by its tool permissions (no `mkdir` in the guide's `--allowedTools`) is a reading, not a measurement. The report says so. The fix covers both: a valid folder, and the instructions and guide say to write with `Write`/`Edit`.

## Checklist

| Line | Covered by |
| --- | --- |
| Instructions say both rules, with an example; version and changelog bumped; instructions test | `coder.md` step 3 and `reviewer.md` step 4 (both with the `greet` example); VERSION 1.3.0 to 1.4.0, CHANGELOG 1.4.0; `instructions.rs::the_coder_asks_and_the_reviewer_blocks_a_merge_round_that_drops_a_side` (fails on old code) |
| A merge round coder saves under its folder and `drive save` keeps it | `merge_round.rs::a_merge_round_coder_saves_its_notes_under_fixes_merge_and_the_drive_keeps_them` (drive shows 1 file, restore brings the text back); `content/tests.rs::the_imposed_layout_gives_each_merge_round_a_folder_of_its_own`, `the_refusal_of_a_path_names_the_merge_round_folder` (merge-1, merge-2 allowed; merge-0, merge-3, merge-01, merge-, merge-one, merge, bare fixes/merge-1 refused) |
| A merge round that asks: question, NEEDS YOU, answer, run resumes, merge lands | `merge_round.rs::a_merge_round_that_must_choose_waits_on_the_human_then_resumes_and_merges` (passes in the full run; stops on QST-0001 with the base unmoved, `status` human form shows "needs you" and QST-0001, `answer` then `run` launch coder then reviewer, the merge lands). It covers existing machinery with a new agent and did not fail for lack of code; the report says so. |
| No large output on the runner's stdout/stderr | The new tests print nothing: no `println!`, `eprintln!`, `inherit`, `dbg!` in the diff of any test file; the fake agent redirects to `/dev/null` and a log file. |
| fmt, clippy, tests | Above. |
| `report.md` citing NB-0223, NB-0224, with the cause | Present. |

## What I tried to break

- The layout: `fixes/merge-0`, `merge-3` (past `MAX_MERGE_ROUNDS` = 2), `merge-01`, a bare folder without file, a non-number. All refused by the tests. Nothing else opened: `fixes/0`, `fixes/3` are still refused (same `is_round`), and the other two folders are untouched.
- The error message: `OutsideLayout` and `IMPOSED_FOLDERS` both name `fixes/merge-<n>/`; a test checks the refusal.
- Stale text: `grep` for `fixes/<round>` outside the model shows only the dated research documents. Nothing in the instructions or the guide contradicts the new folder.
- The reviewer rule: read against the mission ("drops either side's intent without an answer from the human is a blocking finding"): the text says it, with the example, and says to judge that the merge follows the answer when the human did answer.

## Process checks

- Every touched file is inside `touches`. No dependency added. No `unwrap`, `let _ =` or unchecked index in the non-test diff.
- Tests before code: milestone 2 and 3 tests are in d71d49b, the code in 3a80ce4. Milestone 1's text and its test share 48654e4 (the report says so): a note, not a block.
- No existing assertion weakened: the one changed assertion in `instructions.rs` is a `cargo fmt` rewrap; the changes in `merge_round.rs` replace the way the new tests check (drive file count and restore instead of listing refs; case-insensitive "needs you") and belong to tests this mission added.

## Notebook candidates

- **DEC-0004 names `fixes/<round>/` and the layout now also allows `fixes/merge-<n>/`** (kind: question, file `crates/minifactory-model/src/drive/content.rs`, actor: the human). The mission asked for notes "under `fixes/<round>/`"; the coder ruled for a separate `fixes/merge-<n>/` so that it cannot collide with fix round n (reasoned in the report). It fits the layout without opening any other path, but DEC-0004's text still lists `fixes/<round>/` only. The human decides whether the decision's sentence is updated. Disposition left to the human.
- **Real cause of NB-0223 on the agent side is not measured** (kind: question, evidence: report, "Not established"). The next test from scratch with a merge round that writes its notes will show whether `Write` creates the folder under the guide's permissions; if a refusal appears, the guide's example needs another line.

## Notebook upkeep

- NB-0223: propose `fixed` (3a80ce4), with the second candidate above for the part not measured.
- NB-0224: propose `fixed` (48654e4): the instructions now ask and block; its effect is measured only by a real run (changelog: logging only).
