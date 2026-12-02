Complete: 15 of 15 checklist lines covered; format, lint and tests pass (code at cc16c7d, tests at 6ddc5b6).

## What was built

Milestone 1: `rules.rs` with `rules check` (`Command::Rules`, `RulesCommand::Check`, classed a read in `Command::writes`, `rules` last in the Read circle of `help.rs`). Facts come from `read::listed` of the seven note types and the missions; a done mission's time is found by replaying its log (`done_time`) and only for a mission now `done`.

Milestone 2: `rules::run_after(writer, actor, session, from)` runs inside the command's writer after its write. `note::create` and `question::ask` call it. The mission goes through `mission::create` (now `pub(crate)`) from a `Plan` that gains `rule` and `links` (`Plan::of_proposal`, built from `Proposal::mission` and `Proposal::milestone`); the alert through `Alert::raise_by_rule`; the question through `Question::ask_by_rule`. `show <MIS-ID>` prints `rule <name>` and a `link <type> <ID> <status> <title>` per linked note after its other links.

Milestone 3: `review valid` and `review not-valid` call `run_after`; `review valid` first sets each linked `open` debt and defect fixed through `note::fix_in` (the move `note fix` makes, under the lock already held).

Milestone 4: `init` writes the commented example rules (`create_new`, so a file already there is never touched), prints `rules written|kept`, a `note` when the file is not tracked, and `rules` in the JSON. `docs/getting-started.md` gains a Rules section.

## Checklist

All tests are in `crates/minifactory-cli/tests/cli`: R = `rules.rs`, I = `init.rs`.

| Line | Tests | Evidence |
| --- | --- | --- |
| `rules check`: none, refused, bare | R `without_the_file_rules_check_says_none_and_exits_0`, `a_file_the_model_refuses_...` (unknown key, duplicate name; one line, names the file and the cause, nothing written), `in_a_bare_repository_rules_check_exits_1` | fail on the stub, pass |
| lists mission, alert, inbox, none, `--json`, refs equal | R `a_rule_over_five_small_debts_...`, `a_critical_defect_lists_...`, `a_question_that_two_missions_outlived_...` (one done and one running gives none), `every_rule_is_listed_in_file_order`; each compares `state_of` before and after | fail on the stub, pass |
| a read | R `rules_check_is_a_read_that_a_malformed_marker_does_not_stop`, `rules_check_is_listed_among_the_reads_and_nowhere_else`; `help.rs` unit test `every_command_is_in_one_circle_...`; `tests/cli/help.rs` `the_help_lists_work_then_read_in_their_order` | pass (the help entry is in the stub commit) |
| without the file the four commands print as before | R `without_the_file_the_four_commands_print_what_they_always_printed` (text and JSON of each of the four), `a_file_with_no_rule_leaves_the_output_unchanged_too`; every existing test | pass before and after: they guard preserved behaviour |
| alert rule, human and coder | R `a_critical_defect_by_the_human_...`, `..._by_a_coder_...` (author role and session, project scope, links the defect, rule set, `raised`), `the_json_of_a_write_gains_...`, `a_second_note_after_the_alert_proposes_nothing_more` | fail on the stub, pass |
| inbox and mission rules | R `a_question_after_the_threshold_...`, `an_agent_question_...`, `the_fifth_small_debt_...` (draft, touches the file, five links, one milestone and a drive, listed by `status`, sixth debt proposes nothing), `show_of_a_rules_mission_...` | fail on the stub, pass |
| no rule decides | `assert_only` in the alert, mission and question tests, and R `no_rule_decides_...`: every ref but the counters is what it was, the new refs are exactly the command's own and the rule's; statuses `open`, `raised`, `draft` | fail on the stub, pass |
| refused file after `note write` | R `a_refused_file_after_note_write_...` (text and JSON `rules_error`, exit 0, only the note written); R `a_proposal_that_cannot_be_written_...` (a stale `.lock` on the alert's ref gives `note rule <name> failed: ...`) | fail on the stub, pass |
| the rules after a verdict | R `review_not_valid_runs_the_rules_after_the_verdict`, `review_valid_runs_the_rules_after_the_verdict`, `a_reviewer_without_a_session_...` | fail on the stub, pass |
| valid rule mission fixes its notes | R `a_valid_rules_mission_sets_...` (two debts and the open defect `fixed` by `agent:reviewer`; the fixed debt, the obsolete defect and an unlinked debt unchanged; only those refs moved; `rules check` then lists none), `review_valid_of_a_rules_mission_prints_...`, `review_valid_of_a_mission_with_no_links_...` (no line, no key), `a_note_that_cannot_be_set_fixed_...` | fail on the stub, pass; the no-links test passes before as a guard |
| plan file with `rule` or `links` | R `a_plan_file_cannot_set_the_rule_or_the_links` | passes before and after (a guard: `deny_unknown_fields`) |
| `init` | I `init_writes_the_example_rules_...`, `a_rules_file_already_there_...` (empty, invalid TOML, a rule), `init_run_again_...`, `a_bare_repository_...`, `the_written_file_without_its_prefixes_...` (lists the three rules), `the_written_rules_do_nothing_...`, `an_untracked_rules_file_...` | fail on the stub, pass; the bare test passes before (a missing key reads null) |
| preserved behaviour | `git diff --stat 1840ddf HEAD` lists only `touches` and this folder | below |
| fmt, clippy, test | below | below |
| this report | this table | n/a |

## Commands

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace` (at cc16c7d): model 676 passed; cli unit 519; cli integration 885 passed, 1 ignored (already ignored; 846 before, 39 new); store 385; doctests 1 and 2.
- Tests seen failing: the tests commit 6ddc5b6 holds a stub `rules check` that fails and the unchanged rest. On it 35 of the new `rules::` and `init::` tests fail. Passing there, as expected: guards (the four commands without the file, a plan file with `rule`, no-links valid, a person's mission shows no rule, an empty file adds nothing, the bare `init` JSON).
- Concurrency: `race::` (5 tests) run 5 times in a row, all passed. Store `lock` tests (13) run 5 times in a row, all passed.
- Unprivileged: the `rules::` and `init::` tests run as uid 65534 (`setpriv`) from the built test binary: 53 passed. No test of drive folders or permissions changed.

## Changes to existing tests

- `tests/cli/init.rs`: `init_records_origin_...` and `init_without_origin_...` count 4 lines instead of 2 (the rules file's line and note); `init_is_idempotent` compares the two outputs but for `rules written` against `rules kept`; `a_tracked_checks_file_adds_no_line_...` asserts no line about `checks.toml` instead of one line in all. Each is the count or comparison of lines `init` now prints, no other assertion moved.
- `tests/cli/help.rs`: the Read list gains `rules`.
- `tests/cli/common.rs`: `is_note` also skips lines starting `rules `, since 28 test files run `init` through `assert_one_line`. A helper, not an assertion.

## Decisions where the mission left room

1. The JSON `notes` of a written entity is the list of IDs (the text line says the count), as in `rules check`. Cost if wrong: one key's type.
2. `rules` and `rules_error` are added to the JSON, and lines to the text, only when a rule wrote something or stopped. A file holding no rule, or no proposal, prints what the command printed: `init` now writes a commented file into every repository, and a `rules: []` would have changed every note write after it.
3. An agent's session for a verdict (no session of its own) is read from the environment only when a proposal needs an author; without it the run says `note rules not run: ...` and writes nothing. Cost: a reviewer outside `run` sees the note only when a rule fires.
4. The run stops at the first proposal that fails; later ones wait for the next run.
5. A failed `fixed` move adds `not_fixed: [{id, cause}]` to the JSON, beside the `note <ID> not fixed` line. A linked note that is missing from the clone is reported the same way.
6. `init` adds a `note` for `rules.toml` when git does not track it, in the form of the `checks.toml` one, since a mission's worktree reads its own copy. The intro lines of the example file start with `## ` so that stripping `# ` leaves them comments.
7. `rules check` with the file missing prints JSON `{ "rules": [] }`; with a file of comments it prints nothing (no rule, no line).

## Not done

Nothing of the checklist. Nothing outside `touches` changed.

## Notebook candidates

None.
