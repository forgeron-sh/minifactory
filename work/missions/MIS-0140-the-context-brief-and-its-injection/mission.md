+++
id = "MIS-0140"
title = "`minifactory context <path | MIS-ID>`: a cited brief of identity, terms, conventions, pitfalls and components, injected into each session under a token budget, checked before injection, with use counters and knowledge deltas in reports"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0089", "DEC-0069", "DEC-0070", "DEC-0086", "DEC-0087", "DEC-0074"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0089-knowledge-cites-the-code-and-is-checked-at-every-change.md",
  "work/decisions/DEC-0069-the-product-is-a-current-state-in-the-store.md",
  "work/decisions/DEC-0070-the-architecture-is-a-current-state-in-the-store.md",
  "crates/minifactory-model/src/knowledge.rs",
  "crates/minifactory-cli/src/run.rs",
]
touches = [
  "crates/minifactory-model/src/knowledge.rs",
  "crates/minifactory-model/src/knowledge/**",
  "crates/minifactory-model/src/context.rs",
  "crates/minifactory-model/src/context/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/context.rs",
  "crates/minifactory-cli/src/context/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/review/**",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  ".claude/skills/implement-mission/**",
  ".claude/skills/apply-fixes/**",
  ".claude/skills/review-contract/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

The Product and the Architecture exist in the store but no session receives them. After this mission `minifactory context <path | MIS-ID>` composes a brief for those paths: the identity, the terms used there, the conventions and pitfalls of the paths, the components around them, each with its citation and last confirmation. Every session's prompt gets the brief of its mission's paths under a token budget from Settings; going over is reported, not silently cut. Before an entry is injected its citations are checked, and a failing entry is held back and counted, never shown as fact. The features and terms linked to the mission's paths are on disk under `.minifactory/product/`, the components under `.minifactory/architecture/`. Each entry counts how often it was injected, cited in a finding and found broken, and when it was last confirmed; an entry never cited and not confirmed for 50 missions touching its paths is proposed for an end through a delta the human accepts. The coder's and fixer's reports gain a "knowledge deltas" section (add, change, confirm, end), which the contract finder checks against the diff and the merge applies; the review's context pack lists the entries whose cited code the diff touched. A rename or move git records is applied as an automatic delta. Each session's events carry the ids of the entries injected (DEC-0087).

## Scope

**Out of scope.**
- The paired replay that admits a new kind of entry to the brief (DEC-0089 last rule): MIS-0145. The kinds in this mission are those DEC-0069 and DEC-0070 already name for sessions.

**Accepted risks.**
- The token count is an estimate from the brief's text with a fixed ratio, not the model's tokenizer. Accepted: the budget is a guard, and the report gives the ratio.

**Review focus.**
- An entry with a stale citation shown to a session: milestone 2.
- A knowledge delta applied before the merge: milestone 3.
- The end proposal written twice for one entry: milestone 4.

## Milestones

Each milestone is a commit, tests first.

1. **The brief.** The pure composition from entries and paths, ordered, with citations; `minifactory context`.
2. **Injection.** The budget, the citation check before injection, the files on disk for the session, the injected ids in the session's events.
3. **Knowledge deltas.** The report section, its check by the contract finder, its application at the merge, automatic deltas for git renames, the pack's touched entries.
4. **Use counters.** Counters updated by injection, review findings and checks; the end proposal.

## Checklist

- [ ] `context crates/minifactory-store/src/lock.rs` on a fixture lists the identity, then terms, conventions and pitfalls citing that path or a parent, then neighbouring components, each with its citation, shown by a CLI test.
- [ ] A brief over budget is trimmed by the order of DEC-0089 and the session's log says how much was left out, shown by a test.
- [ ] A pitfall whose cited range hash changed is not injected and its held-back counter rises, shown by a test.
- [ ] A coder report with a knowledge delta changing `CNV-0002` applies it only when the mission merges, and a contract finding is raised when the diff makes an entry false and the delta does not change it, shown by tests.
- [ ] A file renamed in a merged commit updates the citations that named it, logged with the commit, shown by a test.
- [ ] An entry injected in 50 sessions on its paths, never cited and never confirmed, gets one proposed end decision, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0133, MIS-0134, MIS-0136 and MIS-0137.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
