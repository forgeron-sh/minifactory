# MIS-0022 review

Reviewed head: `346325e` on `claude/mis-0022-questions` (base `9ad1a88`). The standard is `mission.md` at that head. Lane `full`.

Review started 2026-11-25 19:40 UTC, finished 19:58 UTC.

## Verdict: valid

No blocking finding. No chore: the report holds every section and count the mission asks for.

## Commands

At `346325e`:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 81, CLI end-to-end 233, model 234, store 150, doc tests 0, 1 and 2; 0 failed |
| store `-- sync:: questions::` and CLI `-- sync:: race::`, five runs in a row | store 14 passed in 1.51, 1.37, 1.45, 1.40, 1.43 s; CLI 19 passed in 10.90, 10.92, 11.04, 10.86, 11.03 s. The report's counts (18 and 24) come from a wider filter; same result |
| `git diff --stat 9ad1a88 346325e -- crates/minifactory-cli/src/run.rs crates/minifactory-cli/src/run crates/minifactory-cli/src/session.rs crates/minifactory-cli/tests/cli/run_sessions.rs` | empty |

## Checklist

M is `crates/minifactory-model/src/question/tests.rs`, S is `crates/minifactory-store/tests/store/questions.rs`, Q is `crates/minifactory-cli/tests/cli/questions.rs`, I is `crates/minifactory-cli/tests/cli/inbox.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Model accepts text, 0–9 options, agent role; refuses blank text, ten options, blank option, line break, two equal, human; tests fail first | M `a_question_is_asked_by_each_agent_role`, `zero_to_nine_options_are_accepted`, `text_of_one_or_more_lines_is_accepted`, `blank_text_is_refused`, `ten_options_are_refused`, `a_blank_option_is_refused`, `an_option_with_a_line_break_is_refused`, `two_equal_options_are_refused`, `a_human_does_not_ask`; 13 of 17 fail at `8cea0ce` | yes |
| One answer accepted, second and earlier refused; `open` then `answered` | M `an_answer_is_accepted`, `a_second_answer_is_refused`, `an_answer_before_the_question_is_refused`, `each_state`; all fail at `8cea0ce` | yes |
| Store creates, reads, replays, lists, answers, syncs; snapshot = replay; refused answer writes nothing | S `a_question_lives_at_its_ref_and_its_counter`, `allocate_create_answer`, `a_creation_is_an_asking`, `questions_are_listed_with_their_strays`, `a_refused_answer_writes_nothing` (refs compared after each refusal), `a_question_reaches_a_second_clone_through_sync` | yes |
| `question ask`: live session of its role creates on the session's mission; each refusal exit 1, one line, `state_of` unchanged | Q `ask_creates_a_question_on_the_session_mission_for_each_role` (session on MIS-0002, not MIS-0001), `ask_with_options_records_them`, `ask_refuses_the_human`, `ask_refuses_without_a_known_session`, `ask_refuses_a_session_that_is_not_live_or_not_its_role`, `ask_refuses_each_field_rule`; every refusal goes through `refused()`, which checks the exit, the single line and `state_of`; 11 of 11 fail at `513eb3f` | yes |
| `question answer`: human records; refused for each agent role, answered (naming when), unknown, blank | Q `answer_records_the_answer`, `answer_refuses_each_agent_role`, `answer_refuses_an_answered_question_naming_when` (the time printed by the first answer must appear in the refusal), `answer_refuses_an_unknown_question_and_a_blank_answer`, `ask_and_answer_push_nothing` | yes |
| `inbox`: open question with `waits for an answer`, asking order, dropped once answered, text and JSON | I `an_open_question_waits_between_older_and_newer_items`, `an_answered_question_leaves_the_inbox`, `two_questions_in_their_asking_order` (asking order opposite to numbers), `inbox_with_questions_writes_nothing`; the first and third fail at `75d6fbc`, the second can fail (it asserts the exact item list after the answer) | yes |
| `list questions` with each `--where`, `show`, `log`, `board`, text and JSON, write nothing | Q `list_filters_by_state_and_mission`, `show_an_open_and_an_answered_question`, `log_gives_the_question_and_its_answer`, `board_lists_the_mission_questions`, `reading_questions_writes_nothing`; 4 of 5 fail at `75d6fbc` (`log` got its arm in milestone 2) | yes |
| Preserved behaviour; the four MIS-0024 paths untouched | full suite passes; the only existing test changed is `tests/store/group.rs` (one arm added to `unreachable!()`); diff of the four paths empty | yes |
| fmt, clippy, tests, code rules; sync and race 5 times | commands above. The new non-test code has no `unwrap(`, `panic!`, `let _ =` on a fallible result, `#[allow]` or `_ =>` on a project enum; `unwrap_or_default` on `lines().next()` only | yes |
| Report maps each line | `report.md`, "Checklist, line by line" | yes |

## What I tried to break

Scripts in `notes/review-1/` (`attack.sh`, and `seed.rs`, built in a scratch crate depending on the model and the store by path, which writes missions and sessions as `run` would).

- **Agent answers, human asks (Review focus 1).** The human with a valid `MINIFACTORY_SESSION` is refused ("a human decides and does not ask"). `MINIFACTORY_ROLE=human` and `MINIFACTORY_ROLE=` are refused by the strict marker before the gate. The four agent roles are covered by Q. Held.
- **Inbox consistency (Review focus 2).** Eight questions asked at once, one answered locally, one answered on a second clone and synced: the first clone's inbox listed exactly the six open ones. Held.
- **Concurrency.** Eight `ask` at once from one session: eight distinct identifiers `QST-0001`..`QST-0008`, counter consistent. Six `answer` at once on one question: one recorded, five refused with one line naming the time of the winning answer. Held.
- **Answered on two clones (normal use, two machines).** Both clones answer `QST-0003` before syncing: the second sync reports `diverged refs/minifactory/questions/QST-0003 … left as it is` and names the `git update-ref` that drops the local answer. Nothing is corrupted; it is the existing sync rule for every kind (note 3).
- **No live session (Review focus 4).** Unset, malformed, unknown, ended, lost and other-role sessions are covered by Q; my ended session through `seed end` was refused ("SES-0001 has ended"). The session check runs under the lock, after the field rules and before the allocation. Held.
- **Existing kinds (Review focus 3).** Every exhaustive match gained its arm; the model, store and CLI suites pass unchanged. `search` without `--type` does not read questions (note 1).
- **Public API bypass (full lane, step 4).** `Stored` and `NumberedId` stay sealed; `Stored::create` drops an answer given at creation and `validate` refuses a human role at the store (S `a_refused_answer_writes_nothing`). A question appended through `Store::append` with a session that does not exist is accepted: the liveness rule is the CLI's, as the mission places it. Not a finding.

## Process checks

- Tests before code for each milestone: `8cea0ce` → `6dfcc33`, `6fcca70` → `3c7ff3c`, `513eb3f` → `0f1f780`, `75d6fbc` → `b7ea4a5`. Each tests commit run in its own worktree and build directory: results as listed above, matching the report.
- `6fcca70` does not compile: the store library has no `Question` arm (`E0004` ×3), and neither does `6dfcc33`. The workspace is broken between the model's milestone and the store's, as NB-0079 records (note 4).
- Every touched file is inside `touches` or the mission folder. No dependency added; `Cargo.lock` unchanged.
- No assertion weakened: `group.rs` gains a pattern in an `unreachable!()` arm; `main.rs` of both test crates only declares the new module.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0022 review 1, note 1"
file = "crates/minifactory-cli/src/search.rs"
commit = "346325e"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`search <TEXT>` with no `--type` reads five kinds and leaves out sessions and questions, so a human looking for a question's text finds nothing: `search q3` prints `No match for "q3"`, while `search q3 --type questions` finds QST-0001. The mission does not mention search, so no line is false. Raised by the coder too.

Add `Question` (and perhaps `Session`) to the default kinds of `search`: a few lines and one test.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0022 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "346325e"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`minifactory()` removes `MINIFACTORY_ROLE` from the binary's environment but not `MINIFACTORY_SESSION`. A test suite run inside a `run` session inherits that variable, so a future test of a command that reads it could pass or fail by where it runs. `questions.rs` removes it itself. Raised by the coder.

Remove `MINIFACTORY_SESSION` in `minifactory()` as well: one line.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0022 review 1, note 3"
file = "crates/minifactory-cli/src/question.rs"
commit = "346325e"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A question answered on two clones before either syncs gives a diverged ref: the second `sync` refuses the push of that ref and its fix is `git update-ref …`, which drops the local answer. "Answered once" holds at the authority, but the human who answered second learns it only from the sync line, and the dropped answer is visible only in `log` before the update. This is NB-0027's rule for every kind; a question is the first entity two humans or two machines are likely to write at the same time from the inbox.

A later mission could make `sync` name a diverged question's two answers, or `question answer` warn when the clone is behind: a small change in `sync`'s output.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0022 review 1, note 4"
file = "crates/minifactory-store/tests/store/group.rs"
commit = "6fcca70"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

As in MIS-0020, the workspace does not build from the model milestone's code commit (`6dfcc33`) to the store milestone's (`3c7ff3c`): the store library lacks the new arms (`E0004` ×3 at `6fcca70`). Each tests commit still runs red as intended, at the crate level. A second occurrence of NB-0079.

The authoring rule NB-0079 suggests (the variant and every arm in one milestone) would remove it; a change to the write-mission skill.
```

## Notebook upkeep

Open notes on files this mission touched: NB-0004, NB-0006, NB-0007, NB-0012, NB-0014, NB-0015, NB-0016, NB-0019, NB-0021, NB-0023, NB-0024, NB-0026, NB-0027, NB-0033, NB-0034, NB-0040, NB-0042, NB-0055, NB-0056, NB-0066, NB-0074, NB-0076, NB-0078, NB-0084. The mission only added `Question` arms in those files; none is fixed or made obsolete, and all stay `open`.

- NB-0078 (free text printed raw): stays `open`; it now also covers a question's text and options, as the mission's accepted risks say.
- NB-0079 (a new `EntityKind` variant breaks every exhaustive match): stays `open`; this mission followed it for the matches (`group.rs` updated) but repeated the broken intermediate build (note 4).
