# MIS-0072 review

Reviewed head: `21379a7` (base `d0b13d8`). Lane: full.

**Verdict: valid.** No blocking finding. Two deviations for the human, in the notes below (a file outside `touches`; the blank line on a stop).

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 461, cli integration 652 (1 ignored, already), model 306, store 307, others 3; 0 failed.

## Cause (NB-0225), checked on the old code

Confirmed. In a worktree on `d0b13d8` with only the tests commits, a reviewer's `drive restore` followed by `run --launch coder` leaves the folder read-only (`a_coder_launched_after_a_reviewer_gets_the_drive_writable_and_its_files_are_saved`: `assertion failed: all_writable(&folder)`). Nothing in a coder or fixer session restores the drive; `worktree` restores once, as the human. The coder's account of the supervisor's hypothesis (a writer's restore does restore write access, it just never runs) is right. Fix: `fit_folder` called in `Recorder::watch` at each session start, on every drive of the mission whose folder exists, read-only when the role may not save it, owner-writable otherwise. It sets permission bits only. A reader after a writer gets the drive read-only (`fitting_a_writable_folder_for_a_reader_takes_every_write_bit_away`); both store tests fail on the old code. Content is untouched: the writer test asserts the files and the unsaved changes stay.

## Checklist

| Line | Test | Result |
| --- | --- | --- |
| Cause reproduced, coder after reviewer, file saved | `run_sessions::a_coder_launched_after_a_reviewer_gets_the_drive_writable_and_its_files_are_saved` | fails on old code, passes |
| Writer fit keeps content | `drives::fitting_a_read_only_folder_for_a_writer_makes_everything_writable_and_keeps_its_files` | fails on old code, passes |
| Reader after writer read-only | `drives::fitting_a_writable_folder_for_a_reader_takes_every_write_bit_away` | fails on old code, passes |
| Fixer after reviewer | none through `run` | see note 1 |
| Stop said once, human | `orchestrate::a_stop_with_a_long_reason_is_said_once_in_the_human_form` | fails on old code, passes |
| Plain and JSON unchanged | `..._keeps_its_plain_form`, `..._keeps_its_json_form` | pass on old and new |
| `○ reviewer` pending after coder or fixer | `live::tests::a_reviewer_is_pending_after_a_coder_or_a_fixer_...`, `a_merge_round_coder_shows_its_reviewer_still_to_come`, `no_reviewer_is_pending_...` | fail on old code, pass |
| Final screen keeps checks and merge, blank line, summary | `live::tests::the_final_screen_keeps_checks_and_merge_with_their_duration`, `a_failing_check_...`, `a_failing_merge_...`, `the_summary_comes_after_one_blank_line`, `orchestrate::ending_tests::*` | pass; `ending_tests` written with the code |
| No large output to the runner's stdout or stderr | the new tests capture the child's output and print nothing; `rg` of the added test lines finds no `println!`/`eprintln!` | holds |
| fmt, clippy, tests | above | pass |
| `report.md` cites NB-0225 with the cause | `report.md` | present |

## The coder's two doubts

1. Light lane: moot. `lane` is only displayed (`orchestrate.rs` line 1155, `mission.lane`); no code branches on it, and the plan always runs coder, reviewer, checks, merge. A light mission shows `○ reviewer` and gets a reviewer.
2. A mission already merged shows `✓ checks 0s`: accepted as is. It is a screen for a run that did nothing; the honest alternative (omit the line) is a design choice for the human, not a defect. Note 3.

## Tried to break

- Pty replay (`script -qfc`, 100 columns, the tests' fake agent, a temporary test not committed): success path draws coder, `○ reviewer`, reviewer, then final `✓ coder`, `✓ reviewer`, `✓ checks 0s`, `✓ merge 0s`, a blank line, `✓ merged MIS-0001 into master at 5ab3f56  0s`. Failing check: `✓ coder`, `✓ reviewer`, `✗ checks 0s`, `○ merge`, then `✗ run MIS-0001 stopped`, its reason and one `→` line, printed once. Without a width the lines truncate to `…` (no columns known): not a regression.
- Stop said once: the human form empties the stdout lines for the whole human form, not only when the live screen is drawn; plain and JSON tests pass on both old and new code.
- Tests commits: `a44de53` and `73cd074` compile alone (a stub `fit_folder`, declared as such); `e0c3649` compiles alone and its 7 screen tests fail on the old code. Only one existing assertion changed (`the_phases_to_come_stay_after_the_phases_that_ran`: the expected labels now include `reviewer`), which is the requested behaviour, not a weakened assertion. No dependency added.

## Notes (not blocking)

1. `crates/minifactory-store/src/lib.rs` is outside `touches` (a `pub use ... fit_folder` line, needed because `mod drive` is private). The report does not mention it. The author's touches omit it, and the mission cannot export a store function without it. I did not block: no defect, and the only remedy is the human widening `touches`. The human decides whether to ratify.
2. Fixer after reviewer is covered by the shared code path (`may_save` of the role), not by a `run` test as a fixer. Cost if wrong: a role-specific path in `run` for the fixer would not be seen.
3. On a stop, the blank line is absent between the last frame and `✗ run ... stopped` (pty output above); it is only in `Screen::finish`, the success path. Read literally, supervisor request (2) ("when `run` ends ... a blank line, then the summary line") is false for a stop if the `✗` line counts as the summary. Cheap fix in `orchestrate.rs` (print a blank line before the failure when the screen was drawn).

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0072 review 1, note 3"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "21379a7"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

When `run` stops in the human form on a terminal, the last frame is followed directly by `✗ run MIS-xxxx stopped`, with no blank line, while a success has one before the summary line. Replayed through `script -qfc` with a failing check. Whether the stop's `✗` line is the summary of request (2) is the supervisor's reading.

A later mission would print one blank line before the failure when the screen was drawn; a few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0072 review 1, note 1"
file = "crates/minifactory-store/src/lib.rs"
commit = "21379a7"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The mission's `touches` lists `store/src/drive.rs` but not `store/src/lib.rs`, so exporting `fit_folder` took one line outside `touches`, unreported. Authors writing a mission that adds a public store function should list `lib.rs`.

Author-side habit, nothing to build.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0072 review 1, report candidate"
file = "crates/minifactory-cli/src/run.rs"
commit = "21379a7"
kind = "risk"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

The fit runs at session start only. A human who edits or inspects the drive folder after a reviewer's session meets it read-only until the next writer session starts; `drive restore` as the human is the way out.

Not a defect; a hint line in the stop or help text would suffice if it recurs.
```

## Notebook upkeep

- NB-0225 (`crates/minifactory-cli/src/drive.rs`): propose `fixed` by `a26bda9` (the fit at session start; cause established in the report and replayed above).
