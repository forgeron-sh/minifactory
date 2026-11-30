# Report, MIS-0061

Complete: 4 of 4 checklist lines covered; format, lint and tests pass on 6caa8ed.

One point is outside the mission and one reading of the mission is not the literal one; both are first below.

- **A file outside `touches`.** `crates/minifactory-store/src/group.rs` got one arm (`MissionEvent::Abandoned` in `advanced`, which lists the events that need a complete board). The enum in `minifactory-model` has to gain the variant (milestone 4), and the store matches it exhaustively, so the workspace does not compile without that arm. No other file outside `touches` changed.
- **`show <MIS-ID>` is the board, then more.** The mission says `show` of a mission prints what `board` printed. The coder, reviewer and author instructions read the objective, checklist and `touches` with `show <MIS-ID>`, and the board holds none of them. So `show` prints the board exactly as it was printed, then what `show` printed of the mission before (touches, lane line, body, links); with `--json` it is the board's keys plus the old keys. If a reviewer wants the literal reading, delete `board_then_entity` in `read.rs`; the body then has no command that prints it, and `instructions/*.md` need another way to say where to read it.

## What was built

1. **`run` and `--step`.** `orchestrate::carry_missions` carries each mission in order (`Carry`), reusing `drive`; `drive_step` takes one phase and says what follows (`Next::Step` or `Next::Human`); `dry_run_of` prints the next phase's command or `minifactory merge <id>`. A stop ends the run. The session itself is started as a child, `minifactory run <MIS-ID> --launch <ROLE>`, a hidden option (with a hidden `--lane`) that is the single-session launcher's entry; `run <MIS-ID> <role>` and `orchestrate <MIS-ID>` are gone. Usage errors exit 2.
2. **`orchestrate`.** No mission; `queue::next` and `next_of` read the store again after each mission, and a mission the run carried is never carried again.
3. **`status`, `show`, `view --all`, `answer`.** `inbox.rs` became `status.rs` and ends with `N running, M queued; minifactory view`; `board` is gone; `overview` is `view --all`; `question answer` is `answer`. The instruction texts and every command string in `src/` were renamed.
4. **`abandon`, `accept`.** `MissionEvent::Abandoned`, `Declaration::Abandon`, `MissionStep::Abandoned`; `mission abandon`; `agents::write_main` called after the decision is recorded.
5. **`list`.** `--state`, `--mission`, JSON lines (`Output::with_json_lines`).
6. **Help.** `help.rs` holds the circles in one table and builds the top-level template; a test keeps the table in step with the commands.
7. **Docs.** `docs/getting-started.md` (sections 4, 5, 6 and a new 7, Repair) and `README.md`.

## Checklist, line by line

| Line | Tests | Variants covered | Evidence |
| --- | --- | --- | --- |
| No removed name is left in `src/`, `instructions/`, the guide or the README, except in a test that checks it is refused | `status.rs::the_removed_names_are_refused` (board, inbox, overview, question answer: exit 2), `run_missions.rs::the_old_forms_are_refused` (`run MIS-0001 coder`), `orchestrate_queue.rs::orchestrate_takes_no_mission`, `read.rs::list_filters_by_state` (`--where`), the embedded-texts test in `instructions.rs` | each removed form | `grep` for `minifactory (board\|inbox\|overview)`, `question answer`, `orchestrate <`, `run <MIS-ID> <role>`, `--where` over the four places returns nothing; remaining `board` is the name of a Rust type and of a word in comments |
| Exhaustive matches on project enums, no `_` on `Command` | none (a rule) | `Command::writes`, `execute` (the `View` arms are `all: true` and `all: false`), `human_turn`, `links_to_mission`, `abandon` arms in the model | `grep -n "_ =>"` in `main.rs`, `cli.rs`, `orchestrate.rs`, `read.rs`, `status.rs`, `help.rs`, `mission.rs`: the clap `ErrorKind` match in `usage` (clap's enum, already there), a slice pattern `[id] / _` on the ids of `run --launch`, and `read.rs:554`, already there |
| `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` | all | | next section |
| `report.md` | this file | | |

Per milestone (tests file and what each covers):

| Milestone | Tests |
| --- | --- |
| 1 | `run_missions.rs` (15): `--step` coder, reviewer, merge; fixer on a fix round; resume of a coder under way; human's command next; JSON; session that does not move the mission; draft; exactly one MIS-ID (0 and 2 ids exit 2); two missions in the order given; a stop on the first ends the run; JSON of several; `--dry-run` for coder, merge and a stop. The 40 call sites of the old `run <MIS-ID> <role>` are on `run <MIS-ID> --launch <role>`, and the 25 tests of `orchestrate.rs` run `run <MIS-ID>` |
| 2 | `queue/tests.rs` (5 `next_*`), `orchestrate_queue.rs::a_mission_validated_while_the_run_goes_is_carried_too` (a gated coder, MIS-0002 validated during MIS-0001), `a_mission_a_stop_left_ready_is_not_carried_again` |
| 3 | `status.rs::status_ends_with_one_line_counting_running_and_queued_missions` (none; one running and two queued), `read.rs::show_of_a_mission_prints_its_board_first`; the renamed `board`, `inbox`, `overview` and `question answer` tests; `view/act_tests.rs` runs `answer` |
| 4 | `flow/tests.rs` (5): each of draft, ready, running rounds 0 and 1, review, held, problem accepted; done and abandoned refused with nothing changed; an abandoned mission takes no other step; `resolve` keeps its rules; names and round trip. `abandon.rs` (7): each state, done and abandoned refused, JSON, every agent role refused, a live session refuses naming the session and `minifactory logs MIS-0003`, ended, silent and other-mission sessions do not, unknown mission. `agents.rs` (4): `accept` writes the file in the main tree and says to commit it, from a mission worktree, a write failure is a warning and the decision is accepted, `reject` and `propose` write none |
| 5 | `read.rs` (3): `--state` on four types, `--mission` on milestones and fixes, refusal for missions, decisions and drives, JSON lines for several, one and none, strays on stderr; `questions.rs` and `sessions.rs` converted, plus `sessions.rs::mission_keeps_the_sessions_of_that_mission` |
| 6 | `help.rs` (7) and `help.rs` unit tests (3): order and headings, no hidden command listed, agent first for each role, exit codes last, hidden commands answer `--help` and run, usage errors exit 2 |
| 7 | the embedded-texts test, the grep above |

## Commands on the final commit

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | 0 failed: minifactory-cli unit 355, `tests/cli` 538 (1 ignored, as before), model 283, store 277, doc 1 and 2 |
| The concurrency and signal tests (`race`, `orchestrate`, `orchestrate_queue`, `run_detached`, `run_missions`), three runs in a row | 65 tests each run, 0 failed in all three |

## Tests run against the code before the change

Not applicable: no test here guards a fix. The new tests of milestones 1 to 6 were run before their code and failed for the reason of their row (for milestone 1 the commit `b9fa433` runs on the old binary only through the existing tests; the new ones were written against the form that did not yet exist and passed once it did). Three new tests pass without their code, by design, since they guard behaviour kept: `run_missions::the_old_forms_are_refused` (`coder` is no mission id), `help::a_hidden_command_still_answers_help_by_name` and `a_usage_error_exits_2` for the commands that already did.

## Commits that changed tests

Assertions changed, each for a reason in the mission:

- Parse errors asserted exit 1 and now exit 2 (`assert_usage_error`): `coder.rs`, `create.rs`, `drive.rs`, `init.rs`, `instructions.rs`, `review.rs`, `run.rs`, `search.rs`, `read.rs`. Milestone 2 and 6 require 2.
- `run.rs` and `run/tests.rs`: the fix line of a refused role names `minifactory run <id> --step` (and `mission ready` for a draft) instead of `run <id> <role>`; the fitting role is now asserted in the reason (`but the coder's`).
- `agents.rs::check_fails_after_a_decision_is_accepted`: the decision is accepted through the store, because `decision accept` now writes the file the check compares; the assertions are unchanged.
- `status.rs`: line counts are one more (the counts line).
- `list` tests: `--where` to `--state` and `--mission`; `["entities"]` and the `strays`, `orphans`, `without_drive` keys of the single JSON value become JSON lines, and the three notes are asserted on stderr.
- `read.rs`: the two `board` tests that expected a refusal for a milestone id are removed (`show MIL-0001` is valid).
- Setup only: every `["run", id, role, ...]` gained `--launch`; `orchestrate` helpers use `run`; `board`, `inbox`, `overview` and `question answer` renamed; view and queue unit tests use the new paths and `board_in`.
- `view/tests.rs::here_restores_the_directory_after_a_panic_in_its_closure` failed once in three runs on the final tree: it read the directory outside the turn the other view tests take. It reads it under the turn now (setup only, commit `6caa8ed`); the race is in the test itself (it reads outside the turn); I did not run the old tree to see how often it failed there.
- No assertion was weakened: each changed one tests the same fact on the new name, code or stream.

## Decisions where the mission left room

| Ruling | Why | If wrong |
| --- | --- | --- |
| The session child is the hidden `run <MIS-ID> --launch <ROLE>` (and hidden `--lane`) | `orchestrate` re-executes itself so signals, process groups and the session records stay as tested; the 40 launcher tests keep their meaning | rename or gate the option; one place in `orchestrate.rs` and `cli.rs` |
| `--lane` is not on the human form of `run` | DEC-0040 lists `--step`, `--timeout`, `--dry-run` | a mission with no lane and a `{lane}` prompt has only the hidden form (the fix line says so) |
| A stop on one of several missions ends the run (exit 1) | as the single-mission form; the others stay as they are | continue to the next mission: change the loop in `carry_missions` |
| `--step` exits 0 after a phase that ran, also when the next is the human's; 1 when nothing could run or the session did not move the mission | a phase that ran is not a failure | exit 1 for the human's turn: one line in `step_one` |
| `show <MIS-ID>` is the board then the old show | see the top | see the top |
| `mission abandon`: live means `Session::state` is running (no end, heartbeat younger than three intervals of the session's own recorded interval) | that is the configured heartbeat times three at the time the session started | compare with the current configuration: needs the file read |
| An abandoned board has no flow issue | abandon from running leaves milestones undone | abandon from running could not be read back |
| `list --mission` for milestones, fixes, sessions, questions; refused for missions, decisions, drives | those are the types with a mission field; a mission lists its decisions and drive, the other way round | add the types |
| `list --json` notes (strays, orphans, no drive) go to stderr | results on stdout, the rest on stderr | print them as extra lines |
| The `--where` filter is replaced, no alias | DEC-0040: no alias is kept | keep it hidden |
| `accept` prints the existing "AGENTS.md is not committed: ..." note, only when HEAD does not hold the file as written | it is the line `agents` already says and `step` already ignores | print one line always |

## Assumptions that turned out false

- DEC-0040 says `orchestrate` keeps `--dry-run`; it never had one and the mission asks only for `--timeout` there. Not added.
- The mission says `show` of a mission prints what `board` printed; that leaves the mission's body unreachable. See the top.
- The mission says milestone 6 only needs exit 2 for a usage error; milestone 2 needs the same, so it came with milestone 1, and the parse-error tests moved with it.

## Not done, and why

- Exit codes 1, 3 and 124 beyond what exists: DEC-0041, next mission. `--help` lists all five.
- No real agent was launched: every session in the tests is the stand-in script. The guide's `run` and `run --step` text was checked against the binary through those tests only.
- The `run` output for several missions prints `carrying MIS-xxxx` before each; its wording is mine.

## Notebook candidates

- `crates/minifactory-cli/src/overview/screen.rs`: the quit prompt and header now read `minifactory view --all`, which fits one column badly; DEC-0041's look will touch it.
- `crates/minifactory-cli/src/run.rs` `fits()`: the fix for a coder on a done mission still says `run --step`, which then stops with "no role has work left"; commit `62a5975`.
- `docs/getting-started.md` section 3 still shows a launcher message (`cannot run MIS-0001 as coder`) that a human now meets only through `--step`; commit `62a5975`.
