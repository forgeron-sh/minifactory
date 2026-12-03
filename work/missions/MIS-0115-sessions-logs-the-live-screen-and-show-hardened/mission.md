+++
id = "MIS-0115"
title = "Sessions, logs, live screen and show: the log by whole line, `logs -f` ends, a session knows its round, the screen draws what changed, `show` aligns its fields"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0030", "DEC-0038"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0053-answers-to-the-open-notebook-questions.md",
  "work/decisions/DEC-0038-a-session-leaves-a-log-the-human-can-follow.md",
  "work/decisions/DEC-0041-each-reader-gets-its-own-output.md",
  "work/decisions/DEC-0044-a-session-end-and-its-log-are-one-write.md",
  "crates/minifactory-cli/tests/cli/logs.rs",
  "crates/minifactory-cli/tests/cli/run_screen.rs",
]
touches = [
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/tests.rs",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/logs/tests.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/Cargo.toml",
  "Cargo.lock",
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/session/tests.rs",
  "crates/minifactory-cli/tests/cli/logs.rs",
  "crates/minifactory-cli/tests/cli/forms.rs",
  "crates/minifactory-cli/tests/cli/read.rs",
  "crates/minifactory-cli/tests/cli/run_resume.rs",
  "crates/minifactory-cli/tests/cli/run_screen.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "work/notebook/NB-0095-save-warnings-are-shown-only-when-run-ends.md",
  "work/notebook/NB-0188-the-log-can-cut-a-json-line.md",
  "work/notebook/NB-0189-logs-follow-never-ends-on-a-killed-run.md",
  "work/notebook/NB-0197-human-show-fields-not-in-columns.md",
  "work/notebook/NB-0201-the-live-screen-edges.md",
  "work/notebook/NB-0203-view-all-waiting-leaves-out-missions-ended-mid-way.md",
  "work/notebook/NB-0212-mission-touches-and-unbuildable-commits.md",
  "work/notebook/NB-0221-run-prints-a-mission-title-twice.md",
  "work/notebook/NB-0222-a-session-does-not-record-its-round.md",
  "work/notebook/NB-0227-mis-0072-leftovers.md",
  "work/notebook/NB-0228-mis-0073-leftovers.md",
]
drives = []
+++

## Objective

Eleven notes of `work/notebook/` describe weak spots in what `run` leaves and shows: a log that can cut a line, a `logs -f` that never ends on a killed run, a session that does not record its round, save warnings shown only when `run` ends, drive folders left read-only, a live screen that redraws unchanged frames and cuts wide characters, a mission title printed twice, and the human `show` of a mission with fields not in columns (NB-0095, NB-0188, NB-0189, NB-0197, NB-0201, NB-0203, NB-0212, NB-0221, NB-0222, NB-0227, NB-0228). After this mission each of them is fixed, proven by a test, or closed as obsolete with its reason, and its note says so. The reviewer observes it through the session log, `logs -f`, `show --json SES-…`, the pseudo-terminal tests and the note files. This mission replaces milestones 3, 4 and 5 of MIS-0096 (now `problem`); MIS-0113 and MIS-0114 carry the rest. It runs after MIS-0114 (they share `run.rs`, `run/tests.rs`, `orchestrate.rs`, `read.rs` and test files, and the new tests here launch by hand through the helper MIS-0114 adds to `common.rs`) and after MIS-0092 (`orchestrate.rs`, `tests/cli/orchestrate_steward.rs`, `docs/getting-started.md`): the coder starts from the base once both are merged and reads their diffs first. It shares test files with MIS-0113 (independent): see Notes.

## Scope

**Out of scope.**
- NB-0226 (the NEEDS YOU count told by the `MIS-` prefix; a live session of another phase places a mission under RUNNING): its second point needs a placement rule for a session of another phase (a reviewer ending after its verdict) that no decision gives, and the first alone is a refactor with no observable result.
- The plain-form lines and JSON keys of every command, apart from the changes the milestones name: the plain form changes only with a decision (DEC-0041).
- `view`, `view --all` and `src/view/**`, `src/overview/**`: the view redesign (MIS-0100, MIS-0101, in another session) rewrites them and takes NB-0150 and NB-0151. NB-0203 closes `obsolete` without a change there.
- Other entity kinds' human `show`: they keep their detail line; the note names the mission's fields.

**Accepted risks.**
- The session log is written by whole line (milestone 1): a line still being written (a progress bar with no newline) reaches the log only at its newline, at 64 KiB, or when its stream closes. What `run` forwards to its own stdout and stderr stays by chunk, as it comes.
- `logs -f` stops on a stale session by the reader's clock (milestone 1), as `status` does: a reader whose clock is ahead of the session's host may stop following a session that still beats, the accepted skew of MIS-0020.
- Sessions recorded before milestone 2 have no round; for them the lineage keeps today's guess, with its NB-0222 weakness.
- NB-0221 was never reproduced: milestone 4 decides it with a test either way.

**Review focus.**
- A log line cut by the other stream, a line over 64 KiB, and `logs -f` on a stale session and on a running one (milestone 1).
- The lineage with a fallback fixer that recorded its round, and a record without `round` (milestone 2).
- One warning per drive and class of cause, and a new warning after a save that succeeded (milestone 3).
- The drive folder writable after a reviewer's session, and a fixer after a reviewer saving it (milestone 3).
- A refused launch never drawn as running, and a stop before any launch drawn with its history (milestone 4).

## Milestones

1. **The session log is written by whole line and `logs -f` ends, tests first.** The log (DEC-0038, both streams in arrival order, `Capture` and `copy` of `logs.rs`, exist) is written by whole line: a stdout line is never cut by a stderr write, a line over 64 KiB is written in 64 KiB pieces, and what is left without a newline is written when its stream closes (NB-0188). What `run` forwards to its own stdout and stderr stays by chunk. `logs -f` stops, after printing what remains, when the session is stale by `Session::state` (exists) or ended, exits 0, and on a stale one writes one warning naming the session (NB-0189); it reads and never writes, so it does not record the session lost (`run` does at its next launch). Tests first: unit tests in `logs/tests.rs` for a long stdout line written in pieces while stderr lines arrive, a last line with no newline, and a 200 KiB line whole and in order; end-to-end tests in `tests/cli/logs.rs` for a stale session (last heartbeat older than three intervals: lines printed, exit 0, one warning, within 5 s) and a running one (it still follows until the end). Closes NB-0188 and NB-0189.

2. **A session records its round and the coder's lineage uses it, tests first.** `Session` (model crate, `session.rs`) gains `round: Option<u8>`, absent from older records and not serialized when none, set through a builder beside `with_agent_session` (exists), so `Session::start` and `for_steward` give `None` and their callers do not change. `run` records the mission's round when the session starts. `in_lineage` and `resumable` in `run.rs` (exist) count a fixer session by its recorded round when it has one, by today's guess otherwise. `show --json SES-…` has `round`; the plain `show SES-…` gains a `round` line only when one is recorded (the documented rule of one line per field of its JSON); `list sessions` rows are unchanged. Tests first: model tests in `session/tests.rs` (round trip, a record without it still reads, none not serialized), unit tests in `run/tests.rs` (a merge round after round 3 resumes a fresh fallback fixer of round 2 that recorded its round, not an older coder session; a session with no round keeps today's guess), an end-to-end test in `run_resume.rs`. Closes NB-0222.

3. **One warning per cause and the drive folders given back, tests first.** A save refused again for the same drive with the same class of cause gives no new warning even when its text changes (another file list); the classes are the store error kinds that `save_failure` of `drive.rs` maps, a listing failure and a writer failure; after a save of that drive succeeds, a failure warns again (NB-0095; `save_warning` of `run.rs` exists). When a session ends, `run` makes each drive folder it fitted read-only writable again (`fit_folder` of the store exists), so the human finds it writable between sessions (NB-0227, second and third points). Tests first: unit tests in `run/tests.rs` for two refusals with two file lists (one warning), a refusal of another class (a second), and a refusal after a success (a new one); end-to-end tests in `run_sessions.rs`: the folder is read-only while a coder or fixer runs (observed by the agent, as `looked_at` does) and writable after `run` returned, and a fixer launched after a reviewer gets the folder writable and saves it. Closes NB-0095.

4. **The live screen draws only what changed, fits wide characters and tells a stop, tests first.** In `live.rs`, a frame equal to the last one drawn is not written again, and a line is cut by display columns (`unicode-width` 0.2 as a direct dependency in `Cargo.toml`, the version already in `Cargo.lock`), so a line of double-width characters never passes the terminal's width (NB-0201). In `orchestrate.rs`, a phase is drawn `● <role> running` only once its session is recorded, so a refused launch never shows it; a stop decided before any launch (a waiting question, a draft) draws the screen with the mission's history and the stop; a stop in the human form has one blank line before its `✗` line, as a success has before its `✓` line (NB-0228 first two points, NB-0227 first point; `history_of` and `redraw` exist). Tests first: unit tests of `render` and `Screen` in `live.rs`, and pseudo-terminal tests in `run_screen.rs` (`on_a_terminal` exists, 100 columns) for the refused launch, the stop before launch with history, the blank line, and `run MIS-0001 MIS-0002` showing each title line once in the frames of its mission; if the last fails, the cause is fixed and NB-0221 closes `fixed`, else it closes `obsolete` naming the test. Closes NB-0201, NB-0221, NB-0227 and NB-0228.

5. **Human `show` of a mission aligns its fields, tests first.** The human form of `show <MIS-ID>` prints `touches`, `lane`, `difficulty` and `model` as one row each, the name dimmed in a column as wide as `difficulty` plus two spaces, the value in normal text, touches separated by two spaces, as the prototype of DEC-0041 shows (the `board` screen); the plain and JSON forms are unchanged byte for byte (NB-0197). Tests first: a test in `tests/cli/read.rs` through `run_form` (exists) for the four rows with their values starting in one column, and the changed expectations of Notes. NB-0203 closes `obsolete`: MIS-0068 made `view --all` count `view`'s NEEDS YOU (`status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place` in `view/place_tests.rs`). NB-0212 closes `obsolete` with the line in Notes. Closes NB-0197, NB-0203 and NB-0212.

## Checklist

- [ ] An agent that writes a long stdout line in pieces while writing stderr lines leaves a log where every stdout line is whole; a last line with no newline is in the log after the session; a line of 200 KiB is in the log whole, in order, in pieces of at most 64 KiB. Shown by tests in `logs/tests.rs` and an end-to-end test.
- [ ] `logs -f` on a session with no end whose last heartbeat is older than three intervals prints its last lines and exits 0 within 5 s, with one warning naming the session; on a running session it still follows until the end; it writes nothing to the store. Shown by end-to-end tests in `tests/cli/logs.rs`.
- [ ] A session launched by `run` records the mission's round, and `show --json SES-…` has `round`; `list sessions` rows are unchanged; a session record without `round` still reads and serializes without it. With a merge round after round 3 and a fresh fallback fixer of round 2 that recorded its round, the merge round resumes that fallback, not an older coder session. Shown by unit tests in `session/tests.rs` and `run/tests.rs`, and an end-to-end test in `run_resume.rs`.
- [ ] A drive save refused at two scans with two different file lists gives one warning; refused for a cause of another class, a second warning; refused again after a save that succeeded, a new warning. Shown by unit tests in `run/tests.rs`.
- [ ] After a reviewer session in a mission's worktree, its drive folder is writable once `run` has ended; a fixer launched after a reviewer gets the folder writable and saves it; during a coder or fixer session the folder is read-only. Shown by end-to-end tests in `run_sessions.rs`.
- [ ] On the live screen, two redraws of an unchanged frame write the frame once; a log line of double-width characters drawn at 40 columns takes at most 40 columns. Shown by unit tests in `live.rs`.
- [ ] On a pseudo-terminal: a launch refused after the plan never shows `● coder running`; `run` on a mission whose coder waits for an answer draws the coder's ended phase and the stop; a stop has a blank line before its `✗` line; `run MIS-0001 MIS-0002` shows each mission's title line once in its frames. Shown by tests in `run_screen.rs`.
- [ ] Human `show MIS-0001` prints `touches`, `lane`, `difficulty`, `model` rows with their values starting in one column; plain and JSON `show` are byte for byte what they were. Shown by a test through `run_form` and the existing read tests.
- [ ] Each of the eleven notes in `touches` has `status` `fixed` or `obsolete` and `disposition` naming MIS-0115, and DEC-0053 for NB-0189 and NB-0203; NB-0226 is unchanged. Shown by `grep -H '^status\|^disposition'` over the twelve.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from those of the behaviours this mission changes (the drive folder given back at the end, the human `show` layout, the `round` line of a recorded session), each named in the report with its new result; the plain and JSON lines of every command other than those named are unchanged. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Start.** Start once MIS-0092 and MIS-0114 are merged, from the base, and read their diffs first. MIS-0092 changes `orchestrate.rs` and adds `tests/cli/orchestrate_steward.rs`; MIS-0114 changes `run.rs`, `orchestrate.rs` (the launch variable), `read.rs` and the launch calls of the `cli` tests, and adds the helper of `common.rs` through which a test launches `run --launch` by hand, which the new tests here use. If either settled a point here, close the note `obsolete` naming that mission and say so in the report. MIS-0090 and MIS-0091 are merged and settled none of the eleven notes.

**Why the context entries are there.** DEC-0053 answers NB-0189 (`logs -f` also stops when the session is lost by the rule that marks sessions lost) and NB-0203 (`view --all`'s `waiting` counts what `view` lists under NEEDS YOU); its other rows belong to MIS-0113 and MIS-0114. DEC-0038 says the log interleaves the two streams in arrival order, which writing by line keeps. DEC-0041 is the three forms and the prototype of the `board` screen that milestone 5 follows. DEC-0044 is the end of a session and its log in one write, which the log by line leaves as it is. `tests/cli/logs.rs` holds the bounded `wait` and the session fixtures; `tests/cli/run_screen.rs` the pseudo-terminal harness (`on_a_terminal`, which runs `run MIS-0001 <args>` on a terminal of 100 columns) that milestone 4 extends. DEC-0030 is decided here for NB-0203 (the overview's counts); no code of `src/overview/**` changes.

**Choices made by the author.**
- NB-0095: one warning per drive and class of cause, cleared by a successful save. Keyed on the text, a list of files that changes prints a line per scan; keyed on the drive alone, a new kind of refusal would be hidden.
- NB-0188 stays no trap: it is fixed by writing the log by whole line. Keeping stderr in a file of its own would break DEC-0038's one file in arrival order.
- NB-0189: `logs -f` reads and never writes, so it stops on staleness and does not record the session lost; `run` does that at its next launch.
- NB-0197: rows as in the prototype's `board` screen of DEC-0041 (`decided`, `touches` in a 96 px column). Other entity kinds keep their detail line: the note names the mission's fields.
- NB-0222: `round` follows the pattern of `agent_session`, an option added by a builder, so `Session::start`'s callers do not change and records of older binaries still read. The plain `show` of a session gains a `round` line by the documented rule "one line per field of its JSON"; `list` rows do not change.
- NB-0221 was never reproduced; a test of two missions decides it either way.
- NB-0212 closes with this line appended to its body: "Obsolete: the write-mission skill asks for complete touches and the implement-mission skill for buildable tests-first commits; no code defect (MIS-0115)."
- NB-0227 and NB-0228 close with milestone 4, the last to settle a point of each; milestone 3 settles the second and third points of NB-0227, and the note says so.
- Each milestone sets the status and disposition of the notes it closes, in its own commit.

**Existing code to reuse.** `Capture` and `copy` of `logs.rs`; `Session::state`, `with_agent_session`; `in_lineage`, `resumable` and `save_warning` of `run.rs`; `save_failure` of `drive.rs`; `fit_folder` of the store; `Screen`, `render` and `clip` of `live.rs`; `history_of` and `redraw` of `orchestrate.rs`; `on_a_terminal` of `tests/cli/run_screen.rs`; `run_form` of `common.rs`.

**Tests this mission makes false (DEC-0064).** Each is changed in the commit of the milestone that makes it false, with the new result below; the coder runs the whole `cli` target once at the end and names any other in the report.
- Milestone 3, the drive folder is writable again once a session ends: `tests/cli/run_sessions.rs::a_coder_or_a_fixer_session_finds_the_initiatives_drive_read_only_and_saves_nothing` (lines 1625 to 1630 assert the folder and `kept.md` read-only after `run` returned: the read-only state is observed by the fake agent while it runs, as `looked_at` does in the test near line 1815, and after the run both are writable) and the test near line 1805 (`assert!(all_readonly(&coders.join("coder.txt")))` and the read-only coders folder after the reviewer's run: now writable after it). `a_coder_launched_after_a_reviewer_gets_the_drive_writable_and_its_files_are_saved` (line 1481) and the `drive.rs` tests of restore access stay.
- Milestone 3, one warning per drive and class: no test asserts two warnings for one drive (`tests/cli/run.rs:1613` expects one line; `save_warning` has no unit test). Milestone 1, the log by whole line keeps `a_child_that_fills_both_pipes_is_not_blocked_and_all_is_kept` and `the_log_holds_both_streams_once_the_copy_finished` (`logs/tests.rs`) passing: they count bytes and lines, not chunk order.
- Milestone 2, `Session` gains `round`: the struct literal in the inline tests of `live.rs` (line 557) gains `round: None`; `Session::start` and `for_steward` give `None`. The plain `show SES-…` of a session gains a `round` line only when a round is recorded: `tests/cli/read.rs` lines 629 to 680 and `run_sessions.rs:208` filter lines or search for words, so they pass. Search: `git grep -n 'with_agent_session' -- crates` 10 hits in `run.rs`, `run/tests.rs`, `tests/cli/run_resume.rs:379` and the model's `session.rs` and its tests: callers that build a session through the builder, unchanged.
- Milestone 4, the live screen: no existing test draws the same frame twice and expects two writes (`git grep -n 'draw_frame' -- crates/minifactory-cli/src` 5 hits); `orchestrate.rs`'s `redraw` is the one place that draws `PhaseState::Running` before the session is read: the unit tests of `live.rs` at lines 753 to 863 build frames by hand and are unchanged.
- Milestone 5: `tests/cli/forms.rs::show_of_a_mission_in_the_human_form_is_the_board_then_its_fields` asserts the whole human text, with `touches: none` and `lane: full, difficulty: medium, model: sonnet` on two lines (lines 103 and 104): they become the four rows of the new layout, and the rest of the text stays. `read.rs:1543` (inline test of `src/read.rs`, `assert_eq!(line, "lane: none, difficulty: none, model: none")`) asserts the line `read.rs:698` builds: it follows the new rows. Search: `git grep -n 'difficulty: \|touches: ' -- crates` 3 hits outside `src/` code (`forms.rs` 2, `read.rs:1543`); the plain and JSON forms are asserted by `create.rs:411-449` and the plain-form test of `forms.rs`, which stay.

**Notes whose points are already settled or belong elsewhere.** NB-0228's third point (`checks::an_interrupt_just_after_a_check_ends` failing once under load) was fixed by MIS-0108 (NB-0304); only its first two points remain, and the note closes saying so. Do not touch that test.

**Files shared with other missions.** With MIS-0092 (runs first): `orchestrate.rs`, `orchestrate/tests.rs`, `docs/getting-started.md` (not touched here). With MIS-0114 (runs first): `run.rs`, `run/tests.rs`, `orchestrate.rs` and `read.rs` of `src/`, and `read.rs`, `run_resume.rs`, `run_sessions.rs` of `tests/cli/`. With MIS-0113 (independent): `logs.rs`, `run_resume.rs`, `run_screen.rs`, `run_sessions.rs` of `tests/cli/`: it changes their waits, this mission adds tests beside them; whichever merges second rebases and keeps both. MIS-0105 changes `docs/getting-started.md`; this mission does not touch it, nor `src/view/**`, `src/view.rs` or `src/overview/**`.

**Stop conditions.** If a test file must change for a reason outside the behaviours listed in the preserved-behaviour line, stop and say which. If the round cannot be recorded without a change to a file outside `touches`, stop. If a decision listed above looks wrong, stop and say so; do not edit it.
