+++
id = "MIS-0026"
title = "search: a search without --type finds questions"
status = "ready"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0017"]
context = ["CLAUDE.md", "work/notebook/NB-0088-search-leaves-out-questions-and-sessions.md", "crates/minifactory-cli/src/search.rs", "crates/minifactory-cli/tests/cli/search.rs", "crates/minifactory-cli/tests/cli/questions.rs"]
touches = ["crates/minifactory-cli/src/search.rs", "crates/minifactory-cli/tests/cli/search.rs"]
drives = []
+++

## Objective

`minifactory search <TEXT>` without `--type` reads five kinds: missions, milestones, fixes, decisions and drives. The list is the constant `KINDS` in `crates/minifactory-cli/src/search.rs`, written before questions existed. A human looking for a question by its text therefore finds nothing (NB-0088): `search q3` prints `No match for "q3"`, while `search q3 --type questions` finds the question. After this mission, a search without `--type` also reads questions, printed after decisions and before drives. `--type` keeps working as today for every kind.

## Scope

**Out of scope.**
- Sessions in the default search: a session's title is generated (`<role> on <mission>`) and holds no text a human wrote. A search for a role name would list every session. They stay reachable with `--type sessions`.
- Any change to how a question is matched: `search --type questions` already matches its title and body (MIS-0022). This mission only adds questions to the default list.
- NB-0089 (the test helper keeps `MINIFACTORY_SESSION`): `tests/cli/common.rs` is changed by MIS-0025 in parallel; a later mission.

**Accepted risks.** None.

**Review focus.**
- The order of the printed kinds, in text and in JSON: milestone 1.
- A search with `--type` changing its result: milestone 1, through the existing tests.

## Milestones

1. **Questions in the default search, tests first.** In `search.rs` (exists), `KINDS` gains `EntityKind::Question` between `Decision` and `Drive`.

   End-to-end tests in `tests/cli/search.rs` (exists), written first. The question is written through the store with a live session, as `tests/cli/questions.rs` does:
   - a search without `--type` for a word only an open question's text holds finds that question, in text and in JSON;
   - a search for a word held by a decision, a question and a drive lists them in that order;
   - a search without `--type` for a session's title word (`coder`) does not list the session.

   The existing tests of `search.rs` keep their assertions. `search_finds_every_kind_by_title_or_body` may gain the question in its seeded data and its expected list; the report says so if it does.

## Checklist

- [ ] `search <TEXT>` without `--type` finds an open question by a word of its text, in text and JSON, shown by an end-to-end test that fails before the change.
- [ ] The kinds are printed in the order mission, milestone, fix, decision, question, drive, shown by an end-to-end test with one match each of a decision, a question and a drive.
- [ ] Sessions are not in the default search: a search for `coder` without `--type` lists no session, and `--type sessions` still finds it, shown by an end-to-end test.
- [ ] Preserved behaviour: every existing test of `tests/cli/search.rs` passes with its assertions unchanged, apart from the seeded-data extension the milestone allows.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** NB-0088 is the defect. `tests/cli/questions.rs` shows how a test writes a live session and a question through the store.

**Choices made by the author.**
- Questions go between decisions and drives, so the things a human wrote come before the drives.
- Sessions are left out, for the reason in Scope.

**Notebook.** NB-0088 is settled here; the reviewer proposes it `fixed`.

**Stop condition.** If a change is needed outside `touches`, stop and say so in the report. No new dependency.
