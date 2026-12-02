# Review of MIS-0088

Reviewed head: d6872c7 (tests at 6ddc5b6, code at cc16c7d, made ready at 1840ddf). Lane `full`.

**Verdict: valid.**

Blocking findings: none. Chores: none.

Two notes need a human's eye (notebook candidates 1 and 2): a `review valid` recorded by the human sets the linked notes `fixed` by `human`, not by the reviewer role. And the inbox rule selects the inbox questions it wrote itself, so with the example rule an unanswered entry makes a new entry about it every `missions_since` missions.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings` (own target directory): no warning.
- `cargo test --workspace`: all pass. Model 676, cli unit 519, cli integration 885 passed and 1 ignored (already ignored), store 385, doctests 1 and 2. These counts match the report.
- The new tests on the old code: a worktree at 1840ddf with the five test files of d6872c7, in its own target directory, running `cargo test -p minifactory-cli --test cli -- rules:: init:: help::`. Result: 25 passed, 36 failed. The new tests that pass there are guards: `without_the_file_the_four_commands_...`, `a_file_with_no_rule_...`, `a_mission_a_person_wrote_shows_no_rule_line`, `a_plan_file_cannot_set_...`, `review_valid_of_a_mission_with_no_links_...` and `init::a_bare_repository_gets_no_rules_file_...`. The other passes are existing tests. This matches the report.
- The tests commit 6ddc5b6 compiles alone (`cargo test -p minifactory-cli --no-run`, exit 0).
- As uid 65534 (`setpriv`, binaries copied to `/tmp/nb88` in the pattern of `runnb.sh`): `rules:: init:: help::` gives 61 passed and 0 failed.
- Concurrency, five runs in a row: `race::` passed 5 of 5 each time, in 10.35, 10.29, 10.31, 10.30 and 10.31 s. Store `lock` passed 13 of 13 each time, in 36.15, 35.70, 35.40, 39.65 and 39.46 s.
- `git diff --stat 1840ddf d6872c7`: 17 code, test and doc files, all in `touches`, plus the mission folder. No dependency was added (`Cargo.toml` and `Cargo.lock` are unchanged).

## Checklist

R is `tests/cli/rules.rs` and I is `tests/cli/init.rs`.

| Line | Covering tests | Seen |
| --- | --- | --- |
| check: none, refused, bare | R `without_the_file_rules_check_...`, `a_file_the_model_refuses_...` (unknown key and duplicate name, one line, `fix:`, `state_of` equal), `in_a_bare_repository_...` | read, pass, fail on old |
| check lists mission, alert, inbox, none, `--json`, refs equal | R `a_rule_over_five_small_debts_...`, `a_critical_defect_lists_...`, `a_question_that_two_missions_outlived_...`, `every_rule_is_listed_in_file_order` | read, pass, fail on old |
| a read | R `rules_check_is_a_read_...`, `rules_check_is_listed_among_the_reads_...`, `tests/cli/help.rs`, unit test in `help.rs`; `Command::writes` gives `false` through an exhaustive match | read, pass |
| no file, same output | R `without_the_file_the_four_commands_...`, `a_file_with_no_rule_...`, every existing test | pass. My own check also passes: `note write` (debt and defect, text and JSON) and `question ask` print byte for byte what the 1840ddf binary prints, both with no file and with the commented file `init` writes |
| alert rule, human and coder | R `a_critical_defect_by_the_human_...`, `..._by_a_coder_...`, `the_json_of_a_write_gains_...`, `a_second_note_after_the_alert_...` | read, pass |
| inbox and mission rules | R `a_question_after_the_threshold_...`, `an_agent_question_...`, `the_fifth_small_debt_...`, `show_of_a_rules_mission_...` | read, pass |
| no rule decides | R `assert_only` in the three action tests, `no_rule_decides_...` (ref by ref, plus `draft`, `raised` and `open` statuses) | read, pass |
| refused file after `note write` | R `a_refused_file_after_note_write_...`, `a_proposal_that_cannot_be_written_...` | read, pass |
| rules after a verdict | R `review_not_valid_runs_...`, `review_valid_runs_...`, `a_reviewer_without_a_session_...` | read, pass |
| valid rule mission fixes | R `a_valid_rules_mission_sets_...`, `review_valid_of_a_rules_mission_prints_...`, `..._with_no_links_...`, `a_note_that_cannot_be_set_fixed_...` | read, pass. See note 1 for a verdict recorded by the human |
| plan file with `rule` or `links` | R `a_plan_file_cannot_set_...` | pass. It is a guard (`deny_unknown_fields`) |
| `init` | I `init_writes_the_example_rules_...`, `a_rules_file_already_there_...`, `init_run_again_...`, `a_bare_repository_...`, `the_written_file_without_its_prefixes_...`, `the_written_rules_do_nothing_...`, `an_untracked_rules_file_...` | pass. The bare test's null assertion also passes when the key is absent (note 3). I checked `init --json` in a bare repository myself: it prints `"rules":null` |
| preserved behaviour | the changed existing tests are listed below | yes, see note 4 |
| fmt, clippy, test | above | yes |
| report maps lines | the report's table | yes. One ruling is inaccurate: ruling 7 says that `rules check` on a file of comments prints nothing, but it prints `rules none` (`rules.rs:216`). The test only asserts that there is no `rule ` line. This is harmless |

## What I tried to break

- **`rules check` writes nothing.** In a scratch repository I took a hash of every ref, every file outside `.git/objects` and `.git/config`, then ran `rules check` and `rules check --json`. With no file, the hash is the same before and after (`1d07ac65…` both times). After a note was written, it is also unchanged. The tests cover a refused file and a file with proposals. Held.
- **Under the lock, after the command's write.** The code holds `writer` from the command's own write through `run_after` in all four commands, and it creates no second writer. `run_after` is called only from `note::create`, `question::ask`, `review::valid` and `review::not_valid` (grep). A failure turns into a `Ran` that is added to the output, and the exit code is not changed. Held.
- **Once per set under concurrent writes.** I used a scratch repository with a mission rule (`at_least = 5`, grouped by file) and an alert rule (`at_least = 1`). I ran 12 `note write debt` and 12 `note write defect --severity critical` at the same time, and repeated this five times (1 to 2 s each). Every run gave: every command exited 0, 2 missions with 5 disjoint debts each, 12 alerts each linking a different defect, no rule error, and `rules check` then listing `none` for both rules. Held.
- **Once per set across repeated runs.** The tests cover a second note after an alert and a sixth debt after a mission. With the inbox rule over three missions done in turn, every run proposes a new set, but the new set is the previous inbox entry (note 2).
- **No rule decides.** The tests compare refs one by one, and the mission is `draft`. In the concurrent runs, every mission was `draft` and every alert `raised`. Held.
- **`fixed` on a valid verdict.** The tests cover a run as the reviewer. As the human, in a scratch repository (two debts, the rule mission run to review, then `review valid MIS-0001` with no marker), the output is `fixed DBT-0001` and `fixed DBT-0002`, but `log DBT-0001` shows `fixed … human` (note 1).
- **Commented `init` file.** The commented file changes no command's output (the byte comparison above), and `rules check` lists no rule.
- **Bypass.** `Plan::rule` and `Plan::links` are set only by `Plan::of_proposal`, and `plan::read` sets them to none. `mission new` refuses them. Held.

## Process checks

- The tests commit 6ddc5b6 comes before the code commit cc16c7d. It compiles alone, and 36 of its new tests fail on the old code.
- Every touched file is in `touches`.
- The existing tests that changed:
  - `init.rs`: two line counts go from 2 to 4 because of the rules file's line and note.
  - `init_is_idempotent` now compares the two outputs after replacing `rules written` with `rules kept`.
  - `a_tracked_checks_file_adds_no_line_...` used to assert one line in all. It now asserts that no line mentions `checks.toml`. That is still the property it is named for, but it no longer catches an unexpected extra line.
  - `help.rs` gains `rules` in the Read list.
  - `common.rs`'s `is_note` also skips lines starting with `rules ` (note 4).
  - No other assertion moved.
- Code rules: there is no unwrap or panic outside tests. The new matches on `EntityId`, `MissionState`, `Action` and `RulesCommand` are exhaustive. The library and binary error conventions are kept.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0088 review 1, note 1"
file = "crates/minifactory-cli/src/review.rs"
commit = "cc16c7d"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`review valid` on a rule's mission sets its open debts and defects `fixed` with the actor of the command (`fix_linked(&writer, actor, …)`). When the human records the verdict, which `require_role` allows, the `fixed` events are by `human`. Milestone 3, read literally, says "the `fixed` event by the reviewer role". Reproduced in a scratch repository: two debts proposed MIS-0001, the mission was run to review, and `review valid MIS-0001` with no marker printed `fixed DBT-0001` and `fixed DBT-0002`, but `log DBT-0001` ends `fixed … human`. The checklist line and its test cover the reviewer only, and naming the actor who ran the command is consistent with how the rules' own writes are attributed. So this is not a block. The human decides which attribution is meant.

If the reviewer role is meant, pass `Actor::Agent(Role::Reviewer)` to `fix_in` and add one test: a few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0088 review 1, note 2"
file = "crates/minifactory-cli/src/rules.rs"
commit = "cc16c7d"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The inbox entry a rule writes is an open, non-blocking question, so the same inbox rule selects it once enough missions are done after it. `taken` only excludes notes that an open entry links, and an entry does not link itself. Reproduced: a rule with `types = ["question"]`, `blocking = false` and `missions_since = 1`, then three missions taken to `review valid` one after the other, gives QST-0002 linking QST-0001, QST-0003 linking QST-0002 and QST-0004 linking QST-0003. With DEC-0050's example (`missions_since = 10`), an unanswered entry adds a new one every ten missions. Each set is different, so "once per set" holds. The selection was settled in MIS-0087, which this mission puts out of scope.

A later mission would leave entities that carry a `rule` out of the facts in `rules.rs`, or out of the selection in the model (a few lines and one test). That is for the human to decide.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0088 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/init.rs"
commit = "6ddc5b6"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`a_bare_repository_gets_no_rules_file_and_the_json_says_null` asserts `json["rules"].is_null()`, which also passes when the key is absent. It passes on the code before the mission (1840ddf). This is the same pattern as NB-0182. The code does print `"rules":null`, checked by hand in a bare repository.

One line: assert that the key is present, then that it is null. The same applies to NB-0182.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0088 review 1, note 4"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "6ddc5b6"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`is_note` now skips every line that starts with `rules `, so `assert_one_line` ignores such a line from any command. The checklist allows assertion changes in `init.rs` and `help.rs` only. This is a shared helper, named in the report. Today only `init` and `rules check` print a line that starts with `rules ` (grep of `src/`), and the lines a rule's write adds start with `rule ` or `note `, so no command's assertion is loosened in practice. A later command that prints `rules …` after a write would pass `assert_one_line` unseen.

A later mission could narrow the skip to the two exact `init` lines: one line.
```

## Notebook upkeep

- NB-0182 (`tests/cli/init.rs`, the bare `init` null check) stays `open`. The new bare test repeats the pattern (note 3).
- The open notes on the other files this mission touched stay `open`: NB-0243 (`help.rs`, the `answer` line), NB-0165 (`read.rs`), NB-0238 and NB-0236 (`note.rs`). This mission's diff does not touch what they describe.
