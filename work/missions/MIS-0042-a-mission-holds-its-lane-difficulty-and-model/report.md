Complete: 19 of 19 checklist lines covered; format, lint and tests pass on the commit before this report (`git log` of the branch, the one under it), base 63ff5dc.

## What was built

1. `minifactory-model` `entity.rs`: `Lane`, `Difficulty`, `ModelName` (+ `LaneError`, `DifficultyError`, `ModelNameError`, thiserror), exported from `lib.rs`. `Mission` gains `lane`, `difficulty`, `model` as optional fields skipped when none. `ModelName` deserializes through the same check.
2. `plan.rs`: three required keys, read as strings and parsed by hand so a refusal names the key; `Plan::mission` sets them. `read.rs`: `mission_fields` and the `show` line and JSON keys. `cli.rs` and `PLAN_FORMAT` name the keys.
3. `run.rs`: the model's `Lane` replaces the local one (`--lane` uses a `value_parser`, since the model has no clap). `resolve_lane` refuses a differing flag. `render` handles `{mission}`, `{role}`, `{lane}`, `{difficulty}`, `{model}` in the prompt and every argument after the program. `plan` now takes the mission's `MissionSnapshot` (ruling below).
4. `run.rs`: `Models`/`ModelEntry` parsed from `[models]`; `model_of` gives the coder and the fixer of rounds 1 and 2 the mission's model, the author, the reviewer and the round-3 fixer their entry. `CONFIG_FORMAT` names `[models]` and the new placeholders.

## Checklist

| Line | Tests | Evidence |
| --- | --- | --- |
| Lane, Difficulty, ModelName valid/invalid words | `entity/tests.rs`: `lane_and_difficulty_parse_their_word_and_back`, `a_model_name_accepts_the_listed_names_and_refuses_the_others` (also `_opus`, é) | failed on the stubbed tests commit, pass now (252 model tests) |
| Old snapshot unchanged; all three round-trip | `a_mission_written_before_the_fields_reads_and_writes_back_unchanged`, `a_mission_with_the_three_fields_round_trips` | guards preserved behaviour: the old-snapshot test passed on the stub, as expected |
| `-opus` snapshot does not deserialize | `a_snapshot_with_a_bad_model_does_not_deserialize` | failed before, passes |
| Plan with fields shown by `show` | `create.rs`: `a_mission_created_with_the_three_fields_shows_them` (line, position after touches, JSON keys) | failed before, passes |
| Plan missing each key, `fast`, `-x` refused, list empty | `create.rs`: `mission_new_refuses_a_plan_without_the_three_fields_or_with_a_bad_one` (also bad difficulty; refs unchanged; the good plan is then accepted) | passes |
| `show` of none fields | `read.rs`: `a_mission_without_the_fields_shows_none_and_null` | failed on stub, passes |
| `run --dry-run` fills lane, difficulty, model in prompt and arguments | `run.rs` (binary): `dry_run_fills_the_lane_the_difficulty_and_the_model_from_the_mission`; unit `the_mission_fills_the_prompt_and_each_argument_after_the_program` | failed before, passes |
| Program `{model}` unfilled | binary `a_model_placeholder_as_the_program_is_printed_unfilled`; unit `the_program_is_never_filled` | passes |
| `--lane light` on full refused, `--lane full` accepted | binary `a_lane_flag_that_differs_from_the_missions_is_refused_and_launches_nothing`; unit `a_lane_flag_equal_to_the_missions_is_accepted_and_a_different_one_refused` | agent not launched (mark file absent) |
| No-lane mission: flag fills, no flag refused with today's fix | unit `a_mission_without_a_lane_takes_the_flag_or_refuses_naming_the_fix` | exact fix text `minifactory run MIS-0002 coder --lane light\|full` |
| Fixer model rounds 1-2 mission's, round 3 `[models]` | unit `the_model_of_the_coder_and_of_the_fixer_of_rounds_1_and_2_is_the_missions`, `the_author_and_the_last_rounds_fixer_take_their_string_entry` | rounds 1 and 2 looped; round 3 asserted |
| `{difficulty}` / coder `{model}` without value refused naming it | unit `a_placeholder_the_mission_cannot_fill_is_refused_naming_it` (prompt and argument) | passes |
| None of the three needed | unit `a_prompt_and_a_command_with_none_of_the_three_launch_on_a_bare_mission` (all four roles) | failed before (arguments were not rendered), passes |
| `[models]` parse and refusals | unit `models_entries_as_a_string_or_a_full_table_parse`, `a_models_entry_that_cannot_be_used_is_refused_naming_its_key` (coder, unknown role, missing `high`, fourth key, `-x`, `3`, bad name inside a table, `models = 3`) | each names its key |
| Reviewer by difficulty; string entries; missing entry; table without difficulty | unit `the_reviewers_model_is_the_entry_for_the_missions_difficulty`, `a_role_without_an_entry_is_refused_naming_the_role`, `a_table_entry_and_a_mission_without_difficulty_is_refused_naming_the_difficulty` | low/medium/high each asserted |
| `orchestrate` end to end | `orchestrate.rs`: `every_session_gets_the_missions_lane_and_the_model_of_its_role_and_round` | the fake agent's log: coder `full sonnet`; reviewers `full r-medium` x4; fixers `full sonnet`, `full sonnet`, `full f-model` |
| `orchestrate.rs` and the store unchanged | `git diff --stat 63ff5dc..HEAD -- crates/minifactory-cli/src/orchestrate.rs crates/minifactory-store` prints nothing | |
| fmt, clippy, tests | below | |
| This report | this table | |

## Commands on the final code commit

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: cli unit 233, cli integration 364 (1 ignored, as before), model 252, store 196 + 3 doc/other; 0 failed.
- The `full` lane's repeated concurrency runs were not repeated: this mission touches no concurrency code; the whole suite ran once.

## Tests run against the code before the change

Each milestone's tests commit precedes its code commit and compiles alone (stubs). New tests failing there are listed in the table. New tests that passed on the stubs: the old-snapshot read test (preserved behaviour). No old-code worktree run was made: no test guards a fix of old code.

## Commits that changed tests

- `tests/cli/common.rs` `plan_text`: setup (three keys, required by the new plan); `ready_mission_from` added.
- `create.rs` hand-written empty-milestone plan: setup (three keys), so it still proves its own refusal.
- `run.rs` `dry_run_with_json_prints_the_plan_as_one_value`: setup only (a `Setup::light()` mission whose lane is `light`); assertions unchanged.
- `run.rs` `a_prompt_naming_the_lane_needs_the_lane`: its first half asserted a refusal without `--lane`, which no longer holds for a mission with a lane. I changed that half to assert the dry run succeeds with the mission's lane filled; the case it used to prove (no lane at all) is now `a_mission_without_a_lane_takes_the_flag_or_refuses_naming_the_fix` in unit tests, since a new plan cannot omit the lane. This is an assertion change, forced by DEC-0029; the second half is unchanged.
- `run/tests.rs`: calls of `plan` take a mission snapshot (`bare(n)`): setup only. The `AgentConfig` literal gains `models: Models::default()`.

## Decisions where the mission left room

- `plan` takes the mission's `MissionSnapshot` (needs round, lane, difficulty, model). Cost if wrong: none beyond a signature.
- `resolve_lane` is a separate function called by `run` before the config is read; `plan` itself uses `mission.lane.or(flag)`, so the mission's lane wins even if a caller skips it.
- The lane conflict fix is the bare command `minifactory run <MIS-ID> <role>`; the "without --lane" wording is in the why.
- Dotted keys name `[models]` failures (`models.reviewer`, `models.reviewer.high`); a missing difficulty names the entry, an extra key names itself.
- The detail line of `show` for a mission is two lines joined by a newline, like `question_lines` does, rather than changing `shown`'s signature.

## Assumptions that turned out false

None.

## Not done, and why

Nothing from the checklist. No pull request opened, as instructed.

## Notebook candidates

- `a_prompt_naming_the_lane_needs_the_lane` in `tests/cli/run.rs` is now about a mission's lane; its name could follow (outside the mission, left as is).
