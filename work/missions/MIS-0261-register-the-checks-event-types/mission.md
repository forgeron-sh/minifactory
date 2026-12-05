+++
id = "MIS-0261"
title = "Events: `dev.minifactory.checks.run.v1` and `job.v1` registered with their schemas and validated"
status = "ready"
difficulty = "low"
model = "sonnet"
decided = [
  "DEC-0090",
]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0176-events-query-on-the-server/report.md",
  "crates/minifactory-model/src/event.rs",
  "crates/minifactory-server/src/checks_flow.rs",
]
touches = [
  "crates/minifactory-model/src/event.rs",
  "crates/minifactory-model/src/event/**",
  "crates/minifactory-model/schemas/dev.minifactory.checks.*.v1.json",
  "crates/minifactory-server/src/checks_flow.rs",
  "crates/minifactory-server/tests/**",
]
drives = []
+++

## Objective

Events of the `checks` source use a `checks://` source and no registered type. After this mission the two types `dev.minifactory.checks.run.v1` and `dev.minifactory.checks.job.v1` are in the registry with schemas, the server emits them under those names, and the views can rely on their validation. The registry test that every type has a schema covers them.

## Scope

**Out of scope.**
- New views over these events.

**Accepted risks.**
- Events already stored under the old shape keep it; DEC-0109 asks for no migration.

**Review focus.**
- An event type emitted but missing from the registry: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Registry and emission.** Add the two types and schemas, emit with them, and keep the `checks://` source.

## Checklist

- [ ] The registry test passes with the two new types, shown by `cargo test -p minifactory-model`.
- [ ] A checks run written by the server validates against its schema, shown by a server test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0176 is merged.
- Name the branch `claude/mis-0261-...` so CI runs `check mission`.
