# MIS-0025 review

Reviewed head: `b521833` on `claude/mis-0025-run-questions`. The standard is `mission.md` at that head. Lane `full`.

Review finished 2026-11-25 20:40 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands. Its "Commands" table names `354987f`. The only commit after it (`b521833`) touches the mission folder alone, and the results below are at `b521833`.

## Commands

At `b521833`:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI 96 unit and 251 end-to-end, model 236, store 0 unit and 150 integration, doc tests 0, 1 and 2; 0 failed |
| `cargo test -p minifactory-cli --test cli run`, 5 runs in a row | 70 passed each run; 37.3, 37.9, 37.5, 38.2, 37.9 s |

## Checklist

U is `crates/minifactory-cli/src/run/tests.rs`, E is `crates/minifactory-cli/tests/cli/run_questions.rs`, M is `crates/minifactory-model/src/session/tests.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Asks and exits → `waiting`, `waiting for an answer` in `show`, `"waiting"` in JSON; asks nothing → `exited` with its code; fail before | E `an_agent_that_asks_and_exits_ends_waiting` (exit 0 and 3: stored end, `show` text, JSON `status`, run's exit code), `an_agent_that_asks_nothing_still_ends_exited`. On the old code (below) the first fails, the second passes as a guard | yes |
| End decided per case: open question of this session, none, another session's, timed out, interrupted | U `the_end_is_waiting_only_for_an_agent_that_exited_with_an_open_question`: also exit by signal and an answered question of this session | yes |
| Model: `Waiting` is an end, heartbeat after it refused | M `waiting_is_an_end_serialized_waiting`, `a_heartbeat_after_waiting_is_refused` (heartbeat and a second end both `SessionOver`) | yes |
| `run` and `--dry-run` refused: exit 1, one line naming the question and `minifactory question answer <QST-ID>`, nothing written | E `an_open_question_refuses_its_role_on_its_mission`: one-line error, QST-0001 and its first line only, not QST-0002, the command, `state_of` unchanged, agent not launched; repeated with a broken `agent.toml` to show the check precedes the configuration. Fails on the old code | yes |
| Not another role, not another mission; the answer unblocks | E `a_question_does_not_block_another_role_or_mission` (guard, passes on the old code), `an_answered_question_unblocks_its_role` (fails on the old code) | yes |
| `MINIFACTORY_ANSWERS` after a waiting session, in order; none when the previous did not wait; none inherited | E `the_next_session_gets_the_answers_once` (answered in reverse order, gets `QST-0001 QST-0002` with `QST-0009` inherited; dry run text and JSON; next run and its dry run have none), `an_inherited_answers_variable_never_reaches_the_agent`; U `the_answers_are_those_of_the_previous_session_when_it_waited`. Both E fail on the old code | yes |
| Preserved: exit code per ending; existing `run`, `run_sessions`, `questions` tests unchanged | `git diff a65ce6e b521833` removes no line from any test file; `tests/cli/main.rs` only gains the module. `run` returns `exit_code(status)` in every `Exited`/`Interrupted` branch, and the waiting case keeps it (E test with exit 3) | yes |
| fmt, clippy, tests, code rules; `run` e2e 5 times | Commands above. The added non-test code has no `unwrap(`, `expect(`, `panic!`, `let _ =`, `_ =>` or `#[allow]`; see note NB-0097 for one `matches!`. No `Cargo.toml` or `Cargo.lock` change | yes |
| Report maps each line | `report.md`, "Checklist, line by line" and "Commands" | yes |

## Review focus, read at `b521833`

- **A role launched while its question is open, by `run` and `--dry-run`.** `run` lists the questions and calls `waiting_on` right after `fits`, before `config_path`, the dry-run branch and `Recorder::start`, so neither path writes anything. A store that cannot list questions refuses the launch.
- **`waiting` for an agent that asked nothing, or whose question was answered.** `session_ending` requires a question whose `session` is this session and whose state is `Open`, read after `spawn_and_wait` returns. Held by U and by attack 2 below.
- **`MINIFACTORY_ANSWERS` inherited, or set when the previous did not wait.** `command.env_remove(ANSWERS_VAR)` in the `None` case, applied after `plan.command()`, so neither `run`'s environment nor anything the plan adds reaches the agent. `answers` returns `None` unless the latest session of the role on the mission ended `Waiting`.
- **Another role or mission blocked.** `waiting_on` filters on `mission` and `role` both. Held by E and attack 2.

## What I tried to break

New tests in a worktree of `b521833` outside the repository (`$scratchpad/atk`, own target directory), through the binary:

| Attempt | Class | Result |
| --- | --- | --- |
| Coder asks and exits (waiting), the human answers; then a typo in `agent.toml` (`/bin/no-such-sh`) makes the next launch fail; the typo is fixed and `run` again | plausible misuse | The failed launch is recorded `SES-0002 exited 1`; the agent of SES-0003 gets no `MINIFACTORY_ANSWERS` (`[]`). Matches milestone 3 as written ("the role's most recent previous session"), but the answers are never announced to any agent. Note NB-0096 |
| Two `run … coder` started together, on MIS-0001 (asks nothing) and MIS-0002 (asks) | concurrent run | SES-0001 on MIS-0001 `Exited { code: 0 }`, SES-0002 on MIS-0002 `Waiting`. Held |

Old code: the seven end-to-end tests of `run_questions.rs` at `b521833` run against `a65ce6e` in a separate worktree and target directory, with only `Ending::Waiting` declared and a placeholder arm in `shown.rs` so they compile. 5 fail: `an_agent_that_asks_and_exits_ends_waiting`, `an_answered_question_unblocks_its_role`, `an_inherited_answers_variable_never_reaches_the_agent`, `the_next_session_gets_the_answers_once`, `an_open_question_refuses_its_role_on_its_mission`. 2 pass, both guards of preserved behaviour: `an_agent_that_asks_nothing_still_ends_exited`, `a_question_does_not_block_another_role_or_mission`.

Public API: `session_ending`, `waiting_on` and `answers` are pure and `pub` inside the binary crate only; `run` is the only path that launches an agent. No second path reaches the launch without `waiting_on`.

## Process checks

- Tests before code: `91fb09a` (tests, with the variant declared and `session_ending` stubbed) before `703c339`; `94bd084` before `6eb3a8d`; `4c623c8` before `354987f`. Each tests commit builds alone (`cargo test --workspace --no-run`). The unit tests of `waiting_on` and `answers` come with their code; the mission asks only the end-to-end tests of milestones 2 and 3 first, and the report says so.
- Existing tests: no line removed from any test file. No assertion weakened.
- Touches: every changed code file is in `touches`; the rest is the mission folder. `session.rs` also has `Exited { code: i32 }` split over three lines by rustfmt, inside a touched file.
- Commits since the base `a65ce6e`: `91fb09a`, `703c339`, `94bd084`, `6eb3a8d`, `4c623c8`, `354987f`, `b521833`.

## Notebook candidates

```markdown
+++
id = "NB-0096"
status = "open"
source = "MIS-0025 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "b521833"
kind = "defect"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`answers` looks only at the role's latest session on the mission. When a launch after a waiting session fails (a typo in `agent.toml`'s command), that failed launch is recorded `exited 1` (NB-0085) and becomes the latest session, so the next agent that actually runs gets no `MINIFACTORY_ANSWERS`, and no agent is ever told the answers. Reproduced through the binary: SES-0002 `Exited { code: 1 }`, SES-0003's environment has no `MINIFACTORY_ANSWERS`. This follows milestone 3 as written; the checklist line "the next agent gets `MINIFACTORY_ANSWERS`", read literally, is false for this input. The same holds for a role whose waiting session is followed by a session that timed out or was interrupted before the agent read anything.

A later mission could skip sessions that ended by a launch failure when looking for the previous one, or record a launch failure as its own ending (NB-0085); small.
```

```markdown
+++
id = "NB-0097"
status = "open"
source = "MIS-0025 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "b521833"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`answers` tests the previous session's end with `matches!(previous.end, Some(SessionEnd::Ended { how: Ending::Waiting, .. }))`, which is a match with an implicit `_` on project enums, against the `CLAUDE.md` rule "Exhaustive match, without `_`, on the enums of this project". A new `Ending` or `SessionEnd` variant would compile and give no answers, which is the safe default. The base already uses `matches!` this way (`sync.rs` on `Named`), so the rule's reach over `matches!` is unsettled.

A human could say whether `matches!` counts under the rule; if it does, an exhaustive match here is a few lines.
```

```markdown
+++
id = "NB-0098"
status = "open"
source = "MIS-0025 review 1, note 3"
file = "crates/minifactory-cli/src/run.rs"
commit = "b521833"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`questions` and `sessions` in `run.rs` skip every entry that cannot be read (`if let Ok(Some(entry))`). An open question whose ref is corrupt or unreadable therefore does not block its role, and a session that asked it is recorded `exited` rather than `waiting`. Reaching that state needs a damaged ref, not a CLI path; the comment leaves the report to `list questions`. Same pattern as NB-0071.

A later mission could refuse the launch, or warn, when a question cannot be read; small.
```

```markdown
+++
id = "NB-0099"
status = "open"
source = "MIS-0025 review 1, note 4 (coder's candidate)"
file = "crates/minifactory-cli/src/run.rs"
commit = "b521833"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run` reads every question of the store twice and every session once at each launch (`questions`, `sessions`), to find the role's open question and its previous session. Fine at today's sizes; the cost grows with the history of the store.

An index by mission, or a read limited to the mission's entities, when stores grow; medium.
```

## Notebook upkeep

Open notes on files this mission touched (`run.rs`, `shown.rs`, `session.rs`):

- NB-0064, NB-0065, NB-0083, NB-0086, NB-0091, NB-0092, NB-0093, NB-0095: untouched by this mission. Stay `open`.
- NB-0085 (a spawn failure is recorded as exited 1): not fixed, and NB-0096 is a consequence of it. Stays `open`.

None is fixed or obsolete at `b521833`.
