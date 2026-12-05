+++
id = "MIS-0263"
title = "Show: `minifactory show RES-ID` prints the sources and the history through the generic `show`, not a special case in `research.rs`"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = [
  "DEC-0066",
  "DEC-0089",
]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0252-research-commands/report.md",
  "crates/minifactory-cli/src/research.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/shown.rs",
]
touches = [
  "crates/minifactory-cli/src/research.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

`minifactory show RES-0001` prints the finding only; `research show` adds the sources and the history by wrapping the generic `show` in `research.rs`. After this mission the generic `show` of an entity prints the sources and the history for a `RES` entity itself, `research show` becomes an alias of it, and the wrapper is gone.

## Scope

**Out of scope.**
- Changing what other entities print.

**Accepted risks.**
- None.

**Review focus.**
- `research show` and `show` printing different text: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **One show.** Move the sources and history lines into the generic read for `RES`, drop the wrapper, keep `research show` calling the same function.

## Checklist

- [ ] `show RES-0001` and `research show RES-0001` print the same text including sources and history, shown by a CLI test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0252 is merged.
- Name the branch `claude/mis-0263-...` so CI runs `check mission`.
