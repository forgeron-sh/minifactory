+++
id = "DEC-0041"
title = "Every command writes for its reader: a styled terminal output for the human in the Forgeron look, plain keyword lines for agents and pipes, JSON for scripts, with fixed exit codes"
status = "accepted"
kind = "architecture"
+++

## Context

On 2026-11-30 the supervising agent built a prototype of everything the human sees in the terminal, in two looks (Forgeron and Linear), on the demo's data: https://claude.ai/artifact/CALs8Cxub2bPiKkPdFNuXa. The human chose the Forgeron look, "closer to a CLI", and delegated the decision and its execution.

Today every command prints the same text to a human, to an agent and to a pipe, errors are one long line, and the exit codes other than 0, 1 and 124 are not documented.

## Choice

### Three forms of the same output

- **Human**: stdout is a terminal and `MINIFACTORY_ROLE` is not set. Styled output, as in the prototype's Forgeron screens.
- **Plain**: stdout is not a terminal, or `MINIFACTORY_ROLE` is set. One fact per line, each line starting with a stable lowercase keyword (`mission MIS-0002 done`, `milestone MIL-0003 done Counting function`, `next minifactory log MIS-0002`), no colour, no glyph, no alignment padding. This is what agents read.
- **JSON**: `--json`, whatever the reader. The only form scripts may rely on across versions. Lists and streams print one object per line.

The human form may change from version to version; the plain form changes only with a decision; the JSON form only adds fields.

### The Forgeron look

- Monochrome: text, secondary text and faint text. Colour only for a state, always with a glyph and a word: `● running` and `◎ review` in warning, `✓ done` in success, `✗ problem` in danger; `○ ready`, `◌ draft`, `‖ held` and `⊘ abandoned` without colour. What waits on the human is `◆`, in reverse video in `view`.
- Section headings in capitals, small and secondary (`MILESTONES 2/2`). Identifiers in their own column. No box around a command's output; `view` draws its panels with plain lines and square corners.
- The selected row in `view` is in reverse video. The key hints sit on the last line.
- `NO_COLOR` set, or a terminal that has no colour, gives the same layout without colour; the glyphs carry the state.

### Errors and next steps

- On stderr. Human form: `✗ <what failed>` on the first line, the reason on the next ones, then `→ <command>` for what to do. Plain form: one line, `error <what>: <why>; fix: <command>` as today. JSON: `{"error": …, "why": …, "fix": …}`.
- Every stop of `run`, `orchestrate` and a refused gate ends with the `→` line, or a `next` line in the plain form.

### Streams and exit codes

- Results on stdout; progress, warnings and errors on stderr.
- `0` done; `1` stopped or failed (a check, a merge, a stop that needs the human); `2` wrong usage; `3` refused (a human gate run by an agent, a role whose turn it is not); `124` a session timed out. `--help` lists them.

### Live progress

`run` and `orchestrate` show, in the human form, one line per phase with its state and time, and below the running one the last lines of its session log (DEC-0038), as in the prototype. In the plain form they print one line per phase as it ends.

## Consequences

- Every command's printing goes through one output layer that knows the reader; tests check each form of a command, not the colours.
- The role instructions do not need to ask for `--json`: an agent reads the plain form.
- The prototype is the reference for the human form; where it and this decision disagree, this decision wins.
