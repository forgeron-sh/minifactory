# MIS-0091 review 1

Reviewed head: e2a7104. The coder's work is d1b6cc4..3929dc0 (10 commits); e2a7104 adds the report, written by the orchestrator. Lane full, difficulty high.

**Verdict: not valid, needs a human.** One blocking finding. Its fix needs `crates/minifactory-model/src/drive.rs`, which is outside `touches`, so this review has no fix brief. No chore.

**Blocking finding 1: a steward session's drive can never be cleaned, though DEC-0052 says the human cleans it with `drive clean`.**

- **Rule.** DEC-0052 is in the mission's `decided` list. It says: "A steward session's drive (DEC-0051) is cleaned by the human with `drive clean`, as any session drive whose mission is not under way." The mission's accepted risk 4 assumes the same: "`drive clean` may clean it while the steward still runs: DEC-0052 leaves the cleaning of that drive to the human."
- **Cause.** Milestone 1 has the store's `bound_of` give `BoundState::None` for a steward session (`crates/minifactory-store/src/drive.rs`). `Drive::may_clean` (`crates/minifactory-model/src/drive.rs`, line 335) answers a session-scope drive with anything but `BoundState::Session(mission, state)` with `CleanRefusal::NoSession`. So the steward's drive is refused, whether its session runs or has ended. The new store test `a_steward_sessions_drive_is_bound_to_nothing_and_belongs_to_no_mission` asserts this refusal as the expected behaviour. The coder saw the problem and wrote it down under "Assumptions that turned out false" in the report, but did not stop.
- **Reproduction at e2a7104.** In a scratch repository, the human ran `minifactory run --steward` with a fake agent that exits 7. That created SES-0001 and its drive DRV-0002, and the session ended `exited_7`. Then:
  ```
  $ minifactory drive clean DRV-0002
  minifactory: cannot clean DRV-0002: DRV-0002 belongs to a session that does not exist
  rc=1
  ```
  SES-0001 exists, so the refusal also names the wrong cause.
- **Actor.** Normal use. The human runs `drive clean` on a steward drive after `run --steward` ends, as DEC-0052 tells them to. Every `run --steward` leaves one more drive behind that nothing can clean.
- **In scope, but the fix is outside `touches`.** This mission introduces the steward session and its drive. A fix inside `touches` would have two options, and both are wrong. `bound_of` cannot express "bound to a project session" with the variants `BoundState` has. And the CLI would have to step around the model's `may_clean`, which is the rule. The fix belongs in the model's `drive.rs`: for example, a `BoundState` variant for a session bound to the project, which `may_clean` accepts once that session has ended or, per accepted risk 4, at any time. The human decides one of three things:
  - (a) Add `crates/minifactory-model/src/drive.rs` (and its tests) to `touches`. A fix brief follows.
  - (b) Accept the risk until a named mission, for example MIS-0092.
  - (c) Set the mission to `problem`.

## Checks at e2a7104

- `cargo fmt --all --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast`: 0 failed.

  | Suite | Passed |
  | --- | --- |
  | CLI unit | 521 |
  | CLI end to end | 968, 1 ignored |
  | model | 702 |
  | store | 407 |
  | doc tests | 1 and 2 |

  These counts match the report.
- `git diff --stat d1b6cc4 HEAD`: 50 files, every one in `touches` or the mission folder. No `Cargo.toml` or `Cargo.lock` change, so no new dependency.

## Checklist

| Line | Covering test (read) | Holds |
| --- | --- | --- |
| Role parses/prints, in `ALL` after fixer, not human; old snapshot reads and writes the same bytes; `start` refuses the steward; `validate` refuses a steward session with a mission and a coder session without one | `role/tests.rs`; `session/tests.rs`: `a_snapshot_written_before_the_steward_reads_back_equal_and_writes_the_same_bytes`, `start_refuses_the_steward`, `a_stored_steward_session_with_a_mission_is_refused`, `a_stored_session_of_each_other_agent_role_without_a_mission_is_refused` | yes |
| Model refuses a steward's note of the six types at the three scopes, and a steward's `fixed`/`obsolete`; question accepted at the project, not blocking, refused otherwise | `a_steward_writes_no_<type>_at_the_project_a_mission_or_an_initiative` in each of the six note test files; `fixed_obsolete_and_moved_to_project_are_accepted_from_a_reviewer_or_the_human_only` (debt, defect) now loops over the steward; three `question::tests::a_steward_*` | yes |
| `list sessions`, `--mission`, `show`, JSON `mission` null; the store's bound state is none | `steward::list_sessions_prints_project_*`, `list_sessions_by_mission_leaves_*`, `show_titles_a_steward_session_*`; store `a_steward_sessions_drive_is_bound_to_nothing_*` | yes |
| The gate: 46 commands exit 3 on one line, `state_of` unchanged; read commands exit 0 | `steward::every_writing_command_but_two_exits_3_under_the_steward_and_writes_nothing` (counts 46), `the_read_commands_exit_0_under_the_steward` | yes |
| Steward's question: project accepted; blocking, mission or initiative exit 1; no scope exit 2; session refusals as for a coder | `a_steward_asks_an_open_non_blocking_question_at_the_project`, `a_steward_question_that_the_model_refuses_exits_1_and_writes_nothing`, `a_steward_question_with_no_scope_is_a_usage_error`, `a_steward_question_needs_a_live_steward_session_as_a_coders_needs_its_own` | yes |
| `initiative new --link`: writes, JSON and show; each refusal writes nothing and allocates nothing; a note gathered only by a done or abandoned initiative is accepted | the eleven `--link` tests in `tests/cli/initiatives.rs` | yes |
| The steward's `initiative new` with and without `--link`; the human's plain lines unchanged; an old initiative reads back the same bytes | `steward::the_stewards_initiative_with_a_link_writes_a_draft_and_without_one_exits_3`, `initiatives::the_plain_lines_of_initiative_new_do_not_change_with_links`, model and store round-trip tests | yes |
| `run --steward`: session, drive, environment, directory, prompt, JSON | `run_steward_records_one_session_bound_to_the_project_and_launches_the_agent_at_the_root`, `run_steward_from_a_linked_worktree_still_starts_the_agent_at_the_main_root` | yes |
| `run --steward` refusals and `--dry-run`; `--launch steward` exits 3 | `run_steward_under_any_agent_marker_*`, `run_steward_conflicts_with_*`, `run_steward_refuses_lane_and_difficulty_*`, `run_steward_dry_run_*`, `a_mission_run_cannot_launch_the_steward_*` | yes |
| A second `run --steward` while one runs; a stale session is recorded lost | `a_second_run_steward_exits_1_*`, `a_stale_steward_session_is_recorded_lost_*` | yes |
| Instructions, 2.1.0, changelog, `instructions human` lists the steward | `instructions.rs` unit tests (`the_embedded_texts_name_only_commands_of_the_binary`, `each_text_names_the_commands_of_its_role`, `the_steward_writes_an_initiative_with_links_*`, version test); `tests/cli/instructions.rs` `human_is_not_an_agent_role` | yes |
| Preserved behaviour, diff only in `touches` | see "Changed existing tests" | yes |
| fmt, clippy, tests, code rules | Checks above | yes |
| Report maps each line | report "Tests seen failing" and "Commands" | yes, in substance |

## Full-lane steps

- **New tests against the code before them.** I built each tests commit (2fa357c, d7601b3, 1b6b1bc, 8e05a84, f4d69a4) in its own worktree and build directory. Each one compiles alone. The tests that fail there:
  - **2fa357c (model):** 13, the ones the report lists.
  - **d7601b3:** 1, the gate test. The two question tests pass, as the report says.
  - **1b6b1bc:** 13, the eleven `--link` tests and two steward tests.
  - **8e05a84:** 11 of 28 steward tests.
  - **f4d69a4:** 3 unit tests.

  All of this matches the report.
- **Changed existing tests.** Read in full. The changes are `Some(...)` around a mission, the role lists gaining `steward`, `ALL_ROLES` gaining `Role::Steward`, `Role::Steward` added to `unreachable!` setup arms, and one `let` turned into a let-else. No assertion was removed or weakened.
- **Attacks.** These were run as real processes on the reviewed binary, in a scratch repository: the CLI is the boundary the mission names.
  - **Two `run --steward` started at the same instant, 5 rounds.** Each round, one exited 0 and the other exited 1 with `SES-000N is running the steward, on vm since …`. After the 5 rounds, the store held 6 sessions, all `ended project`.
  - **Two steward `initiative new --link DBT-000N` on the same fresh debt at the same instant, 5 rounds.** Each round, one exited 0 and the other exited 1. The initiatives are INI-0002 to INI-0006, contiguous, so no identifier was burned.
  - **A fake steward agent.** It ran `question ask --scope project` (0), `--blocking true` (1), `--scope MIS-0001` (1, naming the project scope), and `note write`, `drive save`, `run --steward`, `initiative activate` and `answer` (each 3, one line). It started at the repository root from a subfolder, with `MINIFACTORY_ANSWERS` removed, and with the prompt `go project steward haiku <uuid>`. Its drive was not saved. All as the mission says.
  - **Other `initiative new --link` refusals.** A link to INI-0001 (1), to a missing DBT-0009 (1), an empty link (2), and the steward with no link (3). All refused as specified.
- **Bypass through the public API.** `Session.mission` and `Initiative.links` are public fields, but `validate` runs on every store append. The store test `a_session_the_model_refuses_for_its_mission_is_not_stored` shows a steward session with a mission, and a coder session without one, refused. The live and gathered-once checks on links are CLI-only, as the mission places them (note 3).
- **Concurrency suites, 5 runs in a row.** `steward::` and `race::` gave 34 passed in each run, in 10 to 11 s per run.

## Process checks

- Tests were committed before code in every milestone (2fa357c, d7601b3, 1b6b1bc, 8e05a84, f4d69a4, each before its code commit).
- Every touched file is in `touches`. No dependency was added.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0091 review 1, note 1"
file = "crates/minifactory-cli/src/read.rs"
commit = "e2a7104"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The plain `show <SES-ID>` of a steward session prints the field line `mission none`. Its title says `steward on project`, and `list sessions` prints `project` in the same field. Reproduced: `minifactory show SES-0001` after `run --steward` prints `title steward on project` and then `mission none`. It passes no blocking test: the checklist asks only for no `link mission` line and JSON null.

Print `project` there through `shown::mission_word`; a few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0091 review 1, note 2"
file = "crates/minifactory-cli/src/main.rs"
commit = "e2a7104"
kind = "design"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`command_words` names the refused command from `std::env::args_os`, not from the arguments given to `run(args)`. An in-process caller of `run` with its own arguments, such as a unit test, would get the words of the test harness's command line in the steward refusal. The binary always passes its own argv, so normal use is not affected. Same family as NB-0267.

Pass the arguments `run` received to `command_words`; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0091 review 1, note 3"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "e2a7104"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

That a gathered note is live and gathered by no other draft or active initiative is checked only by `initiative new` (`gatherable`). `Initiative::validate` checks only the kinds and the repeats. A store caller that appends an initiative directly can gather a fixed note, or one already gathered. This is where the mission puts the check (DEC-0010 keeps initiative gates in the CLI), so it is recorded only.

If the store should hold the rule, a store-level check under the lock; medium.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0091 review 1, note 4 (coder's report)"
file = "crates/minifactory-cli/src/run.rs"
commit = "e2a7104"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`launch_session` and `Attempt` carry the mission-only steps behind `Option` checks: `id`, `read`, the restore in `Recorder::start`, and the resume fallback. A future mission-only step added without its check would run for the steward or be skipped silently. A `Bound` enum (mission with its board, or project) would make the compiler ask.

Refactor `Attempt` and `Recorder::start` around one enum; medium.
```

## Notebook upkeep

These open notes are on files this mission touched: NB-0095, NB-0165, NB-0169, NB-0187, NB-0188, NB-0191, NB-0195, NB-0197, NB-0199, NB-0213, NB-0222, NB-0247, NB-0249, NB-0253, NB-0261, NB-0262 and NB-0267. This mission fixes none of them and makes none obsolete; the mission says it closes no note. All stay `open`.
