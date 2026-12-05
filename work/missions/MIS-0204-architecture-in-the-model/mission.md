+++
id = "MIS-0204"
title = "Architecture: the six entry kinds as cited current state, in deltas, and `CLAUDE.md` rules read into conventions"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0070", "DEC-0067", "DEC-0068", "DEC-0089", "DEC-0066", "DEC-0065", "DEC-0076", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0070-the-architecture-is-a-current-state-in-the-store.md",
  "work/decisions/DEC-0089-knowledge-cites-the-code-and-is-checked-at-every-change.md",
  "work/decisions/DEC-0067-notes-are-retired.md",
  "crates/minifactory-model/src/knowledge.rs",
  "crates/minifactory-model/src/trap.rs",
]
touches = [
  "crates/minifactory-model/src/architecture.rs",
  "crates/minifactory-model/src/architecture/**",
  "crates/minifactory-model/src/knowledge.rs",
  "crates/minifactory-model/src/knowledge/**",
  "crates/minifactory-model/src/trap.rs",
  "crates/minifactory-model/src/trap/**",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/**",
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-model/src/question/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/architecture.rs",
  "crates/minifactory-cli/src/architecture/**",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/note/**",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/tests.rs",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/tests.rs",
  "crates/minifactory-model/src/defect/tests.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-model/src/id/tests.rs",
  "crates/minifactory-model/src/event/registry.rs",
  "crates/minifactory-model/schemas/dev.minifactory.architecture.recorded.v1.json",
  "crates/minifactory-events/src/cli_source.rs",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/client/cache.rs",
  ".minifactory/checks.toml",
  "Cargo.toml",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers the kinds and the conventions import. It is one slice of the feature below, first written as one mission, MIS-0136, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0194 merged first.

The feature as a whole, of which this slice does only its own milestones:

> What the project is made with and how its code is written here is spread over `CLAUDE.md`, decisions, `Cargo.toml` and trap notes. After this mission the Architecture is current state in the store with six sections: Components (`CMP`), Conventions (`CNV`, with source, enforcer, paths and the count of reviews that found it broken), Pitfalls (`TRP`, with paths and origin), Libraries (on a ring `adopt`, `trial`, `assess`, `hold`), Tools and Third parties. Each entry uses the knowledge base of MIS-0133 (citations with hashes, provenance, end instead of deletion) and changes only through a decision's delta. Each `TRP` note becomes a pitfall with the paths of its links. Components and their dependencies are derived from the module tree, libraries from `Cargo.toml` and `Cargo.lock`, and compared with the stored entries. `minifactory architecture check` reports a component or pitfall whose path is gone, a library or tool no decision backs, a `Cargo.lock` dependency no library lists, a convention enforced only by review and found broken three times or more, a cited range whose hash changed, and two live conventions on overlapping paths naming opposite rules; it is a job of the checks. A convention found broken often enough writes a `TSK` ticket "enforce CNV-NNNN with a lint". This repository's `CLAUDE.md` code rules are read once into conventions with source `CLAUDE.md`. A question may close to a convention or a pitfall. The Architecture page under Knowledge has one tab per section.

## Scope

**Out of scope.**
- Derivation, the check and the page: MIS-0205.
- Generating `CLAUDE.md` from conventions (DEC-0070 says "may"): not in this wave.
- Injection into sessions: MIS-0140.

**Accepted risks.**
- "Opposite rules" is detected only for conventions that carry a structured rule key and polarity; prose conventions are not compared. Bounded by DEC-0089, which asks for mechanical contradictions only.

**Review focus.**
- A trap whose links name no path: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The six entry kinds on the knowledge base, rings, the convention's broken count.
2. **Store, delta and migration.** Architecture entries in deltas; `TRP` notes to pitfalls (a trap with no path becomes a pitfall with the project root and is listed in the report); `CLAUDE.md` code rules read once into conventions.

## Checklist

- [ ] A decision of kind architecture with a delta applies it to `ARC-0001` in the accepting write, and a stale entry sends it back to draft: server tests in `tests/server/architecture.rs`.
- [ ] Each code rule of this repository's `CLAUDE.md` exists as a convention with source `CLAUDE.md` after the import, shown by a test on a copy of the file.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0136; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0133 (knowledge base, delta, decisions). Parallel with MIS-0137 and MIS-0138 only if MIS-0137 waits for this mission's milestone 2 before removing the note family: coordinate through the report.
- `cargo metadata` gives the module tree of crates, not of modules; walking `src/` for `mod` files is your choice, say it in the report.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
