+++
id = "MIS-0062"
title = "Each reader gets its own output: the human form in the Forgeron look, the plain form for agents and pipes, JSON, errors with a next line, fixed exit codes"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0041", "DEC-0040", "DEC-0035", "DEC-0038"]
context = ["CLAUDE.md", "work/decisions/DEC-0041-each-reader-gets-its-own-output.md", "work/decisions/DEC-0040-the-command-surface-in-three-circles.md", "crates/minifactory-cli/src/output.rs", "crates/minifactory-cli/src/failure.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/status.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/run.rs", "docs/getting-started.md"]
touches = [
  "crates/minifactory-cli/src/**",
  "crates/minifactory-cli/instructions/*.md",
  "crates/minifactory-cli/tests/cli/**",
  "crates/minifactory-cli/Cargo.toml",
  "Cargo.lock",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Build DEC-0041 (accepted) for every command except the full-screen `view`, which is the next mission. Read DEC-0041 in full: it is the specification. The prototype it names (https://claude.ai/artifact/CALs8Cxub2bPiKkPdFNuXa, pages "Principes" and "TUI Forgeron") shows the human form; where the two disagree, the decision wins. You may not be able to open the link: the decision is enough.

Every command's printing goes through one output layer (`output.rs` and `failure.rs` today) that knows its reader. A new dependency for terminal detection or colour is allowed only if `std::io::IsTerminal` and plain ANSI codes are not enough; say why in the report.

## Milestones

1. **The reader, once.** One function decides the form at start: JSON when `--json`; plain when stdout is not a terminal or `MINIFACTORY_ROLE` is set; human otherwise. Colour in the human form only, and never when `NO_COLOR` is set (any non-empty value) or `TERM=dumb`. Tests can force each form through an environment variable that only tests use (name it `MINIFACTORY_FORM`, values `human`, `plain`, `json`, documented as a test hook in a comment, not in `--help`), so CLI tests check the human form without a terminal. Unit tests of the choice.

2. **Exit codes.** `0` done; `1` stopped or failed; `2` usage; `3` refused (a human gate run by an agent role, an agent command run without its role or by the wrong role, a role whose turn it is not); `124` a session timed out. Map every refusal path to 3 (they are mostly in the role-marker check of DEC-0035 and `fits`). `--help` lists them (already written by MIS-0061; make it true). CLI tests for one case of each code.

3. **Errors.** Human form on stderr: `✗ <what failed>` (in the danger colour), then the reason on the next line(s), indented two spaces, then `  → <fix>`. Plain form: the one line of today, `minifactory: <what>: <why>; fix: <fix>`. JSON: `{"error": what, "why": why, "fix": fix}` on stderr, as today's JSON failure if it exists (keep its field names if they differ and say so). Warnings: human `! <text>` in warning colour on stderr, plain `warning: <text>`. Tests for each form.

4. **The plain form of every command.** One fact per line, each line starting with a stable lowercase keyword followed by space-separated fields, no glyph, no colour, no padding; a free-text field (a title, a reason) is last on its line. Start from the "Readers" board of the prototype for `show <MIS>` (`mission MIS-0002 done`, `title …`, `milestone MIL-0003 done Counting function`, `session SES-0002 coder exited 0`, `verdict valid round 0`, `next minifactory log MIS-0002`) and give every command its keywords in the same spirit; document them in a new section of `docs/getting-started.md` ("Reading Minifactory from an agent"). The role instructions in `instructions/` need not change unless they quote an output line; check and say.

5. **The human form, Forgeron look, for every one-shot command.** Monochrome; colour only for a state, always with its glyph and word: `● running` and `◎ review` warning (yellow), `✓ done` success (green), `✗ problem` danger (red), `○ ready`, `◌ draft`, `‖ held`, `⊘ abandoned` without colour; `◆` for what waits on the human. Section headings in small capitals-style uppercase and secondary text (`MILESTONES 2/2`); identifiers in their own column; secondary text dimmed; no boxes. At least: `status` (as the prototype's inbox: `◆ 3 need you`, each item with its `→` command), `show` of a mission (as the prototype's board), `show` of a decision, a question and a session, `list`, `log`, `logs` (lines as they are), `notebook`, gates (`decision accept`, `mission ready`, ...: one `✓` line and, where a command follows, its `→` line). Use the terminal's 16 ANSI colours, not 24-bit, so the user's theme applies. Snapshot-style CLI tests with `MINIFACTORY_FORM=human` and `NO_COLOR=1` check the layout; one test checks colour codes appear without `NO_COLOR`.

6. **`run` and `orchestrate` while they work.** Human form, as the prototype's orchestrate screen: the mission's title and its lane, difficulty and model; one line per phase (`✓ coder SES-0005 4m12s`, `● reviewer SES-0006 0:48 running`, `○ checks`, `○ merge`), the running one updated in place; under it the last 3 lines of the session log (DEC-0038), dimmed, refreshed about every 500 ms; at the end, `✓ merged MIS-0002 into main at 83bc931  1m28s` or the stop with its `→` line. Only when stderr is a terminal; otherwise the plain form: one line per phase as it ends (`phase coder SES-0005 exited 0 252s`), then `merged …` or `stopped …` and `next …`. The agent's own output is no longer copied to `run`'s terminal in the human form (it is in the log and the three lines); in the plain form it still is, as today. Tests on the plain form with stand-in agents; the human form's redraw is tested on its rendering function, not through a terminal.

7. **Guide.** `docs/getting-started.md`: the three forms, `NO_COLOR`, the exit codes, and the new "Reading Minifactory from an agent" section of milestone 4. Replace output examples that changed.

## Checklist

- [ ] Every command passes through the output layer: no `println!` or `eprintln!` left outside it (grep), except the in-place redraw of milestone 6 if it must write directly; say where.
- [ ] Exhaustive matches; no unwrap outside tests.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] No test writes large output to the test runner's real stdout or stderr (a megabyte line once broke CI).
- [ ] `report.md` in this folder.

## Out of scope

- The full-screen `view` and `view --all` (next mission, same look).
- Session logs in the store (MIS-0060).
