# MIS-0091 report

Written by the orchestrator from the coder's final message, word for word in substance: the coder's tool refused to write this file. Last coder commit: 3929dc0 (10 MIS-0091 commits since d1b6cc4).

## Result

Every checklist line is met. No stop condition was met.

`instructions/VERSION` held `2.0.0` at the start; it is now `2.1.0`, with the CHANGELOG entry. `steward.md`, `docs/getting-started.md` and the unit and end-to-end instruction tests are done.

## What was built

- **Model, store, readers.** `Role::Steward`. `Session.mission` is now `Option`, with `Session::for_steward`. `validate` refuses a steward session with a mission and any other role's without one. `check_scope` refuses the steward every scope, whatever place it is handed. `Question::write` accepts the steward only at the project, not blocking. Every match on `Role` and every reader of a session's mission answers the steward: `list sessions` prints `project`, `show` titles it `steward on project` with no `link mission`, JSON `mission` is null, and the store's `bound_of` gives `None`.
- **Gate.** `Command::steward_may` plus the check in `execute`, before the store is opened. Under the steward's marker, 46 writing commands exit 3 with one line naming the command and `agent:steward`. `initiative new` and `question ask` still write; `question ask` needed no new code.
- **Links.** `initiative new --link`. `Initiative.links`, `with_links` and `validate` check the kinds and repeats. The command checks, under the lock and before the counter moves, that each link exists, is live, and is gathered by no draft or active initiative. The steward without `--link` exits 3. `show <INI-ID>` lists the gathered notes once each.
- **`run --steward`.** `run::run_steward`, a `Subject` enum (mission or project) for the prompt, `[models] steward` as a model name only, and `launch` / `Recorder::start` taking an optional mission. The session is never resumed. Its drive is created in the same transaction but not restored or watched. The agent starts at the main root, from a subfolder or a linked worktree, with `MINIFACTORY_ANSWERS` removed. `run <MIS-ID> --launch steward` exits 3 naming `minifactory run --steward`.

## Tests seen failing before the code

- Milestone 1: 13 model tests (six `a_steward_writes_no_<type>_...`, the base test, three `question` steward tests, `start_refuses_the_steward`, two `validate` tests) and one store test (`a_session_the_model_refuses_for_its_mission_is_not_stored`). The milestone 1 end-to-end tests (list, show, logs, view, status, drive bound state) passed in the tests commit: the readers could not compile with `Option<MissionId>` without being fixed in that commit, so they guard readers fixed in the type commit. They could not be run on the old binary, which has no `for_steward`.
- Milestone 2: `every_writing_command_but_two_exits_3...` fails before the gate. A slice out of range in that test was fixed in 70b1540. The two question tests pass before the gate code, since milestone 1 already gave the steward its question; they guard it.
- Milestone 3: 13 tests failed (the `initiatives.rs` `--link` tests, three model tests, two steward tests, the store test of a refused link). The round-trip and byte-for-byte tests pass by design. Not verified by running: that the "gathered note also at the initiative's scope is printed once" test fails without the dedup in `show`.
- Milestone 4: 11 of 28 steward tests failed. `run_steward_conflicts_with_a_mission_step_launch_and_lane` passes before: clap already refuses the unknown flag with exit 2, so it guards the conflicts.
- Milestone 5: the three unit tests needing the finished text and 2.1.0 failed. The end-to-end instruction tests passed before the text.

## Commands on 3929dc0

- `cargo fmt --check` and `cargo clippy --workspace --all-targets -D warnings` are clean.
- `cargo test --workspace --no-fail-fast`: cli unit 521, `tests/cli` 968 passed with 1 ignored, model 702, store 407, doc tests 1 and 2. In that run `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` failed, a signal-timing test of the kind MIS-0090's report saw fail under load; it passed 3 of 3 alone straight after.
- Concurrency: `race::` 6 passed, 6 runs in a row; `steward::` 28 passed, 6 runs in a row (includes two-at-once and stale-session); the store suite 407 passed, 4 runs in a row.
- Non-root (`setpriv --reuid=65534 --regid=65534 --clear-groups` on copies): cli `steward::`, `initiatives::`, `instructions::`, `marker::` 97 passed; store `sessions::`, `initiatives::` 38 passed.
- `git diff d1b6cc4 --name-only` lists only files in `touches`.

## Existing tests changed (no assertion weakened)

- `role/tests.rs`: role texts list includes `steward`.
- `session/tests.rs`, `tests/cli/run_sessions.rs`, `src/run/tests.rs`: `Some(...)` around the mission.
- `src/actor.rs` unit tests: marker list and refusal text gain `steward`.
- `src/instructions.rs` unit tests: version test at 2.1.0, role lists gain the steward.
- `tests/cli/instructions.rs`: roles list gains `steward`.
- `alert`, `plain_note`, `risk`, `trap` tests: `Role::Steward` in the unreachable match arm, setup only.
- `debt` and `defect` tests: `ALL_ROLES` goes from five to six roles, so the loops cover the steward.
- `initiative/tests.rs`: `let` pattern becomes let-else, same assertions.
- `tests/cli/marker.rs`: `WRITING` and `repository` made `pub(crate)`.

## Rulings

- `show <INI-ID>` order: mission links, gathered notes, drives, live notes of the scope (the literal reading of the mission).
- The command words in the gate message come from the parser's subcommand tree, not from a match on `Command`.
- `--link` with a drive or code link (`DRV-0001:path`, `path@commit`) is refused as "no identifier" (exit 2).
- A `[models] steward` table is refused when `agent.toml` is parsed, so it refuses every `run`, as `models.coder` already does.
- A missing `[models] steward` entry, with `{model}` in the prompt, exits 1.
- No separate `contract.md` per milestone; the mapping is in this report.

## Assumptions that turned out false

- Accepted risk 4 says `drive clean` may clean a steward session's drive. With `BoundState::None`, `Drive::may_clean` refuses a session-scope drive with `NoSession`, so that drive can never be cleaned. The store test shows the refusal. `may_clean` is in the model's `drive.rs`, outside `touches`, so it was left alone.
- A gathered note that is also at the initiative's own scope cannot arise through the CLI: links are written at creation, before a note can be written at that scope. The dedup in `show` is tested by writing both through the store.

## Notebook candidates

- A steward session's drive is never cleanable (`crates/minifactory-model/src/drive.rs`, `may_clean`), although DEC-0052 says the human cleans it with `drive clean`.
- `launch_session` in `crates/minifactory-cli/src/run.rs` keeps its mission-only steps behind `Option` checks; a `Bound` enum would be cleaner.
