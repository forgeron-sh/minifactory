# MIS-0093 review

**Reviewed head:** `bd8c654` (coder's work `f4a7f7b..bd8c654`, branch `wt93`).
**Verdict: valid.**
**Blocking findings:** none. **Chores:** none.

## Commands

At `bd8c654`, exported to a clean directory with its own build directory.

- `cargo fmt --check`: ok. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace` as root: cli unit 520, cli integration 896 (1 ignored), model 677, store 385, doc 1 and 2. All pass on a second full run. On the first full run `run::a_run_stopped_right_after_its_end_has_already_kept_the_log` failed once; it passes alone three times in a row (see note 3).
- `cargo test --workspace` as the non-root user `ubuntu` (copy of the tree, own `CARGO_HOME` and target): the same counts, all pass.
- Store tests (385) five times in a row: 58, 53, 50, 63 and 71 seconds, all pass. `race::` tests (5) five times: 10.4 to 10.9 seconds each, all pass.

## Checklist

| Line | Covering test | Fails on the old code |
| --- | --- | --- |
| 1 roles | `notes::an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is` (four roles of `AGENTS`) | guard, passes before by design |
| 2 gates | `notes::a_gate_with_an_authority_ends_with_what_sends_it` (acknowledge, close added) | guard |
| 3 human verdict | `rules::a_valid_verdict_recorded_by_the_human_sets_the_open_debt_fixed_by_the_human` | guard |
| 4 factoring | diff and the whole suite; `Kind::view` once, `stored_note!` once; the eight other impls untouched | n/a |
| 5 `check_line` | `note::tests::a_line_refuses_the_unicode_line_and_paragraph_separators_and_accepts_a_space` | fails |
| 6 titles, reason, import | `notes::a_title_holding_a_unicode_line_separator_is_refused_for_each_type_and_writes_nothing`, `notes::a_reason_holding_a_unicode_paragraph_separator_is_refused_and_the_debt_stays_open`, `import::tests::a_title_holding_a_unicode_line_separator_is_skipped_as_a_refused_title` | all fail |
| 7 alert | `notes::an_alert_with_only_a_code_link_is_refused_without_an_identifier` | fails |
| 8 fourteen kinds | `notes::a_missing_link_names_what_is_missing_and_the_fix_of_its_kind_through_each_caller`, `notes::a_missing_drive_link_keeps_its_names_line_and_names_the_drives_fix` | both fail |
| 9 list, search | `read::list_of_a_note_type_is_a_usage_error_...`, `search::search_of_a_note_type_is_a_usage_error_...` | both fail |
| 10 help | `help::the_help_says_anyone_answers_an_open_question_blocking_or_not` | fails |
| 11 claims | `notes::show_prints_one_line_per_claim_in_claim_order_and_none_when_there_is_none` | fails |
| 12 questions | `questions::a_question_gives_null_where_it_has_no_mission_or_no_session_in_show_and_in_list` | fails |
| 13 notebook | `grep` of `status` and `disposition` on the nineteen files: all match the checklist | n/a |
| 14 preserved | see the rulings below; `git diff --stat` lists only files in `touches` and the mission folder | n/a |

Each tests commit (`d9a9931`, `1ecb1b3`, `52892d1`, `01d9b65`) compiles alone and was run in its own build directory. The failures are exactly the new tests listed above, plus the initiative test the mission names (it fails at `01d9b65`, as the mission intends). Milestone 1 tests pass there, as the mission says.

## The coder's rulings

1. **`note claim`: existence checked before the model's claim-link refusal.** Accepted. Checklist line 8 requires a missing link of each of the fourteen kinds to be refused with `does not exist` through `note claim`, and the model refuses a non-claim kind first, so the line cannot be met otherwise. The check comes after the refusals of role and status (the model's own order), and an existing link of a non-claim kind keeps the model's line. Not a blocking finding; the mission left this room and the coder named the cost in the report.
2. **Second changed test** (`show_of_a_human_question_at_the_project_prints_project_a_dash_blocking_and_its_links`: `mission project` to `mission none`, `session -` to `session none`). Respects the mission, not blocking. Milestone 4 says "The plain lines of `show <QST-ID>` follow the JSON ... `mission none` and `session none`", and checklist line 12 says `show <QST-ID>` prints `mission none` and `session none` for the project question. This test asserts those same plain lines, so the change is the one the mission requires; only the "apart from" list of line 14 is incomplete. The change replaces a value, it does not weaken: `scope project`, `blocking`, paths and the human form are unchanged, and the coder named the test in the report. Recorded as a mission inconsistency in the notebook candidates.
3. **Factoring.** The six `Stored` impls became one `stored_note!` macro whose per-type field lists are identical to the six old `create` bodies (checked line by line in the diff: Debt and Defect reset status, claims, record; Risk, Note, Trap status and record; Alert status, acknowledged, closed). `id`, `definition_id` and `written_alone` are the same text. No encoding code is touched, so stored bytes cannot change; the store tests (385), which round-trip all six types, pass five times. `Kind::view` now reads `Noted::entry`; the status comes from `as_str` where it came from `to_string`; every view assertion in the suite passes unchanged.
4. **U+2028/U+2029 on read.** An accepted risk in the mission. `check_line` runs in `NoteBase::check_content`, so a stored note holding either character is refused on read; none of the 244 imported files has one. Not blocking.

## What I tried to break

- With the built binary in a scratch repository: `note write note --title "a<U+2028>b"` is refused (`holds a control character`); an alert with only a code link is refused with no `ALR-`; `--link MIS-0009` gives `MIS-0009 does not exist ... fix: minifactory list missions`; `--link NTE-0009` gives `fix: minifactory notes --type note`; `list debts` and `--json list debts` exit with the `notes --type debt` fix; `list nothing` keeps clap's line; a plain note still writes. No failure.
- Public API path (full lane, step 4): `point_at` lost its `fix` argument, so no caller can pass a fix that disagrees with the target's kind; the three callers use the one function. `check_line` is the only gate for titles and reasons and all six types and `obsolete` go through it. No bypass found. No concurrency invariant is touched by this mission, so no thread attack was needed beyond the repeated store and race runs.

## Process checks

- Tests committed before code in each milestone. Every changed file is inside `touches`. No dependency added.
- Changed existing tests: `alert::tests::an_alert_with_no_entity_link_is_refused_at_writing` (the identifier assertion replaced by the new message, as the mission requires), the initiative question test (named by the mission), the second question test (ruling 2). No other assertion changed; the milestone 1 tests only gained cases.
- `CLAUDE.md` rules: no unwrap, panic or unchecked index found in the diff; exhaustive matches kept (the `Failure` helper `note_word_refusal` uses `_ => return None`, the safe answer, on a string, not a project enum).

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0093 review 1, note 1"
file = "work/missions/MIS-0093-note-refusals-and-outputs-say-what-they-mean/mission.md"
commit = "bd8c654"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The mission's preserved-behaviour line names one existing question test as changed, but milestone 4 and checklist line 12 also change the plain lines asserted by `show_of_a_human_question_at_the_project_prints_project_a_dash_blocking_and_its_links`. The coder changed it and said so.

An author writing a mission that changes a printed line greps the tests for that line and names every test it touches; a minute of work.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0093 review 1, note 2"
file = "crates/minifactory-cli/src/main.rs"
commit = "bd8c654"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`note_word_refusal` takes the first argument not starting with `-` as the command. Today the only global option is `--json`, which takes no value, so it is right; a future global option with a value would make `list debts` fall back to clap's bare line.

A later mission adding such an option reads the command from the parsed subcommand instead; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0093 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/run.rs"
commit = "bd8c654"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`run::a_run_stopped_right_after_its_end_has_already_kept_the_log` failed once (assertion `left == right`) in a full `cargo test --workspace` run as root at `bd8c654`, next to the cli suite running in parallel; it passed alone three times and in the next two full runs (root and non-root). The mission touches nothing near it; probably a timing dependence under load. Not reproduced on demand.

A later mission reads the test's wait and makes it wait on the log rather than on time; size unknown until reproduced.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0093 review 1, note 4"
file = "crates/minifactory-model/src/note.rs"
commit = "bd8c654"
kind = "design"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`NoteError::NoEntityLink` keeps a `note` field that its message no longer prints. The coder kept it so the tests commit compiled alone.

A later mission removes the field and its two or three construction sites; trivial.
```

## Notebook upkeep

The nineteen notes the mission closes are set as the checklist says. No other open note is on a file this mission touched that I can show `fixed` or `obsolete` without a reproduction.
