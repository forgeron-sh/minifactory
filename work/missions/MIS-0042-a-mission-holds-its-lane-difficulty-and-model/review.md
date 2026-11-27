# Review of MIS-0042

- Reviewed head: `7121400ee739d397d23ce65e0d111cde2a3b058f` (coder branch `claude/mis-0042-coder`), base `63ff5dc97aa4598cefb678f64230044435b4a94e`. The branch was not moving.
- Verdict: **valid**.
- Blocking findings: none.
- Chores: none. The report maps every checklist line to a test.
- The changed existing assertion (`a_prompt_naming_the_lane_needs_the_lane`) is judged below: not weakened.

## Commands (at the reviewed head)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: cli unit 233, cli integration 364 (1 ignored), model 252, store 196, other 1 + 2; 0 failed.
- `git diff --stat 63ff5dc..7121400 -- crates/minifactory-cli/src/orchestrate.rs crates/minifactory-store`: empty.
- Every file changed is in `touches`, plus the mission's own `report.md`. No dependency added.

## Checklist

| Line | Covering test | Fails before the code? |
| --- | --- | --- |
| Lane, Difficulty, ModelName words | `entity/tests.rs` `lane_and_difficulty_parse_their_word_and_back`, `a_model_name_accepts_the_listed_names_and_refuses_the_others` | yes (4 model tests fail at `5e9f3b0`) |
| Old snapshot byte-identical; all three round-trip | `a_mission_written_before_the_fields_reads_and_writes_back_unchanged`, `a_mission_with_the_three_fields_round_trips` | old-snapshot test passes on the stub (guards kept behaviour, as the report says); round-trip fails |
| `-opus` snapshot refused | `a_snapshot_with_a_bad_model_does_not_deserialize` | yes |
| `new` + `show` line and JSON keys | `create.rs` `a_mission_created_with_the_three_fields_shows_them` | yes (`897a47c`) |
| Plan without a key, `fast`, `-x` refused, list empty | `create.rs` `mission_new_refuses_a_plan_without_the_three_fields_or_with_a_bad_one` | passes at `897a47c`, the old code refusing the unknown keys for another reason; its accepted-plan half closes it (see notes) |
| `show` of none fields | `read.rs` `a_mission_without_the_fields_shows_none_and_null` | yes per report |
| `run --dry-run` fills prompt and arguments | binary `dry_run_fills_the_lane_the_difficulty_and_the_model_from_the_mission`; unit `the_mission_fills_the_prompt_and_each_argument_after_the_program` | yes (`95aee9d`) |
| `{model}` program unfilled | binary `a_model_placeholder_as_the_program_is_printed_unfilled`; unit `the_program_is_never_filled` | yes |
| `--lane` differing refused, equal accepted, nothing launched | binary `a_lane_flag_that_differs_from_the_missions_is_refused_and_launches_nothing`; unit `a_lane_flag_equal_to_the_missions_is_accepted_and_a_different_one_refused` | yes |
| No-lane mission: flag fills, no flag refused with today's fix | unit `a_mission_without_a_lane_takes_the_flag_or_refuses_naming_the_fix` | not run alone (see notes) |
| Fixer model rounds 1-2 / round 3 | unit `the_model_of_the_coder_and_of_the_fixer_of_rounds_1_and_2_is_the_missions`, `the_author_and_the_last_rounds_fixer_take_their_string_entry` | yes |
| `{difficulty}` / coder `{model}` missing refused | unit `a_placeholder_the_mission_cannot_fill_is_refused_naming_it` | yes |
| None of the three needed | unit `a_prompt_and_a_command_with_none_of_the_three_launch_on_a_bare_mission` | yes |
| `[models]` parse and refusals | unit `models_entries_as_a_string_or_a_full_table_parse`, `a_models_entry_that_cannot_be_used_is_refused_naming_its_key` | yes (`de014ef`) |
| Reviewer by difficulty; missing entry; no difficulty | unit `the_reviewers_model_is_the_entry_for_the_missions_difficulty`, `a_role_without_an_entry_is_refused_naming_the_role`, `a_table_entry_and_a_mission_without_difficulty_is_refused_naming_the_difficulty` | yes |
| `orchestrate` end to end | `orchestrate.rs` `every_session_gets_the_missions_lane_and_the_model_of_its_role_and_round` | yes |
| `orchestrate.rs` and store unchanged | empty `git diff --stat` | n/a |
| fmt, clippy, tests | above | n/a |
| Report maps the lines | `report.md` | n/a |

## The changed existing assertion

`tests/cli/run.rs` `a_prompt_naming_the_lane_needs_the_lane`: the first half asserted that `run MIS-0001 coder --dry-run` is refused for lack of `--lane`. With DEC-0029 the mission has a lane, so the refusal is no longer true for any mission `mission new` can create (the plan requires the lane). The coder replaced it with an assertion that the dry run succeeds and prints `lane full.`, and moved the original case (a mission with no lane) to a unit test, `a_mission_without_a_lane_takes_the_flag_or_refuses_naming_the_fix`, which asserts the same refusal text. Verdict: forced by the decision, the proof of the old behaviour is kept one level down, and the second half is unchanged. Not weakened. The other changed tests (`dry_run_with_json_prints_the_plan_as_one_value`, `plan_text`, the hand-written plan of `create.rs`, the `plan` calls in `run/tests.rs`) change only their setup; I read the diff of each.

## What I tried to break

- A scratch crate depending on `minifactory-model` by path. `ModelName` refuses `é`, a NUL, trailing space, `\r`, a full-width letter, a mathematical double-struck digit, `/x` (leading slash), an 80-byte multi-byte name; it accepts `0x`, `A:B`, `x/../y` (inside the allowed set the mission lists). JSON: `"-opus"` and `""` do not deserialize, `null` reads as none, `"sonnet"` reads. `Full` and ` low` do not parse as `Lane` or `Difficulty`. Held.
- The program is never filled: `command = ["{model}", "{model}"]` prints `{model}` as the command and `sonnet` as the argument (test above). Held.
- `--lane` against the mission's lane, equal and different: both tests above. Held.
- `[models]` with `coder`, an unknown role, a table missing `high`, a fourth key, `-x`, `3`, `models = 3`: refused naming the key (unit test, read).
- Full lane, old code: new tests run at each tests-first commit in a worktree outside the repository with its own build directory (`5e9f3b0`, `897a47c`, `95aee9d`, `de014ef`). The new tests fail there as listed in the table.
- Public API: `plan` renders only after `resolve_lane` in `run`, and `plan` itself uses `mission.lane.or(flag)`, so a caller skipping `resolve_lane` still gets the mission's lane. No second path to the fields.
- Concurrency: the mission touches none. I ran the `orchestrate` integration tests five times: 32 passed each time, in 10.8 s, 11.9 s, 14.0 s, 13.4 s and 12.4 s.

## Process checks

- Tests committed before code, each tests commit compiling alone (stubs): milestones 1, 3 and 4 yes. Milestone 2: `897a47c` tests, `aa1440c` code, then two later test commits (`d61e995`, `de19e08`) that add the accepted-plan half and the `list missions` check to a refusal test. They add assertions, remove none.
- Dependencies: none added. Code rules: no unwrap, panic or `#[allow]` in the diff I read; exhaustive matches on `Role` in `Models::entry` and `model_of`.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0042 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/run.rs"
commit = "7121400"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_prompt_naming_the_lane_needs_the_lane` now proves that the mission's lane fills `{lane}`, and the case of its name (no lane at all) is proved by the unit test `a_mission_without_a_lane_takes_the_flag_or_refuses_naming_the_fix`. The name no longer says what the binary test checks.

A later mission renames it, a line.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0042 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/orchestrate.rs"
commit = "7121400"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

In one `cargo test --workspace --no-fail-fast` run at the tests-first commit `5e9f3b0` (a run that took 319 s), four signal tests failed: `orchestrate::a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing`, `orchestrate::a_signal_sent_to_the_orchestrator_alone_reaches_the_agent_and_launches_nothing_after`, `orchestrate_queue::a_signal_as_an_unmoving_coder_ends_holds_nothing_or_says_held_then_interrupted` and `run::a_hangup_to_run_under_a_timeout_reaches_the_session`. The same tests pass at the reviewed head, in the full run and in five filtered runs. The run was the first build in a fresh worktree on a loaded machine, so a timing sensitivity under load is the likely cause; I did not reproduce it. Not caused by MIS-0042 (the commit holds only model tests).

A later mission could check the timeouts of the signal tests under load.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0042 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/create.rs"
commit = "7121400"
kind = "trap"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`mission_new_refuses_a_plan_without_the_three_fields_or_with_a_bad_one` passes on the stubbed code of `897a47c`, because the old plan already refused unknown keys, and was closed only by the later commits `d61e995` and `de19e08` (the accepted plan and the `list missions` check). On its own its refusals do not prove that the three keys are required. The final form does prove it, since the good plan is accepted at the head.

None needed; a trap for a reviewer who runs a test on the stub alone.
```

## Notebook upkeep

NB-0119 (lane part): the pid-only INT part is MIS-0036's. The lane part is fixed at this mission's head `7121400` (`orchestrate` carries the mission's lane through `run`, shown by `every_session_gets_the_missions_lane_and_the_model_of_its_role_and_round`): propose `fixed` for the lane part. The orchestrator's bookkeeping edits the note; I did not.
