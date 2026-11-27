+++
id = "MIS-0047"
title = "run, orchestrate and checks: a wait error is not a spawn error, a check keeps its own code, errors after the first read are stops, run's warnings print when they happen, its help says TERM stops it, and it warns of edits it did not make"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0017", "DEC-0020", "DEC-0021", "DEC-0023", "DEC-0025", "DEC-0026"]
context = ["CLAUDE.md", "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md", "work/decisions/DEC-0025-a-stopped-mission-is-held.md", "work/decisions/DEC-0020-run-saves-drives-when-writing-stops.md", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/tests/cli/agents.rs"]
touches = [
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/checks.rs",
  "crates/minifactory-cli/src/checks/tests.rs",
  "crates/minifactory-cli/src/merge.rs",
  "crates/minifactory-cli/src/merge/tests.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/output.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/tests/cli/checks.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "crates/minifactory-cli/tests/cli/run_questions.rs",
  "crates/minifactory-cli/tests/cli/orchestrate.rs",
  "crates/minifactory-cli/tests/cli/orchestrate_queue.rs",
  ".github/workflows/ci.yml",
]
drives = []
+++

## Objective

This is the hardening mission of triage group 4 (`work/notebook/TRIAGE-2026-11-27.md`, "run, orchestrate and checks"), with NB-0062 and NB-0093 added by the human's rulings of 2026-11-27. Each note below was checked against the code at commit `63ff5dc`, and again after MIS-0042 and MIS-0043 merged; none is fixed yet. Today:
- `session::spawn_and_wait` returns one `io::Error` for a spawn that failed and for a wait or stop that failed after a spawn. So `checks` reports a check it started as `not started`, and `run` says "cannot launch or wait for" (NB-0101, second half).
- An interrupted check that exited 0 shows `"code": 130` in the JSON of `checks` and `merge`. That is the code of the command, not the check's (NB-0101, first half).
- `Check` has public fields, and `run_all` writes `<name>.log` for any name it gets (NB-0102).
- In `orchestrate <MIS-ID>`, a refused worktree add, or a store that cannot be read after a session, ends the command with an error and no `stopped:` line (NB-0117).
- In the queue, `carry` ends the whole run with an error when the store cannot be opened or read after a stop. The per-mission summary is lost (NB-0130).
- `run` prints every warning only after the session ends: the planted `.minifactory/agent.toml` (NB-0066) and a drive save refused while the agent runs (NB-0095).
- A question whose ref cannot be read is skipped without a word (NB-0098).
- Two tests leave the save about 2 s of margin (NB-0094).
- One test is named for a tie it does not make (NB-0129).
- The Windows branch of `session.rs` and `run.rs` is compiled by no one (NB-0087).
- A shell starts a command run with `&` with INT ignored, and `run` leaves an ignored signal ignored, so `kill -INT` does not stop a backgrounded `run`; TERM does. No text of `run` says so: neither `run --help` (the doc comment of `Run` in `cli.rs`) nor any output of `run.rs` or `session.rs` says how to stop it (NB-0062).
- Edits a human left unsaved in a watched drive folder before `run` are committed by the session's end save, as the session's role, with no word (NB-0093).

After this mission each of these says what happened, `run --help` says TERM stops a backgrounded run, and CI compiles the Windows branch. The proof is the commands' output and JSON, read by the tests listed below.

## Scope

**Out of scope.**
- NB-0125 (the fake agent of `tests/cli/orchestrate.rs` writes two log formats). The note asks for one format "if the agent grows again". This mission adds one coder mode and no log. The two logs use two clocks (nanoseconds from `date`, clock ticks from `/proc`), so merging them is more than a format change. The note stays open.
- NB-0065, NB-0104, NB-0061 and NB-0049: decided since by DEC-0033, DEC-0034, DEC-0035 and DEC-0036, each for a mission of its own. The coder settles none of them.
- Treating INT apart for a backgrounded `run` (NB-0062's other option): the human ruled on 2026-11-27 to document TERM instead. Which signals `run` catches is unchanged.
- Refusing to launch over unsaved edits, or leaving them out of the end save (NB-0093's other options): the human ruled on 2026-11-27 for a warning. The end save is unchanged.
- `run::sessions`, and the skip of unreadable sessions in `Recorder::start`. `view/model.rs` calls `sessions`, and MIS-0043 changes the view. NB-0098 covers questions only.
- `orchestrate::questions_of`, which also skips unreadable questions. It feeds stop reasons that already have a fallback (`minifactory inbox`).
- The cause key of a save warning (NB-0095, second half): a refusal whose text changes still gives one line per distinct text. Accepted below.
- `--all-targets` in the Windows cross check. The store's tests use `std::os::unix` and do not build for Windows. Clippy for Windows fails on `set_readonly(false)` in `minifactory-store/src/drive.rs`, a file outside this mission.
- `main.rs` and `run/tests.rs`. The line printed while `run` works comes from `output.rs` (milestone 4); `run/tests.rs` is changed by MIS-0044. `cli.rs` changes only by the help paragraph of milestone 5.
- What happens to a process that was spawned and then not waited for. Today it is left as it is. This mission changes the words reported, not that behaviour.

**Accepted risks.**
- No input from outside reaches the wait-error arm of `run` and of `orchestrate`. These two arms are proven by the session unit test and by a `grep`, not by a binary test.
- A save refused again with a different text (another file list) prints one more line, as today.
- An unreadable question may still be the one the role waits for. `run` warns and launches: it cannot tell which mission or role a question it cannot read belongs to. Refusing every launch for one damaged ref would block all work.
- The Windows cross check compiles the binary and the libraries. Their tests and clippy are not run for Windows.

**Review focus.**
- A wait or stop error after a spawn that still reads `not started`, in `checks` or in `merge` (milestone 1).
- An interrupted check whose JSON `code` is still the command's, or a stop before a check starts that now shows a code (milestone 2).
- `orchestrate MIS-0009` (no such mission) turned into a stop instead of a refusal (milestone 3).
- A warning printed twice, or lost, when the launch fails after the session exists (the NB-0092 path in `run`) (milestone 4), or the unsaved-edits warning given for a folder equal to its last restore (milestone 5).
- Dead code on Windows silenced in a way that changes the Unix build (milestone 1).

## Milestones

1. **A wait error is told apart from a spawn error, and CI compiles the Windows branch, tests first.**
   `spawn_and_wait` and `spawn_and_wait_with` (exist in `session.rs`) return `Result<Ended, SessionError>`. `SessionError` is a new enum in `session.rs` with two variants:
   - `NotStarted(io::Error)`: nothing was spawned. This covers the listener, the handlers and `Command::spawn`.
   - `NotWaited(io::Error)`: the spawn succeeded, and a relay, a poll, a wait or a stop failed after it.

   It implements `Display` by hand (no new dependency). Both the Unix and the non-Unix `imp` follow this split. Every caller follows it:
   - `checks.rs` maps `NotStarted` to `Verdict::NotStarted` (exists). It maps `NotWaited` to a new `Verdict::Lost(String)`: JSON result `"lost"`, no `code`, text `<name> lost: <cause> (<s>s)`, not passed.
   - `merge.rs` gives `Lost` its own arm in each match on `Verdict`. A lost check is a failed check: the base is unchanged and the course is `Failed`.
   - `run.rs` says `cannot launch <program>: <cause>` with the fix `check command in <config path>` for `NotStarted`. It says `cannot wait for <program>: <cause>` with no fix for `NotWaited`. The session is still recorded `failed` in both cases.
   - `orchestrate.rs` says `cannot launch minifactory run: …` or `cannot wait for minifactory run: …`.

   A `#[cfg(test)]` seam makes the first poll after a spawn fail. It follows the pattern of the existing `before_handlers` hook. Tests written first:
   - a session unit test: `/no/such/program` gives `NotStarted`;
   - a session unit test: with the seam, a `sh` that touches a file gives `NotWaited`, and the file exists;
   - a `checks/tests.rs` test: with the seam, `run_all` gives `Lost`, does not run the next check, and `report` shows `lost`;
   - a `merge/tests.rs` test: a `Lost` outcome gives `Course::Failed`.

   `.github/workflows/ci.yml` gets a last step. It runs `rustup target add x86_64-pc-windows-gnu`, then `cargo check --workspace --target x86_64-pc-windows-gnu` with `RUSTFLAGS: -D warnings`. Today this check prints three dead-code warnings in `session.rs`: `GRACE`, `Ended::Interrupted` and `Raised::is_empty`. Remove them with `cfg` or `#[cfg_attr(not(unix), expect(dead_code, reason = "…"))]`, without changing the Unix build. If the target cannot be installed where you work, stop and say so in the report.

2. **An interrupted check keeps its own exit code, and only `parse` makes a check, tests first.**
   `Verdict::Interrupted` becomes `Interrupted { exited: Option<u8>, code: u8 }`:
   - `exited` is the check's own exit code (`exit_code` of its status). It is `None` when the check was stopped before it started.
   - `code` is the code the command ends with. Today's rule gives it: the signal's, else 1.

   The JSON `code` of an interrupted check is `exited`, in `checks` and in `merge`. The field is absent when `exited` is `None`. The exit code of `checks` and of `merge` stays `code`. The text line stays `interrupted`. Tests written first:
- through the binary, in `tests/cli/checks.rs`: a check that traps INT and exits 0, with `checks` sent INT, gives exit 130 and `"code": 0` in JSON;
- `an_interrupt_during_a_check_ends_the_run_with_the_checks_code` and `an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` still give 130 unchanged;
- `a_check_is_not_started_once_the_stop_says_so_and_ends_in_interrupted` in `checks/tests.rs` asserts `Interrupted { exited: None, code: 130 }`.

   The fields of `Check` lose `pub`. `run_all` checks every name with `valid_name` (exists) before it creates the log folder or runs anything. A bad name is refused with `cannot run the checks`, naming the check, and no check runs. Unit test in `checks/tests.rs`: `[valid "first" that touches a file, "../x"]` returns the failure, the file is absent, and nothing is written outside `.minifactory/checks/`.

3. **In `orchestrate`, an error after the first read is a stop, and the queue keeps its summary, tests first.**
   Today, `orchestrate <MIS-ID>` ends with an error when, after the mission was first read, one of these fails:
   - the worktree add;
   - opening or reading the store;
   - listing the sessions;
   - finding its own binary;
   - reading `/proc`;
   - launching or waiting for `minifactory run`.

   It now ends as a stop. The text is `stopped: <why>; next: <fix>`, and `<fix>` is `minifactory board <MIS-ID>` when the failure has no fix. Use `stop_of` (exists). The JSON holds `stop`, the exit code is 1, and the failure is the last line of stderr. When the watch has seen a signal, it is the interrupt stop, as `carry` already does.

   A failure of the first read stays the command's error. The existing test `a_mission_that_does_not_exist_is_refused` passes unchanged.

   In `carry`, when the store cannot be opened or read after a stop, the result is `Fate::NotHeld { reason, why }` (exists) and the queue goes on. `reason` is the flattened stop reason, and `why` is the error on one line.

   The fake agent of `tests/cli/orchestrate.rs` gets the coder mode `corrupt`. It points `refs/minifactory/missions/<its mission>` at a commit of an empty tree, the pattern of `tests/cli/agents.rs`, then exits 0. Tests through the binary, written first:
   - `corrupt` on `orchestrate MIS-0001` gives a stop that keeps the coder step;
   - a plain file at `Fx::worktree()` gives a stop whose reason names the worktree, with no session launched;
   - the queue, with `AGENT_CODER_1=corrupt` and a second ready mission, exits 1. It prints a summary line for each mission, and the JSON `missions[0].result` is `"not_held"`. This test also asserts MIS-0002's own summary line, whatever its fate.

   In `orchestrate_queue.rs`, rename `a_tie_on_validation_time_merges_the_lower_number_first` to `missions_validated_in_number_order_merge_in_number_order`. Add a comment that points to the unit test `a_tie_on_validation_time_goes_to_the_lower_number` for the tie.

   If MIS-0002 cannot be carried at all because of the damaged MIS-0001, say so in the report. Do not widen the mission.

4. **`run` prints each warning when it is first known, warns of an unreadable question, and the save tests wait for the ref, tests first.**
   `output.rs` gets a function that writes one line, `minifactory: <line>`, on stderr at once. As in `main.rs`, a failed write is dropped. During a launch, `run` prints each of these warnings that way, at the moment it is known, and never again at the end:
   - the planted configuration;
   - `not watched`;
   - `not saved by`;
   - `cannot record`;
   - `cannot read the questions`;
   - the new unreadable-question warning.

   The push warning stays at the end, where `finish` computes it. A dry run is unchanged.

   `questions` in `run.rs` keeps a listing failure as today's refusal. For an id whose read fails, the launch goes on, and `run` prints one line per question for the whole `run`. The line names the question id and `minifactory list questions`.

   Tests through the binary, written first:
   - with a planted configuration and an agent paused 30 s, the warning is read from `run`'s stderr while `run` has not exited;
   - the same for a refused save of `.env`;
   - in `run_sessions.rs`, a `.env` left in a restored drive folder before a launch whose command cannot be spawned: the end save is refused, and the `not saved by` line is on stderr exactly once, before the failure line;
   - with `refs/minifactory/questions/QST-0001` pointing at an empty-tree commit, `run` launches the agent, exits with its code, and names QST-0001 once on stderr.

   The fake agent's `AGENT_SAVED` (exists in `tests/cli/run.rs`) no longer sleeps 9 s. It polls every 0.2 s, for at most 30 s, for DRV-0001's content ref, and for the authority's too when `AGENT_AUTHORITY` is set, then lists as before. `a_refused_save_warns_once_and_keeps_the_agents_code` uses `AGENT_PAUSE` 9 instead of `AGENT_SAVED`. If a damaged question ref makes the session record refused, stop and say so in the report.

5. **`run --help` says TERM stops a backgrounded run, and `run` warns of edits it did not make, tests first.**
   The doc comment of `Run` in `cli.rs` (exists) gains a second paragraph, after an empty `///` line, so that clap shows it in `run --help` and the top-level `--help` keeps today's one-line summary: `To stop a run started in the background, send it TERM: a shell starts a background command with INT ignored, and run leaves an ignored signal ignored.`

   When the watch starts (`Recorder::watch` in `run.rs`, exists), for each watched drive whose folder exists, `run` compares the folder with the save it was restored at, with `drive::unsaved` and `drive::restored_at` (exist, `pub(crate)` in `drive.rs`, reuse). When they differ, it prints at once, through milestone 4's function, one line: `<DRV> holds changes never saved before <SES-ID>: <paths>; its end save records them as the <role>'s; minifactory drive status <DRV> lists them`. `<paths>` is the first three paths in the order `unsaved` gives, joined by `, `, then `and <N> more` when there are more. When either comparison fails, the line is `cannot tell whether <DRV> holds changes never saved: <cause>`, on one line. The launch goes on in both cases, and the end save is unchanged. A folder equal to its restore, a drive the role may not save, and a dry run print nothing new.

   Tests through the binary, written first:
   - in `tests/cli/run.rs`, a help test: `run --help` holds `TERM` and `INT ignored`, and `--help` does not hold `TERM`;
   - in `tests/cli/run.rs`, following `a_hangup_ignored_by_the_caller_stays_ignored_and_the_session_ends_by_itself` (exists): `run` started by `sh -c "trap '' INT; exec …"` with an agent paused 30 s is still running 1 s after INT, and exits within 10 s of TERM, its session read as ended;
   - in `tests/cli/run_sessions.rs`, a mission drive restored, then `b.md` written in its folder: `run` exits with the agent's code, stderr holds exactly one line naming the drive, `b.md` and `minifactory drive status`, and the end save holds `b.md`;
   - the same without `b.md`: no such line.

## Checklist

- [ ] `spawn_and_wait` with `/no/such/program` gives `SessionError::NotStarted`, and with the test seam a spawned `sh` gives `SessionError::NotWaited` after its file exists. Shown by two unit tests in `session.rs` that fail before the change.
- [ ] A check whose wait fails after its spawn gets `Verdict::Lost`. The next check does not run, the text is `<name> lost: …`, and the JSON result is `"lost"` with no `code`. Shown by a unit test in `checks/tests.rs`.
- [ ] `minifactory checks` with a program that does not exist still prints `not started` (existing `a_program_that_does_not_exist_is_not_started`, unchanged).
- [ ] A `Lost` outcome in a merge gives `Course::Failed` and moves no base. Shown by a unit test in `merge/tests.rs`.
- [ ] `run` with a command that cannot be spawned still says `cannot launch`, and the session ends `failed` (existing tests in `run_sessions.rs`, `run_push.rs`, `run_questions.rs`, unchanged). `grep -n "cannot wait for" crates/minifactory-cli/src/run.rs crates/minifactory-cli/src/orchestrate.rs` prints one line in each file.
- [ ] `RUSTFLAGS="-D warnings" cargo check --workspace --target x86_64-pc-windows-gnu` passes, and `ci.yml` runs it as its last step.
- [ ] `minifactory checks`, sent INT while a check that traps INT and exits 0 runs, exits 130, and its JSON gives that check `"code": 0` and `"result": "interrupted"`. Shown by a binary test in `tests/cli/checks.rs`.
- [ ] A check stopped before it starts has `exited: None` (`a_check_is_not_started_once_the_stop_says_so_and_ends_in_interrupted`, updated). Its JSON entry has no `code`, shown by a unit test of `report` in `checks/tests.rs`.
- [ ] `run_all` with `[first, "../x"]` refuses with `cannot run the checks`, runs neither check, and writes nothing. Shown by a unit test in `checks/tests.rs`. `grep -n "pub name\|pub command\|pub timeout_seconds" crates/minifactory-cli/src/checks.rs` prints nothing.
- [ ] `orchestrate MIS-0001` whose coder damages the mission's ref prints `stopped:` with a next command, exits 1, and with `--json` holds `stop` and the coder step. Shown by a binary test in `tests/cli/orchestrate.rs`.
- [ ] `orchestrate MIS-0001` with a plain file at the worktree path prints `stopped:` whose reason names the worktree, launches no session, and exits 1. Shown by a binary test.
- [ ] `orchestrate MIS-0009` (no such mission) is still one error line with nothing launched (existing `a_mission_that_does_not_exist_is_refused`, unchanged).
- [ ] The queue whose MIS-0001 coder damages its ref exits 1, prints a summary line for MIS-0001 (`not held`) and for MIS-0002, and its JSON has two entries with `missions[0].result == "not_held"`. Shown by a binary test in `orchestrate_queue.rs`.
- [ ] `a_tie_on_validation_time_merges_the_lower_number_first` no longer exists. `missions_validated_in_number_order_merge_in_number_order` does, with a comment that names the unit test of the tie.
- [ ] With a planted `.minifactory/agent.toml`, the warning is on `run`'s stderr while the agent still runs, and it appears once in the whole stderr. Shown by a binary test.
- [ ] With a `.env` written to a watched drive, the `not saved by` line is on stderr while the agent still runs, and it appears once. Shown by a binary test.
- [ ] A launch that fails after the session exists still prints the session's warnings before the failure (`a_launch_failure_prints_the_push_warning_with_it` in `run_push.rs`, unchanged). A new binary test, a `.env` in a watched drive and a command that cannot be spawned, shows the `not saved by` line exactly once, before the failure line.
- [ ] With an unreadable `QST-0001` ref, `run MIS-0001 coder` launches the agent, exits with the agent's code, and names `QST-0001` and `minifactory list questions` on exactly one stderr line. Shown by a binary test in `run_questions.rs`.
- [ ] The tests that use `AGENT_SAVED` pass with the agent waiting for the ref (at most 30 s), not a fixed 9 s sleep: `grep -n "sleep 9" crates/minifactory-cli/tests/cli/run.rs` prints nothing.
- [ ] `minifactory run --help` holds `TERM` and `INT ignored`, and `minifactory --help` holds no `TERM`. Shown by a binary test in `tests/cli/run.rs` that fails before the change.
- [ ] A `run` started with INT ignored and sent INT is still running a second later, and exits within 10 s of TERM with its session read as ended. Shown by a binary test in `tests/cli/run.rs`.
- [ ] A watched drive folder holding a file not in its last restore gives exactly one stderr line naming the drive, the file and `minifactory drive status`, while `run` exits with the agent's code and the end save holds the file; a folder equal to its restore gives no such line. Shown by binary tests in `tests/cli/run_sessions.rs` that fail before the change.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Parallel work

Checked against the `touches` of MIS-0044 to MIS-0048 as written on 2026-11-27. MIS-0041, MIS-0042 and MIS-0043 are merged. MIS-0042 changed `run.rs`, `tests/cli/run.rs` and `tests/cli/orchestrate.rs`; every name this mission relies on still exists there (`questions`, `finish`, `one_line`, `sessions`, `Recorder`, `stop_of`, `flat`, `Fate::NotHeld`, `interrupt_stop`, `carry`, `Fx::worktree`, `before_handlers`, and the tests named above). Order: MIS-0044, then MIS-0046, then this mission.

| Mission | Files shared with this one | Order |
| --- | --- | --- |
| MIS-0044 (ready) | `src/run.rs`: it drops `HumanForm::Mcp` from two patterns (`Models::entry`, `model_of`). It also changes `run/tests.rs` and `tests/cli/questions.rs`, which this mission does not touch. Its stricter model reads leave an empty-tree commit unreadable, which milestones 3 and 4 rely on. | MIS-0044 first. |
| MIS-0045 (ready) | No file. It changes `tests/cli/run_push.rs`, whose `a_launch_failure_prints_the_push_warning_with_it` this mission relies on unchanged. | Either order. If MIS-0045 merges first, that test is read as MIS-0045 left it. |
| MIS-0046 (ready) | `src/merge.rs`, `src/merge/tests.rs`. Milestone 1 adds `Lost` arms there, and milestone 2 changes the `Interrupted` arms. | MIS-0046 first: this mission's changes to `merge.rs` are a few arms, cheap to rebase. |
| MIS-0048 (ready) | `src/run.rs`: it changes which refs `run`'s pushes send. | This mission first. |

## Notes for the coder

- **Context.** `session.rs` and `orchestrate.rs` are in context because milestones 1 and 3 change contracts in them. `tests/cli/agents.rs` shows how a ref is damaged (`an_unreadable_decision_is_reported_and_the_accepted_still_written`). DEC-0026 bounds what changes on a signal: nothing here changes which signals are caught or relayed. DEC-0020 says a refused save "prints one warning": milestone 4 changes when it prints, not how many lines. DEC-0025 is where `NotHeld` comes from.
- **Choices made by the author:**
  - `Lost` is the name of a check that started and whose end is unknown. A session with no known end is already `lost`.
  - The JSON `code` of a check is always the check's own. The command's code is the process exit code.
  - `run` warns and goes on for an unreadable question (see Accepted risks).
  - The line printed while `run` works goes through `output.rs`, not `main.rs`, so that `main.rs` stays out of `touches`. The prefix `minifactory: ` is written in both places: accepted, for one line.
  - NB-0062: TERM is documented in `run --help` because no other text says how to stop `run` (searched: `cli.rs`, `run.rs`, `session.rs`, `orchestrate.rs`, `README.md`, `docs/`). A second paragraph keeps the top-level `--help` as it is.
  - NB-0093: the human ruled for a warning at the end save. Only the start of the watch can tell the changes that were there before the session from the agent's, so the warning is computed there and printed at once (milestone 4's rule); it says that the end save records them.
  - NB-0094 is fixed by waiting in the fake agent, as the note proposes, not by a longer sleep.
  - NB-0129 is a rename. A real tie needs two validations in the same second through the binary, which would be a flaky test.
- **Existing code to reuse:**
  - `stop_of`, `flat`, `Fate::NotHeld`, `interrupt_stop` (`orchestrate.rs`, exist);
  - `valid_name` (`checks.rs`, exists);
  - `one_line` (`run.rs`, exists);
  - the `before_handlers` seam (`session.rs`, exists);
  - `Fx::worktree` (`tests/cli/orchestrate.rs`, exists).

  A plain file at the worktree path is refused by the store with "it exists and is not a worktree of this repository" (`minifactory-store/src/worktree.rs`).
- **Verified at `63ff5dc`:** `cargo check --workspace --target x86_64-pc-windows-gnu` builds, with exactly the three warnings named in milestone 1. With `--all-targets` it fails in the store's tests.
- **Stop conditions:**
  - the Windows target cannot be installed;
  - a damaged question ref blocks the session record;
  - MIS-0002 cannot be carried because of the damaged MIS-0001.

  In each case say so in the report. Do not widen `touches`.
- **Notes:**
  - Settled here: NB-0062, NB-0066, NB-0087, NB-0093, NB-0094, NB-0095 (first half), NB-0098, NB-0101, NB-0102, NB-0117, NB-0129, NB-0130.
  - Left open: NB-0125, NB-0095 (second half), and NB-0065, NB-0104, NB-0061 and NB-0049, decided for missions of their own.
