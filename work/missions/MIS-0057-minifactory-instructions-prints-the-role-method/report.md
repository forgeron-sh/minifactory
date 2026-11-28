# MIS-0057 report

Complete: 22 of 22 checklist lines covered; fmt, clippy (`--workspace --all-targets -D warnings`) and `cargo test --workspace` pass on the commit named in the last commit message of this branch (counts below).

## What was built

- **Milestone 1.** `src/instructions.rs` embeds `instructions/{author,coder,reviewer,fixer}.md` and holds `run(role)` and the test-only `wrong_commands(text, &Command)`. `cli.rs` gains `Command::Instructions { role: Role }`, classed in the read group of `Command::writes`; `main.rs` gains its `mod` line and its dispatch arm. `human` is refused in the form of `run`: `cannot print the instructions of human: human is not an agent role; fix: give one of author, coder, reviewer, fixer`.
- **Milestone 2.** `coder.md` (adapts `implement-mission`, `report-format.md`, `variants.md`) and `fixer.md` (adapts `apply-fixes`).
- **Milestone 3.** `reviewer.md` (adapts `review-mission`, `write-fix-brief`, `note-template.md`) and `author.md` (adapts `write-mission`, `write-milestone`). The doc comment of `instructions.rs` names them and says the sets are kept in line by hand.
- **Milestone 4.** `docs/getting-started.md`: the example prompt is the one line of DEC-0037, and the section 2 sentence names `minifactory instructions <role>`. `git diff` of the file shows only those two changes.

## Checklist

| Line | Proof | Evidence |
| --- | --- | --- |
| Four roles print their file, outside a repository, stderr empty | `tests/cli/instructions.rs::each_agent_role_prints_its_file_outside_a_repository` | fails before (no command), passes |
| `MINIFACTORY_ROLE=Coder` same output; `Instructions` in the read group | `a_malformed_role_marker_does_not_stop_a_read_command`; `cli.rs` `Command::writes` | fails before, passes |
| `human` refused; `robot`, `Coder`, no role exit 1, one line, empty stdout | `human_is_not_an_agent_role`, `an_unknown_or_capitalized_word_prints_nothing`, `no_role_is_a_usage_error` | the last two already pass before the code (clap refuses an unknown subcommand the same way): they guard preserved behaviour |
| `--json` has `role` and `text` | `json_holds_the_role_and_the_text` | fails before, passes |
| Checker flags and accepts the listed strings | `instructions::tests::{flags_a_command_the_binary_lacks, flags_a_subcommand_the_binary_lacks, flags_a_command_with_subcommands_and_no_subcommand, accepts_the_commands_of_the_binary, reads_a_path_or_the_product_name_as_no_command}` | 3 fail before (stub), all pass |
| No wrong command in the four embedded texts | `the_embedded_texts_name_only_commands_of_the_binary` | runs on the `include_str!` constants; found two bare `minifactory review` in the first reviewer text, fixed |
| No `work/`, `mission.md`, `.claude/`, `fix-brief`, `cargo` | `no_text_names_a_file_of_this_repository_or_a_rust_tool` | passes on the four texts |
| Common strings in each text; role strings for coder, fixer, reviewer, author | `each_text_names_the_commands_of_its_role` | failed before each text was written (`lacks "minifactory show"`), passes |
| Method content of the four roles (coder, fixer, reviewer, author lists) | by reading | see the files; each item of the checklist's "says, by reading" lines has its section |
| Doc comment of `instructions.rs` | by reading | names the skills per text and "kept in line by hand" |
| Example prompt, section 2 sentence | `git diff docs/getting-started.md`, output below | two hunks only |
| fmt, clippy, tests; code rules | commands below | all pass |

## Commands on the final commit

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: 323 + 445 (1 ignored) + 278 + 263 + 1 + 2 passed, 0 failed. New: 8 unit tests in `instructions.rs`, 7 binary tests in `tests/cli/instructions.rs`.

## Output for milestone 4

Scratch project, `agent.toml` extracted from the guide's example, `minifactory run MIS-0001 coder --dry-run`:

```
command: claude
arguments: "--model" "sonnet" "--permission-mode" "acceptEdits" "--allowedTools=Bash(minifactory *),Bash(git *)" "-p" "Run \"minifactory instructions coder\" and follow it for MIS-0001."
environment: MINIFACTORY_ROLE=coder
```

`minifactory instructions coder` prints the 128-line text of `coder.md` (first line `# Instructions for the coder`).

## Commits

Tests before code in each milestone: `212e804` then `7d5e570` (milestone 1); `0709b88` then `9a9b264` (milestone 2); `8bd9b1f` then `81eb070` (milestone 3). Milestone 4 and the doc comment are in the last commit. The tests commit of milestone 1 compiles alone through four title-only text files and an empty checker.

## Rulings

- **Chores and "needs a human"** as the Notes say: a chore is a note and the verdict `valid`; a blocking finding needing a file outside `touches` or a decision gives a `question ask` and no verdict. Cost if wrong: a review that should have been held on a chore passes.
- **Where the reviewer's review goes.** The product has no place for a `review.md`: the mission drive is written by `coder` and `fixer` only. The reviewer text says the verdict and findings are the review, and its working notes stay in a file outside the repository. If a durable review is wanted, a later decision must give the reviewer a drive path.
- **The mission's own contract and notes.** This repository does not run on Minifactory (DEC-0001): there is no mission drive here, so the contract and notes live in the commit messages and this report, not in `notes/`.
- **Fix round "N of 3" header** of `write-fix-brief` is dropped: the CLI numbers rounds itself.
- **Notebook drive id.** The reviewer text finds it with `minifactory list drives`, since `notebook` prints no identifier. Not run against a real notebook in this mission.

## Not done

- No real agent followed the texts (accepted risk). The options a text names (`--files`, `--finding`, `--option`) were checked by reading against `cli.rs`, not by test.

## Notebook candidates

- `minifactory notebook` does not print the notebook drive's identifier, so a reviewer must find it with `list drives` (`crates/minifactory-cli/src/notebook.rs`, `97406ac`).
