# MIS-0092 review

Reviewed head `bef7273` on `mis-0092`, base `7babfd5`. Lane `full`, difficulty high. Reviewer: fresh agent.

## Verdict

**valid.** No blocking finding, no chore. The three notes below are for the notebook. Two of them are tests that cannot fail for part of what they claim. The behaviour they should prove holds at the head: I reproduced it with my own tests (see "What I tried to break").

## Check case (DEC-0093)

`notes/checks.md` names `726c6b4`. `git diff --stat 726c6b4 bef7273` lists only `notes/checks.md` and `report.md` (59 lines added, no code). The record is complete: fmt, clippy, the workspace run with counts, and the times of the new end-to-end tests. So the case that applied is "head is the recorded commit", and I did not rerun the whole suite. MIS-0113 was building on the machine during my runs, with load averages from 4 to 8. I saw no timing failure.

## Commands (run by me at the head, coder's build directory)

| Command | Result |
| --- | --- |
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test -p minifactory-model --lib rule::` | 131 passed |
| `cargo test -p minifactory-cli --bin minifactory orchestrate::steward` | 6 passed |
| `cargo test -p minifactory-cli --test cli -- rules:: init:: orchestrate_steward::` | 87 passed, 18.7 s |
| each `orchestrate_steward` test alone (`--exact`, wall time including cargo) | no-session 2.2 s, refused file 1.7, running steward 0.9, exit 7 2.5, queue empty 0.9, interrupt 3.2, three missions 2.9, timeout 0.9, every 1 with JSON 2.6, no table 3.5. All under 10 s |
| `orchestrate_steward::` five times in a row | 10/10 passed each time: 10.9, 8.6, 7.6, 5.8, 5.3 s (load 8) |

## Old-code runs (worktrees outside the repository, own build directories, removed after)

- **CLI, at `7babfd5` with the four test files of `726c6b4` copied in:** 16 fail. These are `init::the_written_file_shows_the_steward_table_commented_out_after_the_header`, the changed `init::the_written_file_without_its_prefixes_...`, all five `rules::` steward tests except the no-table one, and nine of the ten `orchestrate_steward::` tests. Two pass: `rules::without_a_steward_table_the_text_and_the_json_have_no_steward` and `orchestrate_steward::without_a_steward_table_nothing_is_launched_and_nothing_is_said`. Both guard preserved behaviour, as the report says.
- **Model, at the tests commit `01e4256` (empty items):** the model's new tests need the new types, so they cannot compile on the base. The 14 new `rule::tests` tests fail there, and the 117 old ones pass.
- **Unit tests of `decide`, at the tests commit `4d2263f` (stub returning `Nothing`):** 4 fail. `nothing_is_said_below_every` and `a_running_steward_below_every_says_nothing` pass, because the stub answers `Nothing`. They are guards.

## Checklist

| Line | Covering test |
| --- | --- |
| `parse` accepts and refuses `[steward]` | `rule/tests.rs`: `a_steward_table_is_read_beside_the_rules_in_any_position`, `a_file_with_only_a_steward_table_has_no_rules_and_a_steward`, `a_file_without_a_steward_table_has_no_steward`, `a_steward_that_is_not_a_table_is_refused`, `a_steward_table_without_every_is_refused`, `an_every_that_is_not_an_integer_from_one_is_refused`, `another_key_of_the_steward_table_is_an_unknown_key` |
| `steward_due` count, boundary, coder end, `every - 1` | `without_a_steward_session_every_done_mission_counts`, `a_mission_done_in_the_second_of_the_end_is_not_counted_and_the_next_second_is`, `a_lost_session_is_a_base_at_its_lost_time`, `the_base_is_the_latest_end_among_steward_sessions`, `a_coder_session_that_ends_later_does_not_move_the_base`, `the_launch_is_false_one_below_every_and_true_at_every` |
| running blocks, stale does not | `a_running_steward_blocks_the_launch_whatever_the_count`, `a_stale_steward_neither_blocks_nor_is_a_base` |
| `rules check` values, JSON, `state_of` | `tests/cli/rules.rs`: `rules_check_says_how_many_missions_are_done_and_whether_a_steward_is_due`, `a_steward_session_that_ended_after_the_missions_resets_the_count`, `a_running_steward_session_blocks_the_launch_and_is_named` (each compares `state_of` before and after) |
| `every = 0` refused, no table gives no key | `a_refused_steward_table_exits_1_naming_the_file_and_the_key_and_writes_nothing`, `without_a_steward_table_the_text_and_the_json_have_no_steward` |
| one steward after MIS-0002 of three | `one_steward_follows_the_second_mission_and_precedes_the_third_coder` |
| never twice; exit 7 | `with_every_1_one_steward_follows_each_mission_and_the_json_lists_them`, the three-mission test (none after MIS-0003), `a_steward_that_exits_7_resets_the_count_and_changes_no_exit_code`, unit `an_attempt_that_recorded_no_session_is_not_tried_again`, e2e `a_launch_that_recorded_no_session_is_not_tried_again_in_the_same_run`. The exit-7 test cannot fail on the reset half (note 1). The reset holds at the head: my four-mission test passes |
| running steward blocks in `orchestrate` | `a_running_steward_session_blocks_the_launch_and_the_run_still_merges` |
| interrupt during the steward | `an_interrupt_during_the_steward_session_ends_the_run_between_missions` (20 s deadline, `interrupted` end, MIS-0002 `not-reached`, exit 1) |
| no table, refused file, queue empty | `without_a_steward_table_nothing_is_launched_and_nothing_is_said`, `a_refused_rules_file_launches_none_says_so_and_the_queue_merges`, `an_empty_queue_with_the_table_says_queue_empty_and_nothing_else`. The existing orchestrate tests pass in the recorded run |
| `init` example | `init::the_written_file_shows_the_steward_table_commented_out_after_the_header`. The changed assertion of `the_written_file_without_its_prefixes_...` matches the one the mission names. "Every line commented" is held by the existing `init_writes_the_example_rules_commented_out_and_says_so` |
| docs | `git diff 7babfd5 726c6b4 -- docs/getting-started.md`: the paragraph names the table, `every`, the launch by `orchestrate`, the blocking by a running steward, the `steward` line and `run --steward`. The output row gains the two lines |
| preserved behaviour, touches | `git diff --stat 7babfd5 bef7273`: only files in `touches` and the mission folder. The diffs of the existing tests are the `refusal` arm, two `steward: None` and one import line in `rule/tests.rs`, and the one named assertion in `init.rs`. No assertion was weakened. No `Cargo.toml` change |
| fmt, clippy, tests | my runs above, and the recorded run |
| report maps lines to proofs | `report.md`, "Checklist, by proof" |

## Process checks

- **Tests before code:** each milestone has a tests commit before its code commit (`01e4256`, `86ec271`, `4d2263f`, `33987d8`). `4c04651`, a code commit, also edits two tests, and both edits make them stricter. In `steward/tests.rs`, `"no session"` became `"no steward session"`. In the e2e test, a count of the literal `"{lane}"` became a count of `"cannot run the steward"`; the old count could not see the refusal.
- **Each tests commit compiles alone:** `86ec271`, `4d2263f` and `33987d8` build with `cargo test --no-run`, and `01e4256` builds and runs. The `wip` commit `cff0784` does not build: it adds `mod steward;` with no file (`error[E0583]: file not found for module steward`). It is not a tests commit, and the report says it "compiles" and "holds the m3 unit tests". Both statements are wrong: it holds only the `mod` line (note 3).
- **Dependencies:** none added.

## The coder's points

- **The suppressed retry still prints a `steward not launched after <id>` line.** The mission prints that line when the launch "recorded no session", and a retry suppressed for that reason reads naturally as that case. Saying nothing would hide why a due steward did not start. Not a finding.
- **`stewards` entries always carry `after`, `session` and `cause`, with null for the field that does not apply.** The mission names those three keys and says nothing about omitting one. Not a finding.
- **The `wip` commit:** note 3.
- **The 6.1 s test** measured 3.5 s alone here. It is under 10 s either way.

## What I tried to break

- **Model, from a scratch crate outside the repository with path dependencies.**
  - `parse` accepts `steward = { every = 2 }` and gives no rules.
  - It refuses `[steward.x]` as `unknown key steward.x` and `every = true` as `steward.every is not an integer`. It refuses `[[steward]]` and `steward = []` as `steward is not a table`, and `every = 9223372036854775807` with the `positive` cause.
  - With a `[steward]` table first, a bad `[[rule]]` still refuses the file with the rule's cause.
  - `steward_due`:
    - With a lost base at 100 and missions done at 100, 101 and never, it gives `done 1`.
    - A `TimedOut` end resets like any end.
    - A running steward 2 beside an ended steward 1 gives `running SES-0002, launch false`, with the base still the ended one.
    - With two running stewards, 5 and 3, it names 3.
    - A running coder session does not block.

  All as the mission says.
- **The exit-7 reset, end to end** (scratch worktree at the head, an extra test in the copy). With `every = 2`, four missions and `STEWARD_MODE=exit7`, the launches are coder, reviewer, coder, reviewer, steward, coder, reviewer, coder, reviewer, steward. That is one steward after MIS-0002 and one after MIS-0004, so the failed end resets the count. Then I made the mutation "an `Exited { code: 7 }` end is not a base" in `steward_due`. My test fails, but `a_steward_that_exits_7_resets_the_count_and_changes_no_exit_code` still passes (note 1).
- **`--timeout` passing**, with the same mutation run (the `--timeout` argument dropped from the steward launch). `the_timeout_is_passed_on_to_the_steward_run` still passes (note 2).
- **JSON output.** `orchestrate --json` with a steward launched prints exactly one JSON line, `{"merged":true,"missions":[...],"stewards":[{"after":"MIS-0001","cause":null,"session":"SES-0003"}]}`. The child `run --steward` adds nothing to stdout, and the text run has no stderr.
- **An interrupt while a steward hangs after the last mission.** I sent SIGTERM to the `orchestrate` pid alone. The run exits 1 with `orchestrate interrupted: the last mission merged, then interrupted`, and the steward session ends `Interrupted`. That matches what an interrupt gives today.
- **Read for bypasses.** The decision goes only through `after_mission`, then `attempt`, then `decide`. The rules file is read from `store.workdir()` at each point. The child is started without `current_dir`, so it runs in the directory `orchestrate` was started in, and without `MINIFACTORY_QUIET_AGENT`. No second path launches a steward.

No `minifactory` process was left after my runs.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0092 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/orchestrate_steward.rs"
commit = "726c6b4"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`a_steward_that_exits_7_resets_the_count_and_changes_no_exit_code` uses `every = 1` and two missions, so a steward is due after each mission whether or not the exit-7 end resets the count. The test cannot fail on the "still resets the count" half of its checklist line. I mutated `steward_due` so that an `Exited { code: 7 }` end is not a base, and the test still passed. A test with `every = 2` and four missions failed under the mutation and passes at the head (stewards after MIS-0002 and MIS-0004 only). The behaviour is right, and only the proof is weak. Not blocking: no line's behaviour is false.

Cheap: change the test to `every = 2` over four missions and assert the agent log order.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0092 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/orchestrate_steward.rs"
commit = "726c6b4"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`the_timeout_is_passed_on_to_the_steward_run` runs `orchestrate --timeout 120` and checks only that one steward session exists. With the `--timeout` argument dropped from the launch in `orchestrate/steward.rs`, it still passes. Milestone 3 asks that `--timeout` be passed on. The code passes it (read), but no test shows it. Not a checklist line, so not blocking.

Cheap: `--timeout 1` with `STEWARD_MODE=hang`, asserting that the steward session ends `timed_out` and the queue goes on.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0092 review 1, note 3"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "cff0784"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The commit `cff0784`, titled `wip`, adds only `mod steward;` to `orchestrate.rs`, with no `orchestrate/steward.rs`. It does not compile (`error[E0583]: file not found for module steward`), so a `git bisect` stops on it. The report says it holds the m3 unit tests and compiles, and both statements are wrong. It is not a tests commit, so the tests-first rule holds. History hygiene only.

Nothing to do on this branch unless it is squashed at merge. The coder skill could say that every commit builds.
```

## Notebook upkeep

Open notes on files this mission touched: NB-0263 and NB-0270, both on `crates/minifactory-cli/src/init.rs`. This mission changed only `EXAMPLE_RULES` there, so neither is fixed or made obsolete: both stay `open`.
