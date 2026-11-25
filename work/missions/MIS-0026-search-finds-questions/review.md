# MIS-0026 review

Reviewed head: `3604b09` on `claude/mis-0026-search-questions` (branch head at review time, not moving). The standard is `mission.md` at that head. Lane `light`.

## Verdict: valid

No blocking finding. No chore: the report maps each checklist line to its test or command.

## Commands

At `3604b09`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 93, 247, 234, 0, 150, 0, 1 and 2 passed; 0 failed |
| `cargo test -p minifactory-cli --test cli search::` at `c2771e2` (tests commit, old code) | 10 passed, 2 failed: the two new tests below marked "fails before" |

## Checklist

S is `crates/minifactory-cli/tests/cli/search.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Default search finds an open question by a word of its text, text and JSON, fails before | S `a_search_without_type_finds_an_open_question_in_text_and_json`: JSON ids `["QST-0001"]`, kind `question`, text starts with `QST-0001`. Fails at `c2771e2` | yes |
| Order mission, milestone, fix, decision, question, drive; one match each of decision, question, drive | S `a_search_without_type_prints_decisions_then_questions_then_drives`, JSON and text both `DEC-0001, QST-0001, DRV-0001`. Fails at `c2771e2`. Mission, milestone, fix before decision: existing `search_finds_every_kind_by_title_or_body`, and `KINDS` order in `search.rs:16` | yes |
| Sessions not in the default search; `--type sessions` finds it | S `a_search_without_type_leaves_sessions_out_and_type_sessions_finds_them`. Passes on old code too, as the report says (preserved behaviour) | yes |
| Existing tests pass, assertions unchanged | Diff of S from `2f9669d` to `3604b09` only adds an import, a fixture and three tests; seeded data not extended. All 9 existing tests pass | yes |
| fmt, clippy, tests, code rules | Commands above. The code change is one array entry; no unwrap, no new match arm needed (the `run` match was already exhaustive over `EntityKind`) | yes |
| Report maps each line to proof | `report.md`, section Checklist | yes |

## What I tried to break

Temporary probe test, reverted, not committed:

- Text output for `search zebra`: groups print `DEC-0001`, `QST-0001`, `DRV-0001` in that order, each with its hit lines. Holds.
- A stray ref `refs/minifactory/questions/junk` with a default search: the matches still print, the stray is reported on its own line, exit 0. Holds (and is new behaviour, see note 1).
- Empty query: refused, one line on stderr, exit 1. Unchanged.
- `--type` for each kind: unchanged, `type_keeps_one_kind_only` passes; `KINDS` is only read when `--type` is absent (`search.rs:121`).

## Process checks

- Tests first: `c2771e2` (tests) before `3604b09` (code). Yes.
- Touched files: `src/search.rs`, `tests/cli/search.rs`, and the mission folder (`report.md`, `notes/contract.md`). Inside `touches`.
- No dependency added. No assertion weakened. `tests/cli/questions.rs` helpers `ask` and `session` were already `pub`; that file is not modified.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0026 review 1, note 1"
file = "crates/minifactory-cli/src/search.rs"
commit = "3604b09"
kind = "trap"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

Since questions joined the default kinds, a stray ref under `refs/minifactory/questions/` (for example one made by hand with `git update-ref`) is now reported by every `search <TEXT>` without `--type`, as `stray refs/minifactory/questions/junk: its name is not one the store writes`, where before it showed only with `--type questions`. Reproduced with a temporary test; matches still print and the exit code is 0. This is consistent with how the other default kinds behave, so no line is false.

Nothing to do unless a human finds the extra line noisy; if so, it belongs with NB-0056 (the stray loop in search).
```

## Notebook upkeep

- NB-0088 (search leaves out questions and sessions): `fixed` by `3604b09`. Questions are in the default search; sessions are left out by the mission's choice and stay reachable with `--type sessions`.
- NB-0056 (the stray loop is copied in search): not touched by this mission; stays `open`.
- NB-0055 and NB-0067 name `search.rs` but concern code this mission did not change; stay `open`.
