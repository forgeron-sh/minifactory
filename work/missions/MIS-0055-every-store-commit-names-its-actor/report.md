# MIS-0055 report

Complete: 11 of 11 checklist lines covered; format, lint and tests pass on 7b75891ab0b72121a48ae062a97a6455756e3a04 (the report is the only commit after it).

## What was built

1. Store `write.rs` holds `role_in_last_paragraph(raw, key)`, the one rule both readers apply: the last paragraph is the text after the last blank line, trailing whitespace trimmed; the first line starting with the key, whose rest parses as a `Role`, gives the actor. `saved_by` (`drive.rs`) now calls it, behaviour unchanged. `Logged` gains `actor: Option<Role>`, filled by `log_from` from the commit message (`read.rs`, `Commit` keeps its message). The CLI's literal `Logged` carries it through.
2. `Store::allocate`, `append`, `write_group`, `create_mission_with_drive`, `clean_drive`, `clean_drives` and `Writer::allocate`, `append`, `write_group`, `create_mission_with_drive` take `actor: Role` last. `write_commit` writes `Written-by: <role>` through `write_commit_of`'s trailer slot, before the nonce; `write_record`, `chain`, `append_unchecked`, `clean_locked`, the `_held` twins and the counter commit pass it down. `save_drive` is untouched and keeps `Saved-by:` as its only actor line.
3. CLI: `impl From<Role> for Actor` (`actor.rs`); `Event::line` ends with two spaces and `human`, `agent:<role>` or `unknown`; `Event::json` gains `actor` (`null` when unknown). `mission::declare` takes the `Actor` of the command. Human gates, `drive create/caps/clean` and `question answer` write `human`; `milestone`, `fix`, `review` steps write the owner's marker (`human` without); `decision propose`, `mission new` read the marker; `question ask` writes its role.
4. `run.rs` passes `human` for its session records (created, heartbeats, ended, `lost`) and the sessions counter; `UNSAVED_SHOWN` moved above the `Recorder` doc comment (NB-0159).

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| No line, non-role value, or `Saved-by:` reads `None` | `tests/store/actor.rs`: `a_commit_that_names_no_role_in_its_last_paragraph_has_no_actor`, `reading_the_actor_changes_nothing_else_of_a_record` | the five messages of milestone 1; record, head and count equal to the plain commit's | passes; the `None` cases guard preserved behaviour (see 5) |
| `Written-by:` outside the last paragraph is `None`, inside it is the role | same file, `..._has_no_actor` (the `\n\n` case) and `a_commit_that_names_a_role_in_its_last_paragraph_has_that_actor` (`coder`, `human`) | | the second fails on `3dca448`, passes after |
| One shared rule, `drives.rs` unchanged | `role_in_last_paragraph` used by both; `tests/store/drives.rs` passes with only added actor arguments | forging test `a_save_records_its_role_and_a_message_cannot_forge_it` passes | 263 store tests pass |
| Each write path W1 to W6 on `Store` and W1 to W5 on `Writer` writes its caller's role | `actor.rs`: `an_allocation_...`, `an_append_...` (creation as coder, event as reviewer), `a_group_...` (round as reviewer, milestone step as fixer), `a_mission_created_with_its_drive_...`, `a_clean_...`, `cleaning_several_drives_...`, `a_writer_writes_the_actor_of_its_caller_on_every_path` | last paragraph exactly two lines, nonce 16 hex; `Store::log` gives the role; a second role per path so a fixed value fails | all 7 fail on `0a69b23`, pass on `6df7e91` |
| Save keeps `Saved-by:`, gains no `Written-by:` | `actor.rs`: `a_save_keeps_its_saved_by_line_and_gains_no_written_by_line` | `drive_history` gives `coder` | passes (guards preserved behaviour) |
| `log` text and JSON print the actor | CLI `read.rs` unit tests (`None`, coder, human, position after two spaces), `actor.rs` unit test; binary `log_ends_each_event_line_with_its_actor` for `log` and `log MIS-0001` | `human`, each agent role, `unknown`; `null` in JSON | fail on `45021f0`, pass after |
| Each command writes its listed actor, counters included | `tests/cli/roles.rs` (`a_decision_proposed_...`, `the_decision_and_mission_gates_...`, `a_mission_planned_by_the_author_...`, `the_coders_milestone_steps_...`, `the_reviewers_verdicts_...`), `questions.rs`, `clean.rs` | propose with and without marker; accept, reject, supersede, ready, hold, release, resolve; `mission new` on mission, milestones, drive and four counters; milestone steps and the `review_requested` record; verdicts and fix item creations; fix start/done; question ask/answer; drive create/caps/clean | fail on `45021f0` (all `null`), pass on `d13c7e0` |
| `run`'s records and counter name the human; its save names the session's role | `run_sessions.rs`: `a_runs_session_records_and_counter_name_the_human_and_its_save_the_session_role`, `the_lost_record_of_a_stale_session_names_the_human` | created, heartbeats, ended, lost; `Saved-by: coder`, no `Written-by:` | fail on `0a69b23` (run in a worktree), pass after |
| Existing tests pass with only actor arguments added | whole workspace | | below |
| `Recorder` doc comment | `run.rs` | | diff of `7b75891`: one hunk |
| fmt, clippy, tests | | | below |

## Commands on the final commit (7b75891)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning, no error.
- `cargo test --workspace`: 315 + 438 (1 ignored) CLI, 278 model, 263 store, 1 + 2 doc; 0 failed.
- Concurrency tests of the store (`allocate::`, `lock::`, `writer::`), three runs in a row: 15 passed each.

## Tests run against the code before the change

Milestone 3's tests fail on `45021f0` (actor `null`, the conversion a stub). Milestone 2's fail on `0a69b23`. Milestone 4's two tests pass on the milestone 2 code and were run on `0a69b23` with the new helpers, where both fail (`["null","null"]`). Passing at their own commit is expected: milestone 2 made the store write the line and `run` already passed `human`; they guard that. The `None`-reading cases of milestone 1 pass on the first commit by design and guard preserved behaviour.

## Commits that changed tests

`0a69b23` changes every existing write call by one added actor argument (`HUMAN_ACTOR`, a const in `tests/store/common.rs` and `tests/cli/common.rs`; in CLI unit tests `role_of(Actor::Human)`). Setup only: no assertion changed or weakened. Helpers keep their signatures and write as `human`.

## Decisions where the mission left room

- A test-side constant `HUMAN_ACTOR` instead of repeating `Role::Human(HumanForm::Terminal)`: same value, fewer imports. If wrong: a rename.
- Human gates pass `role_of(Actor::Human)` in the `*_of` helpers rather than threading the actor through the `*_in` functions, which `view` calls and the mission says not to change. Cost if wrong: none while the gates keep `require_human`.
- `mission::declare` takes `actor: Actor` (not `Role`), since every caller holds an `Actor`.
- The milestone-2 tests commit holds the signature change and all caller updates, with the actor parameter unused in the store, so it compiles alone and the new tests fail for the missing line.

## Assumptions that turned out false

None.

## Not done, and why

Nothing from the mission is left. No contract file or `notes/` folder was written; the mission has no drive yet and this report carries the mapping.

## Notebook candidates

None.
