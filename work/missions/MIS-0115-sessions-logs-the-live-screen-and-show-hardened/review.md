# Review of MIS-0115

Reviewed head: e95a87c on `mis-0115` (base 4bea6b4). Recorded code commit: 9a126f4.

**Verdict: valid.**

Blocking findings: none. Chores: none. Notebook candidates: three notes, none blocking.

## Checks, and which case applied

`git diff --stat 9a126f4 e95a87c` lists only the mission folder (`notes/checks.md`, `notes/notes.md`, `report.md`). `notes/checks.md` is complete (fmt, clippy, whole suite with counts per binary, on 9a126f4). So the record case of review-mission 2.2.0 applied: no rerun of the whole suite.

Run at e95a87c, target dir outside the repository:
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Model `round::` (3), cli unit `logs::tests live::tests run::tests read::tests` (150): all pass.
- cli target, `logs:: run_screen:: run_resume::a_session` and the changed or new `run_sessions`, `read` and `forms` tests (40): all pass.
- Times (`--report-time`): the slowest new test is `logs::tests::a_stdout_line_written_in_pieces_is_never_cut_by_stderr_lines` at 1.2 s (its sleeps); every new end-to-end test is under 1 s. The existing `follow_prints_what_is_appended...` takes 2.5 s. None is near 10 s.
- Concurrency tests five times (`logs::tests`, then `logs::` and `run_screen::` of the cli target): 15/15 and 29/29 each time; 1.24, 1.24, 1.24, 1.25, 1.25 s and 2.61, 2.63, 2.66, 2.76, 2.79 s.

## Old-code runs (full lane, steps 2 and 3)

End-to-end tests: worktree at 4bea6b4 with `tests/cli/**` and the model's `session.rs` (for the `round` field only; `run` does not set it there) taken from 9a126f4, own target dir. 27 passed, 13 failed. Failing there: `logs::follow_on_a_stale_session_prints_its_lines_warns_once_and_returns`, `logs::follow_prints_what_a_stale_session_appended_before_it_returned`, `run_resume::a_session_records_the_missions_round_and_show_says_so`, the six new `run_screen` stop and refused-launch tests (all but the two-mission one), `run_sessions::a_coder_or_a_fixer_session_finds...` and `a_later_session_finds...` (changed), `read::human_show_of_a_mission_aligns...` and `..._dims_the_names...`, `forms::show_of_a_mission_in_the_human_form...` (changed). Passing there, as the report says: `run_resume::a_session_recorded_without_a_round_shows_none`, `read::the_plain_and_json_show_of_a_mission_keep_their_lines_and_fields`, `run_sessions::a_fixer_launched_after_a_reviewer_gets_the_drive_writable_and_saves_it` (guards of preserved behaviour), and `run_screen::two_missions_show_each_title_line_once_in_each_frame` (NB-0221 closed `obsolete` naming it, as milestone 4 allows).

Unit tests, at each tests commit (the code before its milestone): 939906d fails the four new `logs::tests` of pieces, `LineBuffer` and the stdout line cut by stderr (the 200 KiB and last-line tests pass: preserved behaviour); 125c9af fails two of three `round::` model tests and the two lineage-by-round tests (`a_session_with_no_round_keeps_the_guess...` passes: preserved); 7c5f56d fails the three `SaveWarned` tests; 16a8199 fails the unchanged-frame, double-width and clip tests; 494bd9e fails `read::tests::a_mission_without_the_fields_shows_none_and_null`. Each of the five tests commits passes `cargo check --workspace --all-targets` alone.

Changed existing tests: `run_sessions` two tests (read-only now observed by the agent, writable after `run`, as Notes prescribe); `forms.rs` and the inline `read.rs` test (the four rows, as Notes prescribe); the `Session` literal of `live.rs` (`round: None`). `logs.rs::follow_prints_what_is_appended_then_what_remains_when_the_session_ends`: only its start moves from 1 000 to now (and its end from 1 100 to now + 100). Its assertions are unchanged, and it still proves what it proved: `-f` follows a session with no end until the end is written. With an interval of 300 s and a 1.2 s run it cannot become stale, so nothing is hidden; the stale case is the new test. Between 125c9af and 953a85b one assertion of the new `run_resume` test changed from parsing `list sessions --json` as one value to searching its stdout: the same check (no `round`), made to work on JSON lines. No assertion weakened.

## Points the coder raised

**A line over 64 KiB and the other stream.** Reproduced: two threads writing 60 lines each of up to 200 000 bytes in random pieces leave 29 log lines that start inside another line. This is what the mission's accepted risk says (a line reaches the log "at its newline, at 64 KiB, or when its stream closes"), and milestone 1 asks for 64 KiB pieces. Not a finding.

**`Screen::stop` from `run_one` and `step_one` only.** The checklist line names `run` only; the queue prints its own summary and failure. A queue stop has no blank line before the next mission's screen or the final `✗`: note 2. Not blocking.

**The `rule:` line keeps its form.** Milestone 5 names four rows; the plain and JSON forms are unchanged (test passed on the old code). Accepted.

**The 1970 start of the follow test.** Judged above: setup only.

**NB-0221 `obsolete`.** Its test passed on the old code; milestone 4 says it then closes `obsolete` naming the test, which the note does.

**Drive folders given back on every end path.** `Recorder::end` calls `give_folders_back` after `write_end`, and every path of `launch_session` after `Recorder::start` goes through `end` (failed deadline, signal before spawn, failed spawn or wait, exited, timed out, interrupted). Reproduced in a scratch copy of the head: a reviewer session that timed out (code 124) and one whose command does not exist (code 1) both leave the coder's folder writable. A `run` killed by SIGKILL leaves it read-only, and the next `run` that records the session lost does not give it back: note 1. A lost session never ended through `run`, which is what the milestone covers, so not blocking.

## What I tried to break

- Log by whole line, lines under 64 KiB: two threads of one process (stdout and stderr) each writing 400 lines of 0 to 20 000 bytes in random pieces of 1 to 9 000 bytes, three seeds: every log line whole, each stream in order, counts exact. Held.
- Boundaries: lines of 65 535, 65 536 and 65 537 bytes with a newline, 131 072 and 131 077 without, and an empty output: the log is byte for byte the output. Held.
- `round`: a scratch crate on `minifactory-model` by path: `null` reads as none, 255 reads, 256, -1 and `"2"` are refused by serde, a clone serialized in another thread round-trips and validates. Held.
- Lineage: read `in_lineage` with a recorded round: a fixer of round 3 is out, rounds 0 to 2 in, resumed or not; without a round the guess is unchanged (unit tests cover both and fail on the old code).
- Live screen: no bypass of the equality check: `finish` and `stop` reset the last lines, so a drawing below a finished one is written (unit test).

## Checklist

| Line | Covered by |
|---|---|
| Log by whole line, last line, 200 KiB | `logs/tests.rs`: `a_stdout_line_written_in_pieces_is_never_cut_by_stderr_lines`, `a_last_line_without_a_newline_is_in_the_log_after_the_session`, `a_line_of_200_kib_is_in_the_log_whole_and_in_order`, `a_write_is_made_in_pieces_of_at_most_64_kib`, the two `LineBuffer` tests. These run a real shell through `capture_to`, the function `run` uses; there is no test through `run` itself (note 3) |
| `logs -f` stale and running, writes nothing | `logs.rs`: `follow_on_a_stale_session_prints_its_lines_warns_once_and_returns` (under 5 s, exit 0, one warning naming SES-0001, head unchanged, no end), `follow_prints_what_a_stale_session_appended...`, `follow_prints_what_is_appended_then_what_remains...` |
| Round recorded, `show`, `list` unchanged, old record, merge round | `session/tests.rs::round` (3), `run/tests.rs` (3 lineage tests), `run_resume.rs` (2) |
| One warning per class, another class, after a success | `run/tests.rs`: `a_save_refused_again_for_the_same_kind_of_cause_warns_once`, `a_refusal_of_another_class_or_of_another_drive_warns_again`, `a_refusal_after_a_save_that_succeeded_is_new` |
| Drive folder read-only during, writable after, fixer after reviewer | `run_sessions.rs`: the two changed tests and `a_fixer_launched_after_a_reviewer_gets_the_drive_writable_and_saves_it` |
| Unchanged frame once, double width at 40 columns | `live.rs`: `a_frame_drawn_again_unchanged_is_written_once`, `a_line_of_double_width_characters_takes_at_most_the_columns`, `clip_counts_a_wide_character...` |
| Pseudo-terminal: refused launch, waiting coder, blank line, two missions | `run_screen.rs`: the six new tests |
| Human `show` rows; plain and JSON unchanged | `read.rs` (3), inline `read.rs` test, `forms.rs` |
| Notes | `grep -H '^status\|^disposition'`: eight `fixed`, NB-0203, NB-0212, NB-0221 `obsolete`; each names MIS-0115, NB-0189 and NB-0203 also DEC-0053; NB-0212 has the line of Notes; NB-0226 unchanged |
| Preserved behaviour, touches | changed tests are those Notes name, plus the follow test's setup; `git diff --stat 4bea6b4` lists only `touches` and the mission folder |
| fmt, clippy, tests | `notes/checks.md` (9a126f4) and the runs above |
| Report maps lines | `report.md` |

## Process checks

Tests came before code in each milestone (939906d/e2d6af0, 125c9af/953a85b, 7c5f56d/6840c33, 16a8199/fae253f, 494bd9e/9a126f4); the src changes of the tests commits are stubs and the test literal. Every file is in `touches`. One dependency added, `unicode-width` 0.2, as milestone 4 asks, with its reason and licence in `Cargo.toml`. Code rules: no unwrap, panic or unchecked index outside tests; `matches!(end, StepEnd::Stopped(_))` in `step_one` tests one variant where the others safely do nothing; `save_class` matches every store error without `_`. Processes: none left running; the scratch worktree, its target dirs and the scratch crate were removed.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0115 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "e95a87c"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The drive folders a session made read-only are given back only by `Recorder::end`. A `run` killed by SIGKILL (or a crash of the machine) during a reviewer session leaves the coder's drive folder read-only, and the next `run`, which records the session lost, does not give it back: the human finds it read-only until a session whose role may write it fits it again. Reproduced in a scratch copy of the head: `run MIS-0001 --launch reviewer` with a hanging agent, killed with SIGKILL, leaves `all_writable(coders)` false.

A later mission would give back, when a session is recorded lost, the folders of drives its role could not save; small, in `run.rs`.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0115 review 1, note 2"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "e95a87c"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Screen::stop` is called by `run_one` and `step_one`, not by `carry` of the `orchestrate` queue. In the queue, a mission stopped before any launch draws no screen with its history, and a stopped mission's screen is followed directly by the next mission's `carrying` line or the final `✗ orchestrate left …` with no blank line. Milestone 4 names `orchestrate.rs` without telling `run` from the queue; the checklist names `run` only.

A later mission would decide whether the queue's screens follow the same rule and call `leave_screen` in `carry`; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0115 review 1, note 3"
file = "crates/minifactory-cli/src/logs/tests.rs"
commit = "e95a87c"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The log by whole line is proved through `capture_to` with a real shell (`run_captured`), which is the function `run` uses, but by no test through `run` itself; the checklist line asks for "an end-to-end test". A change of how `launch_session` builds the capture (another forward, another path) would not be caught by these tests.

A later mission could add one `run --launch` test whose fake agent writes a long stdout line in pieces around stderr lines; small.
```

## Notebook upkeep

The eleven notes in `touches` are closed by this mission as checked above. The other open notes on files it touched (NB-0187, NB-0262, NB-0308, NB-0334 on `run.rs`; NB-0305, NB-0313 on `read.rs`; NB-0331, NB-0337 on `orchestrate.rs`) are not settled by it: they stay open.
