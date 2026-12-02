Complete: 14 of 14 checklist lines covered; format, lint and tests pass on the commit that adds this report (code at 4599aa5).

## What was built

Milestone 1: `rule::parse` (`rule/parse.rs`) reads the file as a generic TOML table, so each refusal names the rule and the key. `RuleSet`, `Rule`, `Action`, `RuleName`, `NoteType`, `ScopeKind`, `Grouping` and `RuleError` (`NotToml`, `UnknownKey`, `Refused`) are in `rule.rs`. The model gains `toml`, with a comment.

Milestone 2: `Mission` gains `rule` and `links`, `Alert` and `Question` gain `rule`, all with the serde default and skipped when empty. `Facts`, `NoteFacts` (one `of_*` function per type) and `MissionFacts::new` are in `rule/facts.rs`.

Milestone 3: `rule::evaluate`, `Proposal`, `Proposal::mission`, `Proposal::milestone` (`rule/evaluate.rs`), `Alert::raise_by_rule` (`alert.rs`) and `Question::ask_by_rule` (`question.rs`), refusing a proposal of another action with `ProposalError::WrongAction`.

## Checklist

All tests are in `crates/minifactory-model/src`: R = `rule/tests.rs`, A = `alert/tests.rs`, E = `entity/tests.rs`, Q = `question/tests.rs`.

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| parse accepts | R `the_example_rules_parse_into_the_values_written`, `a_file_of_comments_and_an_empty_file_hold_no_rules`, `a_rule_using_every_optional_key_a_type_set_allows_parses`, `a_status_may_belong_to_only_one_listed_type...` | the three example rules with every value asserted; comments; empty; every optional key (see ruling 1) | failed on 0dd53a9, pass |
| parse refuses | R, one test per input through `refuses!`, plus loops over the three actions for titles and over the properties for empty lists | every input of the line, each asserting rule (name, or position) and key | failed on 0dd53a9, pass |
| stored before reads back byte for byte | E `a_mission_stored_before_rules...`, A `an_alert_stored_before_rules...`, Q `a_question_stored_before_rules...`, and `..._with_a_rule_..._reads_back_equal` | fixed JSON string per entity; with fields set | pass before and after the code: they guard preserved behaviour, the serde default alone does it |
| `NoteFacts` of each type | R `the_facts_of_*` (debt, imported debt, defect, risk, plain note, trap, alert in each status, question open and answered and blocking, mission) | seven types, no foreign property, empty properties of an imported debt | failed on 0dd53a9, pass |
| each filter alone | R `a_note_of_an_unlisted_type...` to `a_note_whose_code_links_match_no_glob...` (type, status, scope kind, six property tests, empty property for each of the six, blocking, files) | a note on each side | failed on 0dd53a9, pass |
| `missions_since` | R three tests | after T, at T, running or abandoned | one passed on the stub (expects none), see section 5 |
| `at_least` | R `with_three_notes_and_at_least_three...` | three give one in id order (given out of order), two give none | failed on 0dd53a9, pass |
| acting once | R `a_note_linked_to_a_<state>_mission...` for the six open states, raised and acknowledged alert, open question; done, abandoned, closed alert or answered question, other rule or no rule | one test per case | failed on 0dd53a9 for the "not counted" and the "counted" cases, pass |
| `group = "file"` | R five grouping tests, plus `grouped_notes_taken_by_an_open_proposal...` | per file in path order, two-file note kept by the first path, group of one, no code link, below threshold consumes nothing | pass |
| body | R three body tests | first line, `File:` line, mission note lines, none for alert and inbox | pass |
| builders | A `raise_by_rule_*`, Q `ask_by_rule_*`, R `a_proposal_builds_*` | every agent role and the human, levels, refusal without a session (and a human with one), another action's proposal | failed on 0dd53a9, pass |
| no I/O, `toml` only | read of `rule.rs`, `rule/parse.rs`, `rule/facts.rs`, `rule/evaluate.rs`: no `std::fs`, `std::env`, `std::io`, `std::process` | n/a | `git diff --stat` shows `Cargo.toml` gaining `toml` with a comment |
| preserved behaviour | whole workspace | no assertion of an existing test changed; `git diff --stat 56d7ac1 HEAD` lists only `touches` and this folder | below |
| fmt, clippy, test | commands below | n/a | below |

## Commands on the final commit

- `cargo fmt --check -p minifactory-model`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: all pass. Model 676 passed (556 before this mission, 120 new); cli unit 519; cli integration 846 passed, 1 ignored (already ignored); store 385; doctests 1 and 2 passed.

## Tests run against the code before the change

Tests commit 0dd53a9 holds compiling stubs: `parse` returns no rules, `evaluate` no proposals, the facts functions blank facts, the builders refuse. On it `cargo test -p minifactory-model --lib` gave 562 passed, 114 failed. Failed: every accepting parse test, every refusing parse test, every facts test, every selection, acting-once, grouping, body and builder test that expects a proposal or an entity. Passed on the stub and expected to: the three serialization-before tests and their "reads back equal" twins (the fields exist in the stub, the serde default does the rest), and the tests that expect no proposal (`a_note_is_not_counted_when_one_mission...`, `..._running_or_abandoned`, `a_note_with_no_code_link_is_in_no_group`, `a_proposal_of_another_action...` for Alert and Question builders only fail through the expected refusal kind). I did not run a separate old-code worktree: no test guards a fix.

## Commits that changed tests

Only 3eebf32..4599aa5 touch tests: ece669f changed one literal in `the_facts_of_a_plain_note_hold_no_property` (`NOT-0006` to `NTE-0006`, the real prefix of a note). Setup, no assertion weakened. No existing test changed.

## Decisions where the mission left room

1. "A rule using every optional key at once" cannot hold every property: no type set has them all. The test uses `defect` with severity, effort, evidence, actor, scope, files, `missions_since`, `group` and a `propose` action, and shows `priority`, `level` and `blocking` in their own accepted rules. Cost if wrong: a reviewer wants one rule per property set, which the tests already show.
2. `NoteFacts` also holds `title`, since the mission body lists `- <ID> <title>`. Cost: one extra field MIS-0088 fills.
3. The body is its lines joined by one line break, no blank line.
4. Refusal keys are paths (`propose.lane`, `alert.level`, `inbox.title`), `action` for none or two tables, `propose` for the types refusal. A missing name, a non-string name and a duplicate name are refused by position with key `name`. A `rule` that is not a list of tables is reported as `NotToml`.
5. One tests commit for the three milestones, because the stubs and the fields are shared.
6. `NoteFacts` gives no rule, no link and not open for the five types that cannot be a proposal. `Alert::raise_by_rule` and `Question::ask_by_rule` live in `alert.rs` and `question.rs`, the helpers `Proposal::wrong_action` and `links` are crate-private.
7. A group takes a note by the first path in byte order among those where the group reaches the threshold, not by the first link of the note.

## Assumptions that turned out false

The mission says `[[rule]]` unknown keys are refused "at every level", which a derived `deny_unknown_fields` reader would do without naming the rule; reading a generic table was needed for the checklist's "naming the rule and the key".

## Not done

Nothing of the checklist. Nothing outside the model, as the stop conditions required: no construction outside `crates/minifactory-model` broke (`Cargo.lock` gained only `toml`).

## Notebook candidates

None.
