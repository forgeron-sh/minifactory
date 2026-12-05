+++
id = "MIS-0255"
title = "Research: the server reads from the code backend which cited paths changed since an entry was checked, so a source that moved makes the entry stale"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0071", "DEC-0107"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0071-research-is-an-entity.md",
  "work/decisions/DEC-0107-minifactory-grows-into-the-factory.md",
  "work/missions/MIS-0206-research-entries-staleness-and-recheck/report.md",
  "crates/minifactory-server/src/code.rs",
  "crates/minifactory-model/src/research.rs",
]
touches = [
  "crates/minifactory-model/src/research.rs",
  "crates/minifactory-model/src/research/**",
  "crates/minifactory-model/src/change.rs",
  "crates/minifactory-model/src/change/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0206's `Research::staleness` takes a set of changed sources, but nothing builds it: no source is ever seen as changed. After this mission the code backend (DEC-0107) answers which paths changed between a commit and the base, the server records the base commit at which an entry was last checked, and each read of staleness builds the changed set from the history since that commit, so an entry citing a path that was changed, renamed or removed since its check is stale with the reason.

## Scope

**Out of scope.**
- The periods: MIS-0254. The commands and the page: MIS-0252, MIS-0208.
- A code host other than GitHub (DEC-0107): the trait method is added, only the GitHub implementation is written.

**Accepted risks.**
- When the host is unreachable the entry is judged on age alone and the read says so; staleness never errors.

**Review focus.**
- A rename counted as unchanged: milestone 1.
- A cited directory with a changed file below it not counted: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The history, tests first.** A `CodeBackend` method returning the paths changed (with renames) between two commits, a fake of it, the GitHub implementation behind it, and the `Rechecked` event recording the base commit it was checked at.
2. **The changed set.** The server builds the model's changed-sources value from that method for each read, caching one answer per base commit, and passes it to `staleness` and `stale_among`.

## Checklist

- [ ] An entry citing `src/a.rs` checked at commit X is stale with reason `changed source src/a.rs` after a commit that changes it, and current after a commit that changes another file, shown by a server test with the fake backend.
- [ ] A renamed cited path and a cited directory with a changed file below it make the entry stale, shown by server tests.
- [ ] With the backend failing, the entry is judged on age and the answer carries a note that the code could not be read, shown by a server test.
- [ ] One answer per base commit is cached: ten reads at the same base call the backend once, shown by a server test counting calls.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0206 and MIS-0155 (the code backend) merged.
- Reuse the shape of the other `CodeBackend` methods and their fake; add no HTTP client.
