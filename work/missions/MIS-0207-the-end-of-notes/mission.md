+++
id = "MIS-0207"
title = "Notes: the note family and `minifactory notes` removed, rules counting pitfalls"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0071", "DEC-0067", "DEC-0089", "DEC-0076", "DEC-0082", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0071-research-is-an-entity.md",
  "work/decisions/DEC-0067-notes-are-retired.md",
  "crates/minifactory-model/src/knowledge.rs",
  "crates/minifactory-model/src/note.rs",
]
touches = [
  "crates/minifactory-model/src/research.rs",
  "crates/minifactory-model/src/research/**",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/**",
  "crates/minifactory-model/src/trap.rs",
  "crates/minifactory-model/src/trap/**",
  "crates/minifactory-model/src/plain_note.rs",
  "crates/minifactory-model/src/plain_note/**",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/research.rs",
  "crates/minifactory-cli/src/research/**",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/note/**",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
  "docs/getting-started.md",
  "crates/minifactory-cli/src/ui.rs",
  "crates/minifactory-cli/src/client/cache.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-events/src/cli_source.rs",
  "crates/minifactory-model/src/event/registry.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/tests.rs",
  "crates/minifactory-model/src/id/tests.rs",
  "crates/minifactory-model/src/stored.rs",
  "instructions/CHANGELOG.md",
  "instructions/VERSION",
]
drives = []
+++

## Objective

This mission delivers the removal of notes. It is one slice of the feature below, first written as one mission, MIS-0137, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0184, MIS-0191, MIS-0204, MIS-0206 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Research is a note with a title and a link, and it never goes stale. After this mission a research entry (`RES`) holds a title and finding, a kind (`benchmark`, `survey`, `study`, `watch`), sources named well enough to check again, author and last check, and what it feeds; it uses the knowledge base (citations, provenance, end). It is `current` or `stale`: stale past a period set per kind (shorter for `watch`) or when a cited path or entry changed since. `minifactory research recheck <RES-ID>` launches a session that checks the sources, updates the finding with the old one kept in history, and sets it current. `RES` and `WAT` notes become research entries. With traps gone (MIS-0136), tickets (MIS-0129) and questions (MIS-0132) moved, the note family is removed: `minifactory notes` and its subcommands fail naming `ticket`, `architecture pitfalls` and `research`; rules count tickets, pitfalls and research. The Research page under Discovery has the views All, Benchmarks, Watch, Stale and the act `r` on stale research; anything citing stale research shows it stale.

## Scope

**Out of scope.**
- The kind, staleness and recheck: MIS-0206.
- The page: MIS-0208.
- Benches writing research: MIS-0141. Pitches and sketches citing it: MIS-0138 shows the stale mark with the shared function this mission adds.

**Accepted risks.**
- `recheck` sources on the web are checked by the session, not by the CLI. Bounded: the session's answer is stored with its sources and the human can read them.

**Review focus.**
- A note type left in the store after the removal: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The end of notes.** Note modules, commands, rule targets and instructions removed; the former commands fail naming their replacements; search covers tickets, pitfalls and research.

## Checklist

- [ ] `git grep -n "Note\b\|NoteKind\|plain_note" crates/` hits nothing but migrations and their tests, named in the report.
- [ ] `minifactory notes list` fails naming `minifactory ticket`, `minifactory architecture pitfalls` and `minifactory research`, shown by a CLI test.
- [ ] A rule that counted notes of type `TRP` counts pitfalls, shown by the moved rule test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0137; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0129, MIS-0131, MIS-0132 and MIS-0136 milestone 2 (traps moved). Stop if a note type has no home when milestone 3 starts.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
