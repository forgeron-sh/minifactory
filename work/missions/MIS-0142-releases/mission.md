+++
id = "MIS-0142"
title = "Releases: planned, frozen, candidate, released; bump and notes from product deltas and closed tickets; freeze moves unfinished missions on; the candidate runs every outcome check; the human cuts, the factory writes the tag and the GitHub release"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0077", "DEC-0069", "DEC-0065", "DEC-0074", "DEC-0064", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0077-a-release-gathers-deliveries-and-is-cut-by-a-human.md",
  "work/decisions/DEC-0069-the-product-is-a-current-state-in-the-store.md",
  "crates/minifactory-cli/src/github.rs",
  "docs/prototypes/factory-shell.py",
]
touches = [
  "crates/minifactory-model/src/release.rs",
  "crates/minifactory-model/src/release/**",
  "crates/minifactory-model/src/product.rs",
  "crates/minifactory-model/src/product/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/release.rs",
  "crates/minifactory-cli/src/release/**",
  "crates/minifactory-cli/src/github.rs",
  "crates/minifactory-cli/src/github/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

Nothing says which missions make a version or what changed for users. After this mission a release, named by its version, gathers deliveries and missions and goes `planned → frozen → candidate → released`. Its bump follows its missions' product deltas (a removed or changed live feature is major, an added feature minor, the rest patch), and its notes' skeleton is written from the same deltas, with a Fixed list from the tickets its missions close. `minifactory release freeze` moves unfinished missions to the next release. A candidate runs every outcome check of the Product on its exact commit. `minifactory release cut` is a human gate that stays `human`: the factory then writes the tag and the GitHub release (a view), freezes the Product at that version, and each feature's history names the first release it shipped in. The Releases page under Build has its board, views, the tabs Scope, Notes, Outcomes and the acts `f` and `v`; candidates are in the Inbox.

## Scope

**Out of scope.**
- Publishing packages to a registry.

**Accepted risks.**
- An outcome check that needs a network is run as the project defines it; a failure blocks the cut. Accepted: the human sees which and why.

**Review focus.**
- A bump computed from a mission that is not merged: milestone 1.
- `cut` by policy `auto` or by an agent: milestone 3.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The release, its states, the bump and notes as pure functions of merged missions' deltas and closed tickets.
2. **Freeze and candidate.** `release {new,show,list,freeze,candidate}`; unfinished missions moved; outcome checks run on the candidate's commit with results stored.
3. **Cut and the view.** `release cut`, the tag and the GitHub release through the GitHub interface, the Product frozen, feature history; the page, tabs, acts and Inbox rows.

## Checklist

- [ ] A release whose merged missions removed a live feature is major; one that added a feature and fixed a bug is minor, with the bug in Fixed; an unmerged mission's delta is ignored, shown by model tests.
- [ ] `freeze` moves the release's unmerged missions to the next planned release, creating it if none, shown by a test.
- [ ] A candidate with one failing outcome check cannot be cut and the failure is named, shown by a test.
- [ ] `release cut` by an agent, or with the gate set to `auto` in a hand-edited Settings record, is refused, shown by tests.
- [ ] A cut writes the tag and the GitHub release through the fake, freezes the Product so `product show --at <version>` answers, and names the release in each feature first shipped in it, shown by tests.
- [ ] The Releases board has columns planned, frozen, candidate, released and the three views of DEC-0084; `f` freezes a planned release and `v` cuts a candidate, shown by draw and key tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0127, MIS-0128, MIS-0129 and MIS-0133.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
