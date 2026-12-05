+++
id = "MIS-0136"
title = "The Architecture as cited current state (components, conventions, pitfalls, libraries, tools, third parties), traps become pitfalls, components and libraries derived from the code, `architecture check` in the checks, and the Architecture page"
status = "draft"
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
  ".minifactory/checks.toml",
  "Cargo.toml",
  "Cargo.lock",
]
drives = []
+++

## Objective

What the project is made with and how its code is written here is spread over `CLAUDE.md`, decisions, `Cargo.toml` and trap notes. After this mission the Architecture is current state in the store with six sections: Components (`CMP`), Conventions (`CNV`, with source, enforcer, paths and the count of reviews that found it broken), Pitfalls (`TRP`, with paths and origin), Libraries (on a ring `adopt`, `trial`, `assess`, `hold`), Tools and Third parties. Each entry uses the knowledge base of MIS-0133 (citations with hashes, provenance, end instead of deletion) and changes only through a decision's delta. Each `TRP` note becomes a pitfall with the paths of its links. Components and their dependencies are derived from the module tree, libraries from `Cargo.toml` and `Cargo.lock`, and compared with the stored entries. `minifactory architecture check` reports a component or pitfall whose path is gone, a library or tool no decision backs, a `Cargo.lock` dependency no library lists, a convention enforced only by review and found broken three times or more, a cited range whose hash changed, and two live conventions on overlapping paths naming opposite rules; it is a job of the checks. A convention found broken often enough writes a `TSK` ticket "enforce CNV-NNNN with a lint". This repository's `CLAUDE.md` code rules are read once into conventions with source `CLAUDE.md`. A question may close to a convention or a pitfall. The Architecture page under Knowledge has one tab per section.

## Scope

**Out of scope.**
- Generating `CLAUDE.md` from conventions (DEC-0070 says "may"): not in this wave.
- Injection into sessions: MIS-0140.

**Accepted risks.**
- "Opposite rules" is detected only for conventions that carry a structured rule key and polarity; prose conventions are not compared. Bounded by DEC-0089, which asks for mechanical contradictions only.

**Review focus.**
- A trap whose links name no path: milestone 2.
- A workspace crate listed as a dependency of itself: milestone 3.
- The ticket "enforce with a lint" written twice for one convention: milestone 4.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The six entry kinds on the knowledge base, rings, the convention's broken count.
2. **Store, delta and migration.** Architecture entries in deltas; `TRP` notes to pitfalls (a trap with no path becomes a pitfall with the project root and is listed in the report); `CLAUDE.md` code rules read once into conventions.
3. **Derivation.** Components from the module tree and libraries from the manifests, as data compared with stored entries.
4. **`architecture check` and the view.** The reports as a job of the checks, the lint ticket, question destinations `convention` and `pitfall`, the page with its tabs.

## Checklist

- [ ] On this repository, `architecture check` lists every `Cargo.lock` package no library entry names, and after the libraries are entered it lists none, shown by a test on a fixture workspace and the command's output in the report.
- [ ] A pitfall citing a deleted path and a component citing a deleted module are reported, each in one line naming the entry, shown by tests.
- [ ] A library with no backing decision is reported; one added by an accepted decision's delta is not, shown by tests.
- [ ] A convention with enforcer `review` and broken count 3 is reported and writes one `TSK` ticket; a fourth break writes no second ticket, shown by tests.
- [ ] Two live conventions on overlapping paths with one rule key and opposite polarity are reported, shown by a test.
- [ ] A `TRP` note fixture becomes a pitfall with its id and the paths of its links, once, shown by a store test.
- [ ] Each code rule of this repository's `CLAUDE.md` exists as a convention with source `CLAUDE.md` after the import, shown by a test on a copy of the file.
- [ ] The Architecture page shows the six sections as tabs, Tab and Shift-Tab moving between them, shown by draw and key tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0133 (knowledge base, delta, decisions). Parallel with MIS-0137 and MIS-0138 only if MIS-0137 waits for this mission's milestone 2 before removing the note family: coordinate through the report.
- `cargo metadata` gives the module tree of crates, not of modules; walking `src/` for `mod` files is your choice, say it in the report.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
