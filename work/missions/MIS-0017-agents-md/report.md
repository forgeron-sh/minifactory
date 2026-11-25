Complete: 9 of 9 checklist lines covered; format, lint and tests pass on 8c9a2ef.

Started 2026-11-25T16:23:56Z, finished 2026-11-25T16:30Z (UTC).

## What was built

**Milestone 1.** `crates/minifactory-cli/src/agents.rs` holds `digest(&[Decision]) -> String`, a pure function: the header comment line, a blank line, `# Accepted decisions`, then each accepted decision in identifier order as `## DEC-NNNN: <title>`, a blank line, its body and a blank line; `No decision is accepted yet.` when there is none. The status filter is an exhaustive match on `DecisionStatus`, so a new status must be classified before the crate compiles.

**Milestone 2.** `minifactory agents [--check]` (`Command::Agents` in `cli.rs`, dispatched in `main.rs`, `agents::run`). It opens the store, refuses a repository without a working tree in one line, reads every decision through `Store::list`/`Store::read` with the stray handling of `read.rs`/`search.rs`, and either writes `AGENTS.md` at the root of the working tree (`std::fs::write`, the file replaced whole) or, with `--check`, compares bytes and fails with one line through `Output::failed` (exit 1). No actor is derived. `--json` prints `{"path", "decisions", "written", "strays"}`, plus `"current"` with `--check`.

## Checklist, line by line

Unit tests are in `crates/minifactory-cli/src/agents.rs` (`agents::tests::*`), end-to-end tests in `crates/minifactory-cli/tests/cli/agents.rs` (`agents::*`).

| Line | Tests | Variants covered | Evidence |
| --- | --- | --- | --- |
| Exactly the accepted, identifier order, header, headings, bodies; none of proposed, rejected, superseded | `only_the_accepted_decision_appears`, `the_exact_text_of_two_sections`, `accepted_decisions_come_out_in_identifier_order`, `an_empty_body_gives_a_heading_and_a_blank_line` | one decision of each of the four statuses; out-of-order ids (12, 3); body with and without final line break, empty body | all 7 unit tests failed on 4f47efa (digest returned ""), pass on 8c9a2ef |
| No accepted decision: heading and `No decision is accepted yet.` | `no_accepted_decision_says_so`; end to end `no_accepted_decision_writes_the_empty_digest` | empty input; only proposed, rejected and superseded | as above |
| Same decisions, same bytes | `the_same_decisions_give_the_same_bytes`; `two_runs_leave_the_same_bytes` | same slice twice, a clone; binary run twice, bytes compared | pass |
| `agents` writes `AGENTS.md` at the root and prints one line with it and the count | `agents_writes_only_the_accepted_decisions`, `agents_replaces_the_file_whole`, `agents_writes_at_the_root_from_a_subdirectory` | four statuses in the store; file absent, file present with other content; run from a subdirectory; text and `--json` | 14 end-to-end tests failed on 5154d2c (unrecognized subcommand 'agents'), pass on 8c9a2ef |
| `--check` 0 on current, 1 with one line on missing or stale, writing nothing | `check_passes_right_after_a_write`, `check_fails_when_the_file_is_missing`, `check_fails_after_a_decision_is_accepted`, `check_fails_on_a_hand_edit` | current, missing, stale after `decision accept` through the binary, hand edit; `state_of` compared before and after each; text and `--json` (`current`) | pass |
| Neither form writes a ref or an object | `no_ref_or_object_is_written` | `agents`, `agents --check`, both with `--json`, and a failing `--check`; every ref and `git count-objects -v` compared | pass |
| A stray under `refs/minifactory/decisions/` is reported, accepted still written | `a_stray_is_reported_and_the_accepted_still_written`, `an_unreadable_decision_is_reported_and_the_accepted_still_written` | misnamed ref; a decision ref holding no entity; text, `--json`, `--check` | pass |
| fmt, clippy, tests pass; code rules hold | commands below | | see below |
| The report maps each line to its proof | this table | | |

Also covered, from the milestone text: no working tree refused in one line (`a_repository_without_a_working_tree_is_refused`, both forms, bare repository); no actor derived (`no_actor_is_derived`, markers coder, reviewer, author, fixer, human and an invalid one).

## Commands on the final commit (8c9a2ef)

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: CLI unit 63, CLI end to end 166, model 174, store 121, others 0, 1 and 2; no failure |

## Tests run against the code before the change

Milestone 1, tests commit 4f47efa: the 7 unit tests fail (the stub returned an empty string). Milestone 2, tests commit 5154d2c: the 14 end-to-end tests fail with `unrecognized subcommand 'agents'`. No test guards a fix, so no old-code worktree run was needed.

## Commits that changed tests

None changed an existing test. `tests/cli/main.rs` only gained `mod agents;`.

## Decisions where the mission left room

- Blank lines appear only where the mission names them: none between `# Accepted decisions` and the first section or the "No decision" line. Cost if wrong: one line of `digest`.
- "Ends with exactly one line break" wins over the blank line after the last section, and over trailing line breaks of the last body. Cost if wrong: one line.
- A body without a final line break gets one so the blank line after it is a real blank line; an empty body adds no line.
- `--json` also carries `strays`, as `list --json` does, since the mission asks for strays reported as `list` reports them. Cost if wrong: one field.
- The printed path is the absolute path of `AGENTS.md` in the working tree. A failing `--check` prints the stray lines (if any) on stdout and its one line on stderr.
- `agents` always rewrites the file, even when it is current, so `written` is always true without `--check`.

## Assumptions that turned out false

None.

## Not done, and why

Nothing in the mission. `common.rs` was not needed.

## Notebook candidates

- The stray-collecting loop now exists three times (`read.rs` `listed`, `search.rs` `searched`, `agents.rs` `decisions`); a shared helper in `shown.rs` would remove it. `read.rs` and `shown.rs` were outside this mission's touches. Commit 8c9a2ef.
