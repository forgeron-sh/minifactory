# MIS-0084 review 1

Reviewed head: 7d2d32f (work 897d26a..7d2d32f; code final at e3adba8; 114ac80 adds the MIS-0085 and MIS-0086 drafts and is not reviewed). Lane full, difficulty high.

**Verdict: valid.** No blocking finding. No chore.

## Checks at 7d2d32f

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast`: CLI unit 519, CLI end to end 822 (1 ignored, pre-existing), model 528, store 364, doc tests 1 and 2; 0 failed. Matches the report.
- `git diff --stat 897d26a..7d2d32f`: every code, test and doc file is in `touches`; the rest is this mission's folder and the two draft missions of 114ac80. No `Cargo.toml` change. No commit after e3adba8 touches `crates/` or `docs/`.
- Order: each tests commit (8e143df, ed4214e, 4b58dd3) precedes its code commit (4b26656, bae654a, e3adba8). 8e143df carries a model stub so it compiles; the report says so.
- Added source lines hold no `unwrap`, `panic!`, `#[allow]`, `let _ =` or `expect(`. `check_scope_exists` matches `InitiativeStatus` exhaustively; the `matches!` in `write_refusal` and `rule` only widen the set of exit-3 refusals.

## Full-lane steps

**Tests commits alone** (worktree in the scratchpad, own `CARGO_TARGET_DIR`): `cargo check --workspace --tests` passes at 8e143df, ed4214e and 4b58dd3.

**New tests against the old code.** The model and store tests cannot compile against 897d26a (`SessionPlace`, `NoteScope::Initiative(_)`); the coder ran them against the stub of 8e143df instead. The 18 new end-to-end tests were run from the reviewed test binary against the binary built at 897d26a (`CARGO_BIN_EXE_minifactory` pointing at it): all 18 fail. As a control, `notes::` on the old binary passes 51 and fails 8 (the new and changed ones).

**Changed existing tests.** Model tests of the six types, `question/tests.rs`, `note/tests.rs`: `Some(mis(7))` becomes `place(7)` (setup); every `InitiativeScope` assertion is replaced by an accepted write, `NotItsInitiative`, or `validate() == Ok` for a stored note at an initiative; the mission and project assertions are kept unchanged (read in `debt/tests.rs`). The two serialization assertions of `note/tests.rs` move from `"initiative"` to `{"initiative":"INI-0001"}`. End to end: the DEC-0048 cases become exit 2 usage errors; `tests/store/questions.rs` adds `initiative == None` to the old-shape test. No assertion was weakened; each change is one the checklist's line 11 names.

**Concurrency, five runs** of `cargo test -p minifactory-store --test store` and `cargo test -p minifactory-cli --test cli race::`: store 364 passed each time (59.0 s, 56.3 s, 51.4 s, 54.8 s, 48.1 s); race 5 passed each time (10.46 s, 10.45 s, 10.67 s, 10.38 s, 10.24 s).

**Bypass read.** The agent's initiative comes only from `place_of`, which reads the session mission's stored snapshot under the writer lock; no CLI option sets it. `SessionPlace` is a public struct with public fields, so a caller of the model API can claim any initiative, as it could already claim any `session_mission` before this mission: a caller written to defeat its own gate, not named by the mission (no note: unchanged surface). `note import` passes none and writes at the project.

## Checklist

| Line | Covered by |
|---|---|
| 1 `check_scope` table | `note/tests.rs`: `the_human_and_an_agent_at_its_missions_initiative_write_at_an_initiative`, `check_scope_gives_each_author_the_answer_it_had_at_the_project_and_at_a_mission` |
| 2 six `write`, `Question::write`, `validate`, serde | `writing_applies_the_scope_rules_of_the_note_base` and the stored-at-an-initiative test in each type's tests; `note/tests.rs` scope serialization |
| 3 question model and old shape | `question/tests.rs` (five tests named in the report); `tests/store/questions.rs`: `a_question_at_an_initiative_is_stored_with_no_mission_replayed_equal_and_answered`, old-shape test with `initiative == None` |
| 4 `note write` at INI-0001 | `notes.rs`: `the_human_writes_each_type_at_an_active_initiative_and_the_line_and_json_carry_it`, `each_agent_role_writes_each_type_at_its_missions_initiative`, `an_agent_is_refused_another_initiative_and_a_mission_that_names_none` |
| 5 missing, draft, done, abandoned; exit 2; `state_of` | `notes.rs`: `a_write_at_a_missing_or_not_active_initiative_exits_1_and_moves_no_counter`; `questions.rs`: its twin; usage tests |
| 6 `question ask` at INI-0001 | `questions.rs`: `the_human_and_each_agent_of_its_missions_initiative_ask_there_without_blocking`, `a_question_at_an_initiative_cannot_block`, `a_question_at_another_initiative_or_by_a_mission_naming_none_is_refused` |
| 7 `notes --scope INI-0001` | `notes.rs`: `notes_scope_names_an_initiative_and_keeps_its_notes_and_questions_only`, `scope_keeps_the_notes_at_that_scope_and_the_bare_word_initiative_is_a_usage_error` |
| 8 `list questions`, `show QST` | `questions.rs`: `list_questions_prints_the_initiative_where_a_project_question_prints_project`, `show_of_a_question_at_an_initiative_prints_it_where_a_project_question_prints_project` |
| 9 `show INI-0001` | `initiatives.rs`: `show_of_an_initiative_lists_its_live_notes_and_open_questions_after_its_missions`, `a_note_written_at_an_initiative_is_still_listed_when_it_is_done` |
| 10 move and status | `notes.rs`: `a_reviewer_moves_a_debt_at_an_initiative_to_the_project`; `initiatives.rs`: `status_lists_a_raised_alert_and_an_open_question_at_an_initiative_with_no_mission` |
| 11 preserved behaviour | whole suite passes; changed tests above; diff stat within `touches` |
| 12 fmt, clippy, tests | commands above |
| 13 report | `report.md` maps each line |

## What I tried to break

Scratch end-to-end tests in a worktree outside the repository, with `with_initiatives()` and real sessions.

- **Who writes.** Coder of MIS-0001 (names INI-0001): at INI-0001 exit 0, line `trap TRP-0001 active INI-0001 T`; at INI-0002 exit 3 `NotItsInitiative`; at INI-0099 and at INI-0004 (done, not its own) exit 3, since the model check runs first, as the mission orders; with the role marker but no session exit 1; a reviewer marker on the coder's session exit 3 (pre-existing session check). Human with `ini-0001`, `INI-0001 ` (trailing space), `INI-00001`, `INI-0000`, `Initiative`: exit 2 each. Held.
- **Never blocking.** Coder asks at INI-0001 with no `--blocking`: exit 0, JSON `blocking false`, `mission null`, `scope INI-0001`; `status` shows `QST-0001 … waits_for "a non-blocking answer"` and no mission blocked; `--blocking true` exit 1 `CannotBlock`, the questions counter not moved (one question allocated). `answer QST-0001 yes` exit 0. `show INI-0001` then lists `link question QST-0001 open` and `link trap TRP-0001 active`, in the order `notes --scope INI-0001` gives. Held.
- **Old data unchanged.** With the binary built at 897d26a: the six note types at the project and at MIS-0001 by the human, a coder and a reviewer, and four questions (human at project, human at a mission, a coder's default blocking one, a reviewer at the project). Then 64 reads (`notes --all` plain and JSON, `list questions`, `status`, `notes --scope project` and `MIS-0001`, `show` of every question and note in JSON, `log` of every note) by the old and the new binary: 0 outputs differ. The new binary answers the old blocking question (exit 0). Held.

## Notebook candidates

```markdown
+++
id = "NB-0250"
status = "open"
source = "MIS-0084 review 1, note 1"
file = "crates/minifactory-cli/src/shown.rs"
commit = "e3adba8"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`show <QST-ID> --json` of a question at an initiative gives `"mission":"INI-0001"`, while `question ask --json` of the same question gives `"mission":null` and `"scope":"INI-0001"`. Milestone 3 asks for exactly this, so it is no finding; it widens NB-0242 (the `mission` field of `show` holding `project`) to a field that now also holds an initiative identifier.

A later mission settles the JSON of `show` of a question with NB-0242: `mission` null or an `MIS-ID`, `scope` the scope; small.
```

```markdown
+++
id = "NB-0251"
status = "open"
source = "MIS-0084 review 1, note 2"
file = "crates/minifactory-cli/src/note.rs"
commit = "e3adba8"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

An agent writing at an initiative that is missing (`INI-0099`) or done, and not its mission's, gets exit 3 "not the initiative of its session's mission" rather than exit 1 naming `minifactory list initiatives` or the status, because the model's check runs before the existence check (the order milestone 2 sets). Correct by the mission; the message may send an agent who mistyped the identifier to the wrong cause.

If wanted, a later mission names the missing initiative in the exit-3 message; small.
```

## Notebook upkeep

Open notes on files this mission touched: NB-0157, NB-0165, NB-0191, NB-0197, NB-0199, NB-0229, NB-0230, NB-0234, NB-0236, NB-0237, NB-0238, NB-0239, NB-0240, NB-0241, NB-0242, NB-0245, NB-0246. None is fixed or made obsolete by this mission; all stay open. NB-0242 is extended by NB-0250.
