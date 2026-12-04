+++
id = "DEC-0070"
title = "The Architecture is a current state kept in the store: components, conventions, pitfalls, libraries, tools and third parties, guarded by architecture check"
status = "accepted"
kind = "architecture"
+++

## Context

The Product says what the project does (DEC-0069). Nothing says what it is made with, how its code is written here, and what it depends on. Today that knowledge is spread across `CLAUDE.md`, the decisions, `Cargo.toml`, and notes of type Trap.

The prototype first had a Stack section with Architecture, a tech radar and the Bench. On 2026-12-04 the human regrouped knowledge: Architecture holds components, libraries and third parties, then tools and conventions; the Bench moved to Discovery, and traps became pitfalls (DEC-0067).

## Choice

The Architecture has six sections, each with entries that say which decision backs them (DEC-0068):

| Section | An entry holds |
| --- | --- |
| Components | a name (prefix `CMP`), its paths, what it does, the components it uses |
| Conventions | a rule (prefix `CNV`), where it comes from (a decision, `CLAUDE.md`), what enforces it (a lint, a check, or only the review), the paths it covers, how often reviews found it broken |
| Pitfalls | what breaks if you do not know it (prefix `TRP`), its paths, where it came from (DEC-0067) |
| Libraries | the toolchain and each crate, on a ring of the tech radar: `adopt`, `trial`, `assess`, `hold` |
| Tools | what works on the code without being part of it, where each runs (the human's machine, the checks, the sessions), its version and ring |
| Third parties | a service the project or the factory depends on, what it is used for, what it costs, what leaving it would take, its ring |

**What a session gets.** The conventions and pitfalls whose paths its mission touches are injected, as glossary terms are; the components are on disk under `.minifactory/architecture/`.

**architecture check.** `minifactory architecture check` reports:

- a component or a pitfall whose path is gone;
- a library or a tool no decision backs;
- a dependency of `Cargo.lock` that no library lists;
- a convention that only the review enforces and that reviews found broken three times or more, since a lint would save those findings.

## Consequences

- The view shows Architecture under Knowledge, after Product, with one tab per section.
- A convention found broken often enough becomes a ticket of type task: "enforce CNV-NNNN with a lint".
- The project's `CLAUDE.md` code rules are read once into conventions, each with `CLAUDE.md` as its source. `CLAUDE.md` may then be generated from them.
- The Bench, which ends in a decision whose delta writes libraries, tools or conventions, moves to Discovery (DEC-0075).
