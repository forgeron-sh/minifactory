+++
id = "MIS-0096"
title = "Hardening: `run`, sessions, logs, the live screen, `view` and `view --all` close twenty-two notebook notes"
status = "draft"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0003", "DEC-0026", "DEC-0030", "DEC-0034", "DEC-0038", "DEC-0040", "DEC-0041", "DEC-0044", "DEC-0053"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0053-answers-to-the-open-notebook-questions.md",
  "work/decisions/DEC-0044-a-session-end-and-its-log-are-one-write.md",
  "work/decisions/DEC-0038-a-session-leaves-a-log-the-human-can-follow.md",
  "work/decisions/DEC-0041-each-reader-gets-its-own-output.md",
  "crates/minifactory-cli/tests/cli/logs.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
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
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/failure.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/milestone.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/app.rs",
  "crates/minifactory-cli/src/view/draw.rs",
  "crates/minifactory-cli/src/view/draw_tests.rs",
  "crates/minifactory-cli/src/view/model.rs",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/screen.rs",
  "crates/minifactory-cli/src/overview/screen_tests.rs",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/instructions/coder.md",
  "crates/minifactory-cli/Cargo.toml",
  "crates/minifactory-cli/tests/cli/*.rs",
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/session/tests.rs",
  "crates/minifactory-store/src/hash.rs",
  "crates/minifactory-store/src/lib.rs",
  "Cargo.lock",
  "docs/getting-started.md",
  "instructions/VERSION",
  "instructions/CHANGELOG.md",
  "work/notebook/NB-0095-save-warnings-are-shown-only-when-run-ends.md",
  "work/notebook/NB-0146-four-signal-tests-failed-once-under-load.md",
  "work/notebook/NB-0150-the-overview-terminal-wiring-has-no-pty-test.md",
  "work/notebook/NB-0151-an-opened-project-footer-says-q-quit.md",
  "work/notebook/NB-0167-the-sweep-s-quiet-grace-has-no-test.md",
  "work/notebook/NB-0183-signal-tests-failed-once-under-load.md",
  "work/notebook/NB-0184-tests-written-is-accepted-with-no-commit.md",
  "work/notebook/NB-0188-the-log-can-cut-a-json-line.md",
  "work/notebook/NB-0189-logs-follow-never-ends-on-a-killed-run.md",
  "work/notebook/NB-0191-run-launch-still-launches-one-session.md",
  "work/notebook/NB-0193-a-mid-run-validation-test-waits-without-bound.md",
  "work/notebook/NB-0195-small-output-defects-of-the-new-surface.md",
  "work/notebook/NB-0197-human-show-fields-not-in-columns.md",
  "work/notebook/NB-0199-a-malformed-identifier-exits-1.md",
  "work/notebook/NB-0201-the-live-screen-edges.md",
  "work/notebook/NB-0203-view-all-waiting-leaves-out-missions-ended-mid-way.md",
  "work/notebook/NB-0212-mission-touches-and-unbuildable-commits.md",
  "work/notebook/NB-0213-the-end-may-wait-ten-seconds-behind-the-lock.md",
  "work/notebook/NB-0221-run-prints-a-mission-title-twice.md",
  "work/notebook/NB-0222-a-session-does-not-record-its-round.md",
  "work/notebook/NB-0227-mis-0072-leftovers.md",
  "work/notebook/NB-0228-mis-0073-leftovers.md",
]
drives = []
+++

## Objective

Twenty-two notes of `work/notebook/` describe weak spots around `run`, its sessions and logs, the live screen, `view`, `view --all` and the command line: tests that wait without a deadline and fail under load, behaviours with no test (the sweep's quiet grace, the end that falls back without its log, the overview's terminal wiring), small output defects, and the questions DEC-0053 answered (NB-0184, NB-0189, NB-0191, NB-0199, NB-0203 and the signal tests). After this mission each of them is fixed, proven by a test, or closed as obsolete with its reason, and its note says so. The reviewer observes it through the commands' output in each form, the pseudo-terminal tests, and the note files. This mission runs after MIS-0090, MIS-0091 and MIS-0092, which change `run.rs` and `orchestrate.rs`: the coder starts from the base once they are merged and rebases on them, not on the commit this mission was written at.

## Scope

**Out of scope.**
- NB-0186 (abandoning a `running` mission): DEC-0040 lets a human abandon any open mission with no live session, which MIS-0061 built and `tests/cli/abandon.rs` asserts; DEC-0053 answers "draft, ready, held or problem; a running mission is held first" without saying it amends DEC-0040. The human settles the contradiction first; this mission does not touch `mission abandon`.
- NB-0187 (a background descendant loses its output): what `run` does with a descendant that outlives its agent (wait for it, stop it, or keep forwarding) is a design no decision settles.
- NB-0226 (the NEEDS YOU count told by the `MIS-` prefix; a live session of another phase places a mission under RUNNING): its second point needs a placement rule for a session of another phase (a reviewer ending after its verdict) that no decision gives, and the first alone is a refactor with no observable result.
- The plain-form lines and JSON keys of every command, apart from the changes the milestones name: the plain form changes only with a decision (DEC-0041).
- `run --launch` launched by `orchestrate` from a non-Unix system checking its parent: see Accepted risks.
- Changing `mission abandon`, `mission resolve`, `implementation-done`, the store's lock or its 10 s wait.

**Accepted risks.**
- A caller that sets `MINIFACTORY_LAUNCHED_BY` to its own process id on purpose passes the refusal of milestone 2: the check stops a hand launch by mistake, not a forger, and every launch still goes through the turn and role checks of `run`. On a system without Unix process ids the variable's presence alone is checked.
- The session log is written by whole line (milestone 3): a line still being written (a progress bar with no newline) reaches the log only at its newline, at 64 KiB, or when its stream closes. What `run` forwards to its own stdout and stderr stays by chunk, as it comes.
- `logs -f` stops on a stale session by the reader's clock (milestone 3), as `status` does: a reader whose clock is ahead of the session's host may stop following a session that still beats, the accepted skew of MIS-0020.
- Sessions recorded before milestone 3 have no round; for them the lineage keeps today's guess, with its NB-0222 weakness.
- A flaky test that does not fail in the load runs of milestone 1 keeps only its deadline: a cause that never shows cannot be fixed.

**Review focus.**
- A wait with no deadline left in the files of milestone 1, or a deadline that hides a failure by being raised where the test asserts a duration (milestone 1).
- `run --launch` refused by hand and accepted from `run` and `orchestrate`, for each role (milestone 2).
- A malformed identifier exits 2 in every command that reads one through the two parsers, and a missing well-formed one still exits 1 (milestone 2).
- `milestone tests-written` with a modified, an untracked and a committed file, and with an empty directory (milestone 2).
- A log line cut by the other stream, and `logs -f` on a stale session (milestone 3).

## Milestones

1. **Every waiting test has a deadline and keeps its output, and the load failures are found or ruled out, tests first.** One helper in `tests/cli/common.rs` waits for a spawned child with a deadline; on expiry it kills the child and its process group when it leads one, and panics with the test's label and the stdout and stderr read so far (the pattern of `wait` in `tests/cli/logs.rs`, exists). In `checks.rs`, `logs.rs`, `merge.rs`, `orchestrate.rs`, `orchestrate_queue.rs`, `run.rs`, `run_detached.rs`, `run_push.rs`, `run_resume.rs`, `run_screen.rs`, `run_sessions.rs` and `view.rs` of `tests/cli/`, every wait on a spawned child goes through it, and every polling loop has a deadline; the stand-in agents' loops that wait on a file (the `gate` loop of `orchestrate.rs`) exit with code 99 after 60 s. A poll's deadline may rise to 60 s; a duration the test asserts as behaviour (`waited < 1 s`) stays as it is. Then run the whole `cli` test target three times with `nproc` busy loops (`yes > /dev/null`) beside it, outputs kept in `notes/load-runs/`; for each test that fails, name its cause in the notes and fix it without weakening an assertion. Also: a unit test of `sweep` in `session.rs` with injected probes, as `stop` takes them (exists), where an adopted child appears after the group has been quiet for less than the grace and is stopped; it fails with the wait made zero (NB-0167). An end-to-end test in `run_sessions.rs` holds the store lock through the agent's exit (the pattern of `run_records_heartbeats_while_another_process_holds_the_lock_and_its_end_after`, exists): the end is recorded alone, `Exited`, no log ref, one warning naming the log, within 20 s (NB-0213). Closes NB-0146, NB-0167, NB-0183, NB-0193, NB-0213.

2. **The command line says what it means: usage, identifiers, `--launch`, dry runs and `tests-written`, tests first.** A clap error for a missing argument keeps its names on its one line (`run` alone names `<MIS-ID>`), in `failure.rs`. `shown::parse` and `shown::parse_any` (exist) give a usage error, exit 2, for a malformed identifier, and `list <kind> --mission` with a malformed one too; a well-formed identifier that names nothing still exits 1. `list <kind> --mission <MIS-ID>` on a mission that does not exist exits 1 with `shown::missing`'s failure instead of `none <kind>`. `run --dry-run` of a `done` mission whose branch is merged prints `already-merged <MIS-ID>` (JSON `{ "mission", "phase": null, "already_merged": true }`), exit 0, as `merge` says it. `run --launch` refuses, exit 3, before reading the store, unless `MINIFACTORY_LAUNCHED_BY` holds its parent's process id; `orchestrate.rs` sets it on the `run` it spawns, and `run --launch` removes it from the agent's environment; tests that launch by hand set it through one helper of `common.rs`. `milestone tests-written` refuses, exit 1, writing nothing, when a file it would hash is untracked or differs from `HEAD`, naming the first such path, and when the paths given hold no file; the check sits beside `Store::content_hash` in `hash.rs`. `crates/minifactory-cli/instructions/coder.md` says to commit the tests before `tests-written`; `instructions/VERSION` becomes 2.0.1 with a CHANGELOG entry. In `docs/getting-started.md`, the `notebook` row lists `no drive named <name>; a human creates it: <command>` and the `run` row `already-merged <id>` for a dry run, and the doc of `view::model::detail` says a mission's detail is the board part of `show`, under 100 columns. Closes NB-0184, NB-0191, NB-0195, NB-0199.

3. **Sessions and logs: one warning per cause, logs by line, `logs -f` ends, a session knows its round, drives are given back, tests first.** A save refused again for the same drive with the same class of cause gives no new warning even when its text changes (another file list); the classes are the store error kinds `save_failure` maps in `drive.rs`, a listing failure and a writer failure; after a save of that drive succeeds, a failure warns again (NB-0095). The session log is written by whole line: a stdout line is never cut by a stderr write, a line over 64 KiB is written in 64 KiB pieces, and what is left without a newline is written when its stream closes (NB-0188). `logs -f` stops, after printing what remains, when the session is stale by `Session::state` (exists) or ended, exits 0, and on a stale one writes one warning naming it (NB-0189). `Session` gains `round: Option<u8>`, absent from older records and not serialized when none, set through a builder beside `with_agent_session` (exists); `run` records the mission's round at start, and the coder's lineage counts a fixer session by its recorded round when it has one, by today's guess otherwise (NB-0222). When a session ends, `run` makes each drive folder it fitted writable again, so the human finds it writable between sessions; a run test shows a fixer after a reviewer gets a writable drive (NB-0227, its second and third points). Unit tests in `run/tests.rs`, `logs/tests.rs` and `session/tests.rs`, end-to-end in `run_sessions.rs`, `run_resume.rs` and `logs.rs`.

4. **The live screen draws only what changed, fits wide characters, and tells a stop, tests first.** In `live.rs`, a frame equal to the last one drawn is not written again, and a line is cut by display columns (`unicode-width` 0.2 as a direct dependency, the version already in `Cargo.lock`), so a line of double-width characters never passes the terminal's width (NB-0201). In `orchestrate.rs`, a phase is drawn `● <role> running` only once its session is recorded, so a refused launch never shows it; a stop decided before any launch (a waiting question, a draft) draws the screen with the mission's history and the stop; and a stop in the human form has one blank line before its `✗` line, as a success has before its `✓` line (NB-0228, its first two points; NB-0227, its first). A pseudo-terminal test in `run_screen.rs` runs `run MIS-0001 MIS-0002` and checks each title line appears once in the frames of its mission; if it fails, the cause is fixed and NB-0221 closes `fixed`, else it closes `obsolete` naming the test (NB-0221). Unit tests of `render` and `Screen` in `live.rs`; pseudo-terminal tests in `run_screen.rs` for the refused launch, the stop before launch with history, and the blank line. Closes NB-0201, NB-0221, NB-0227, NB-0228.

5. **`view --all` is tested on a terminal, an opened project's footer says `q back`, and human `show` aligns its fields, tests first.** A pseudo-terminal test in `tests/cli/overview.rs` of `view --all` with one project, reusing the harness of `tests/cli/view.rs`'s `pty` module (exists; shared within the test crate if needed): Enter opens the project, Ctrl-C there returns to the overview with its confirmation shown, `y` exits 0; Ctrl-C twice exits 0; TERM exits 143; each leaves the terminal in canonical mode with echo, the alternate screen left once (NB-0150). In an opened project the footer reads `q back`; `view` alone still reads `q quit` (NB-0151). The human form of `show <MIS-ID>` prints `touches`, `lane`, `difficulty` and `model` as one row each, the name dimmed in a column as wide as `difficulty` plus two spaces, the value in normal text, touches separated by two spaces, as the prototype of DEC-0041 shows; the plain and JSON forms are unchanged byte for byte (NB-0197). NB-0203 closes `obsolete`: MIS-0068 made `view --all` count `view`'s NEEDS YOU (`status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place` in `view/place_tests.rs`). NB-0212 closes `obsolete` with the line given in Notes. Draw tests in `view/draw_tests.rs`, a test in `tests/cli/read.rs` through `run_form`.

## Checklist

- [ ] In the twelve test files named in milestone 1, no `wait()`, `wait_with_output()` or `output()` on a spawned child remains outside the shared helper, and every polling loop has a deadline; the `gate` stand-in exits 99 after 60 s. Shown by `grep -n "wait_with_output()\|\.wait()" ` over those files, listed in the report with its output, and by a test of the helper that kills a child which sleeps forever and panics with its captured output.
- [ ] The three load runs of milestone 1 are in `notes/load-runs/`; each test that failed in one has its cause and its fix in the notes, and no assertion of a duration was raised. Shown by the notes and `git diff` of those files.
- [ ] `sweep` waits its grace before returning when the group is not empty and no adopted child is found yet, and stops a child adopted during that wait. Shown by a unit test that fails with the wait made zero.
- [ ] With the store lock held through the agent's exit and past 10 s, `run` records the end `Exited` with no log ref and one warning naming the log, in under 20 s. Shown by an end-to-end test in `run_sessions.rs`.
- [ ] `run` with no identifier exits 2 with one line naming `<MIS-ID>`; `show`, `log`, `logs`, `diff`, `worktree` and `run` with `nonsense`, and `show` and `run` with `MIS-9`, exit 2 with one line; `show MIS-0042` on a repository without it still exits 1; `list sessions --mission nonsense` exits 2 and `list sessions --mission MIS-0042` exits 1 naming `MIS-0042`. Shown by end-to-end tests in `tests/cli/exit_codes.rs`.
- [ ] `run --dry-run MIS-0001` on a done mission whose branch is merged prints `already-merged MIS-0001`, its JSON has `already_merged` true and `phase` null, it exits 0 and launches nothing. Shown by an end-to-end test.
- [ ] `run MIS-0001 --launch <role>` by hand, without the variable and with it set to a process id that is not the parent's, exits 3 with one line naming `minifactory run MIS-0001 --step`, for `coder` and `reviewer`, and writes nothing (`state_of` unchanged); `run` and `orchestrate` still launch each phase as before; the agent's environment holds no `MINIFACTORY_LAUNCHED_BY`. Shown by end-to-end tests and the existing `run` and `orchestrate` tests passing.
- [ ] `milestone tests-written` with a test file that is untracked, and with a committed file modified in the working tree, exits 1 naming that file and writes nothing; with a directory holding no file, exits 1 and writes nothing; with the files committed and unchanged, records the hash as before. Shown by end-to-end tests in `tests/cli/coder.rs`.
- [ ] The coder's instructions put `git commit` of the tests before `tests-written`; `instructions/VERSION` is `2.0.1` and `CHANGELOG.md` has its entry; `minifactory instructions coder` prints the new order. Shown by the instructions test in `instructions.rs` and `git diff`.
- [ ] A drive save refused at two scans with two different file lists gives one warning; refused for a cause of another class, a second warning; refused again after a save that succeeded, a new warning. Shown by unit tests in `run/tests.rs`.
- [ ] An agent that writes a long stdout line in pieces while writing stderr lines leaves a log where every stdout line is whole; a last line with no newline is in the log after the session; a line of 200 KiB is in the log whole, in order. Shown by tests in `logs/tests.rs` and an end-to-end test.
- [ ] `logs -f` on a session with no end whose last heartbeat is older than three intervals prints its last lines and exits 0 within 5 s, with one warning naming the session; on a running session it still follows until the end. Shown by end-to-end tests in `tests/cli/logs.rs`.
- [ ] A session launched by `run` records the mission's round, and `show --json SES-…` has `round`; `list sessions` rows are unchanged; a session record without `round` still reads. With a merge round after round 3 and a fresh fallback fixer of round 2 that recorded its round, the merge round resumes that fallback, not an older coder session. Shown by unit tests in `session/tests.rs` and `run/tests.rs`, and an end-to-end test in `run_resume.rs`.
- [ ] After a reviewer session in a mission's worktree, its drive folder is writable once `run` has ended; a fixer launched after a reviewer gets the folder writable and saves it. Shown by end-to-end tests.
- [ ] On the live screen, two redraws of an unchanged frame write the frame once; a log line of double-width characters drawn at 40 columns takes at most 40 columns. Shown by unit tests in `live.rs`.
- [ ] On a pseudo-terminal: a launch refused after the plan never shows `● coder running`; `run` on a mission whose coder waits for an answer draws the coder's ended phase and the stop; a stop has a blank line before its `✗` line; `run MIS-0001 MIS-0002` shows each mission's title line once in its frames. Shown by tests in `run_screen.rs`.
- [ ] On a pseudo-terminal, `view --all`: Enter, Ctrl-C, then `y` exits 0; Ctrl-C twice exits 0; TERM exits 143; each leaves the terminal canonical with echo and the alternate screen left once. Shown by tests in `tests/cli/overview.rs`.
- [ ] The footer of a project opened from `view --all` reads `q back` and not `q quit`; the footer of `view` reads `q quit`, in the list and in a detail. Shown by draw tests.
- [ ] Human `show MIS-0001` prints `touches`, `lane`, `difficulty`, `model` rows with their values starting in one column; plain and JSON `show` are byte for byte what they were. Shown by a test through `run_form` and the existing read tests.
- [ ] Each of the twenty-two notes in `touches` has `status` `fixed` or `obsolete` and `disposition` naming MIS-0096, and DEC-0053 for NB-0146, NB-0183, NB-0184, NB-0189, NB-0191, NB-0193, NB-0199 and NB-0203; NB-0186, NB-0187 and NB-0226 are unchanged. Shown by `grep -H '^status\|^disposition'` over those files.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from those of the behaviours this mission changes (exit 2 for a malformed identifier, committed tests before `tests-written`, the launch variable, the waits of milestone 1, the human `show` layout), each change named in the report. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Start.** MIS-0090, MIS-0091 and MIS-0092 change `run.rs` and `orchestrate.rs`. Start once they are merged, from the base, and read their diffs first. If one of them already settled a point here, close its note `obsolete` naming that mission and say so in the report.

**Why the context entries are there.** DEC-0053 is the answer to six of these notes. DEC-0044 is the end and its fallback milestone 1 tests. DEC-0038 says the log interleaves the two streams in arrival order, which writing by line keeps. DEC-0041 is the three forms, and why plain lines change only where named. `tests/cli/logs.rs` holds the bounded wait to generalise; `tests/cli/view.rs` the pseudo-terminal harness milestone 5 reuses; `tests/cli/run_screen.rs` the one milestone 4 extends.

**Choices made by the author.**
- NB-0095: one warning per drive and class of cause, cleared by a successful save. Keyed on the text, a list of files that changes prints a line per scan; keyed on the drive alone, a new kind of refusal would be hidden.
- NB-0188 stays no trap: it is fixed by writing the log by whole line. Keeping stderr in a file of its own would break DEC-0038's one file in arrival order.
- NB-0189: `logs -f` reads and never writes, so it stops on staleness and does not record the session lost; `run` does that at its next launch.
- NB-0191: the parent's process id in a variable, because `run --launch` has no other way to know who started it without a new channel, and the hidden form must keep working from `run` and `orchestrate`.
- NB-0184: committed means the blob at `HEAD` for the same path equals the working tree's, so a commit that is then modified is refused. `implementation-done` is unchanged: DEC-0053 names `tests-written` only.
- NB-0197: rows as in the prototype's `board` screen of DEC-0041 (`decided`, `touches` in a 96 px column). Other entity kinds keep their detail line: the note names the mission's fields.
- NB-0222: `round` follows the pattern of `agent_session`, an option added by a builder, so `Session::start`'s callers do not change and records of older binaries still read. The plain `show` of a session gains a `round` line by the documented rule "one line per field of its JSON"; `list` rows do not change.
- NB-0221 was never reproduced; a test of two missions decides it either way.
- NB-0212 closes with this line appended to its body: "Obsolete: the write-mission skill asks for complete touches and the implement-mission skill for buildable tests-first commits; no code defect (MIS-0096)."
- Each milestone sets the status and disposition of the notes it closes, in its own commit.

**Existing code to reuse.** `wait` of `tests/cli/logs.rs`; `stop` of `session.rs` and its injected closures; `Failure::usage_error`, `shown::missing`; `merge.rs`'s `already_merged` wording; `Store::content_hash`; `Capture` and `copy` of `logs.rs`; `Session::state`, `with_agent_session`; `in_lineage` and `resumable` of `run.rs`; `fit_folder` of the store; `Screen`, `render` and `clip` of `live.rs`; `history_of` of `orchestrate.rs`; the `pty` module of `tests/cli/view.rs`; `run_form` of `common.rs`.

**Stop conditions.** If a load run of milestone 1 shows a failure whose cause is in the product, not the test, and the fix is outside `touches`, stop and say so. If the committed check of milestone 2 needs a store change beyond `hash.rs` and `lib.rs`, stop. If a test file must change for a reason outside the five behaviours listed in the preserved-behaviour line, stop and say which. If a decision listed above looks wrong, stop and say so; do not edit it.
