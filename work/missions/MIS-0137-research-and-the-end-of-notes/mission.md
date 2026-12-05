+++
id = "MIS-0137"
title = "Research as an entity (`RES`, kinds, sources, current or stale, recheck), research and watch notes migrated, and the note family removed; the Research page"
status = "draft"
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
]
drives = []
+++

## Objective

Research is a note with a title and a link, and it never goes stale. After this mission a research entry (`RES`) holds a title and finding, a kind (`benchmark`, `survey`, `study`, `watch`), sources named well enough to check again, author and last check, and what it feeds; it uses the knowledge base (citations, provenance, end). It is `current` or `stale`: stale past a period set per kind (shorter for `watch`) or when a cited path or entry changed since. `minifactory research recheck <RES-ID>` launches a session that checks the sources, updates the finding with the old one kept in history, and sets it current. `RES` and `WAT` notes become research entries. With traps gone (MIS-0136), tickets (MIS-0129) and questions (MIS-0132) moved, the note family is removed: `minifactory notes` and its subcommands fail naming `ticket`, `architecture pitfalls` and `research`; rules count tickets, pitfalls and research. The Research page under Discovery has the views All, Benchmarks, Watch, Stale and the act `r` on stale research; anything citing stale research shows it stale.

## Scope

**Out of scope.**
- Benches writing research: MIS-0141. Pitches and sketches citing it: MIS-0138 shows the stale mark with the shared function this mission adds.

**Accepted risks.**
- `recheck` sources on the web are checked by the session, not by the CLI. Bounded: the session's answer is stored with its sources and the human can read them.

**Review focus.**
- A note type left in the store after the removal: milestone 3.
- Staleness by source change missing an entry whose cited path was renamed: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model and the migration.** The research entry and its states; one-time read of `RES` and `WAT` notes (`WAT` as kind `watch`).
2. **Staleness and recheck.** Period per kind in Settings, source-change staleness through citations, `research {list,show,new,recheck}`, the recheck session through the factory-agent launch of MIS-0131.
3. **The end of notes.** Note modules, commands, rule targets and instructions removed; the former commands fail naming their replacements; search covers tickets, pitfalls and research.
4. **The view.** The Research page, its views, `r`, and the stale mark where research is cited.

## Checklist

- [ ] A `RES` note and a `WAT` note become research entries of kinds `study` and `watch` with their ids, once, shown by store tests.
- [ ] A `watch` past its period and a `benchmark` whose cited path changed are `stale`; a `survey` within its period with unchanged sources is `current`, shown by tests with a fixed clock.
- [ ] `research recheck` with the fake agent updates the finding, keeps the old one in history and sets `current`, shown by a test.
- [ ] `git grep -n "Note\b\|NoteKind\|plain_note" crates/` hits nothing but migrations and their tests, named in the report.
- [ ] `minifactory notes list` fails naming `minifactory ticket`, `minifactory architecture pitfalls` and `minifactory research`, shown by a CLI test.
- [ ] A rule that counted notes of type `TRP` counts pitfalls, shown by the moved rule test.
- [ ] The Research page lists the four views of DEC-0084; `r` on a stale entry starts a recheck and on a current one refreshes, shown by draw and key tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0129, MIS-0131, MIS-0132 and MIS-0136 milestone 2 (traps moved). Stop if a note type has no home when milestone 3 starts.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
