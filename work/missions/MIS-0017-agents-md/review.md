# MIS-0017 review

Reviewed head: `79774e7` on `claude/mis-0017-agents-md` (pull request #34, base `claude/charming-keller-nq6s5p`). The standard is `mission.md` at that head. Lane `light`.

Review started 2026-11-25 16:33 UTC, finished 16:37 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands.

## Commands

At `79774e7`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 63, 166, 174, 0, 121, 0, 1 and 2 tests, 527 in all, 0 failed |

## Checklist

U is `crates/minifactory-cli/src/agents.rs` (`tests`), E is `crates/minifactory-cli/tests/cli/agents.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Exactly the accepted, identifier order, header, headings, bodies; none of proposed, rejected, superseded; unit tests fail before | U `only_the_accepted_decision_appears` (whole text compared, plus absence of the three other titles and bodies), `the_exact_text_of_two_sections`, `accepted_decisions_come_out_in_identifier_order` (12 before 3 in, 3 first out), `an_empty_body_gives_a_heading_and_a_blank_line`. Tests commit `4f47efa` holds a stub `digest` returning `""`, so every whole-text assertion fails there | yes |
| No accepted decision: heading and `No decision is accepted yet.` | U `no_accepted_decision_says_so` (empty input, and only the three other statuses); E `no_accepted_decision_writes_the_empty_digest` | yes |
| Same decisions, same bytes: unit test and two binary runs | U `the_same_decisions_give_the_same_bytes`; E `two_runs_leave_the_same_bytes` (bytes compared to each other and to the expected text) | yes |
| `agents` writes `AGENTS.md` at the root, one line naming it and the count | E `agents_writes_only_the_accepted_decisions` (one line, `AGENTS.md`, ` 2 `), `agents_writes_at_the_root_from_a_subdirectory`, `agents_replaces_the_file_whole` | yes |
| `--check` 0 on current, 1 with one line on missing or stale after `decision accept`, writing nothing | E `check_passes_right_after_a_write`, `check_fails_when_the_file_is_missing`, `check_fails_after_a_decision_is_accepted`, `check_fails_on_a_hand_edit`; each compares `state_of` before and after | yes |
| Neither form writes a ref or an object | E `no_ref_or_object_is_written` (every ref and `git count-objects -v`, both forms, text and `--json`, and a failing `--check`) | yes |
| A stray is reported and the accepted still written | E `a_stray_is_reported_and_the_accepted_still_written` (misnamed ref, text and `--json`), `an_unreadable_decision_is_reported_and_the_accepted_still_written` | yes |
| fmt, clippy, tests, code rules | commands above; new code has no unwrap, panic, `let _ =` or unchecked index; the status match is exhaustive without `_`; errors go through `Failure`/anyhow | yes |
| Report maps each line to its proof | `report.md`, Checklist table and Commands | yes |

Milestone text beyond the checklist: a bare repository is refused in one line (E `a_repository_without_a_working_tree_is_refused`), no actor is derived (E `no_actor_is_derived`, every marker and an invalid one), `--json` carries `path`, `decisions`, `written` and `current` with `--check` (asserted in E). The extra `strays` field is a documented choice, consistent with `list --json`.

## What I tried to break

Review focus, statuses leaking: `is_accepted` is an exhaustive match with only `Accepted` true; E `seeded` reaches `superseded` through a real accept then supersede, and the file holds only DEC-0002 and DEC-0005. Nothing leaks.

Review focus, byte stability. By hand with the binary at `79774e7`, in a fresh repository: no accepted decision, then `agents`, `--check` (exit 0), a second `agents` and `cmp` (identical); `--check` from a subdirectory with `MINIFACTORY_ROLE=reviewer` (exit 0); a body with `\r\n` and three trailing line breaks, and an empty body, accepted: `agents` then `--check` exit 0, the file ends with one `\n`. `AGENTS.md` replaced by a directory: `--check` and `agents` both exit 1 with one line (`Is a directory`), no panic. No attempt flapped.

One result that is a note, not a block: a title containing a line break, accepted through `decision propose --title $'Two\nlines'`, gives `## DEC-0003: Two` then a line `lines` in the file, so the title's second line reads as body text. The output is still stable and `--check` passes. The model accepts the title (pre-existing, outside `touches`), and the milestone's text, `## DEC-NNNN: <title>`, is followed literally. Note 2.

## Process checks

- Tests before code: `4f47efa` (unit tests, stub) before `e8df201`; `5154d2c` (end-to-end tests) before `8c9a2ef`.
- Every changed file is in `touches` or in the mission folder (`report.md`, `notes/`). `common.rs` untouched.
- No dependency added. No existing assertion changed: `tests/cli/main.rs` only gains `mod agents;`.
- Commits since the base: `4f47efa`, `e8df201`, `5154d2c`, `8c9a2ef`, `79774e7`.

## Notebook candidates

1.

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0017 review 1, note 1"
file = "crates/minifactory-cli/src/agents.rs"
commit = "8c9a2ef"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The loop that lists decisions, reads each one and collects strays now exists three times: `read.rs` `listed`, `search.rs` `searched`, `agents.rs` `decisions` (the coder's own candidate). A change to stray handling must be made in three places. Not a defect today.

A later mission moves it into one helper in `shown.rs` or `read.rs` used by the three commands; small, cheap.
```

2.

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0017 review 1, note 2"
file = "crates/minifactory-cli/src/agents.rs"
commit = "8c9a2ef"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

A decision title holding a line break, given by a human or agent through `decision propose --title $'Two\nlines'` and accepted, is written as `## DEC-0003: Two` followed by a line `lines`, so the second line of the title reads as the start of the body in `AGENTS.md`. The model accepts such a title (pre-existing, `minifactory-model`); `digest` copies it as the mission says. The file stays stable and `--check` passes, so no line of MIS-0017 is false.

A later mission refuses control characters in titles in the model, or `digest` folds them; a few lines either way.
```

3.

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0017 review 1, note 3"
file = "crates/minifactory-cli/src/agents.rs"
commit = "e8df201"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Milestone 1 says each section is the heading, a blank line, the body as written, and a blank line, and that the text ends with exactly one line break. `digest` trims every trailing line break of the last body to honour the second rule, and gives an empty body a single blank line after its heading rather than two. Both are documented in the report as choices; the milestone does not settle them. A human may want to say which reading is meant.

Nothing to do unless a human picks the other reading; one line of `digest`.
```

## Notebook upkeep

The only note on a file this mission touched is NB-0057 (`crates/minifactory-cli/src/main.rs`), already `fixed` by `8733fe9` (MIS-0015). No open note on `agents.rs`, `cli.rs`, `main.rs` or the touched test files. Nothing to propose.
