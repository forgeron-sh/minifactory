+++
id = "MIS-0158"
title = "Flow: the reviewer starts on a passing head, a valid verdict merges by squash or waits at `human`, conflicts are merge rounds, and the local merge goes"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0064", "DEC-0085", "DEC-0107", "DEC-0109", "DEC-0104", "DEC-0102", "DEC-0021", "DEC-0022", "DEC-0024", "DEC-0042", "DEC-0010"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "work/decisions/DEC-0085-no-lanes-the-review-reads-the-diff-and-the-checks-run-the-code.md",
  "work/decisions/DEC-0107-minifactory-grows-into-the-factory.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/merge.rs",
]
touches = [
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/**",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/progress/**",
  "crates/minifactory-model/src/change.rs",
  "crates/minifactory-model/src/change/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-cli/src/plan.rs",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/src/view/ticket.rs",
  "crates/minifactory-cli/src/next_step.rs",
  "crates/minifactory-cli/src/state.rs",
  "crates/minifactory-store/tests/**",
  "instructions/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-store/src/**",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/merge.rs",
  "crates/minifactory-cli/src/merge/**",
  "crates/minifactory-cli/src/fix.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/checks.rs",
  "crates/minifactory-cli/src/checks/**",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/model.rs",
  "crates/minifactory-cli/src/view/act.rs",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.toml",
  "Cargo.lock",
  "deny.toml",
  "docs/getting-started.md",
  "docs/self-hosting.md",
]
drives = []
+++

## Objective

This mission delivers the review start, the squash merge or the human gate, merge rounds on conflict, and the removal of the local merge. It is one slice of the feature below, first written as one mission, MIS-0127, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0156, MIS-0157 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The orchestrator merges a mission locally and runs `checks.toml` on the result, and the reviewer runs the checks again. After this mission the flow is `in progress → checks → in review → human → done` (DEC-0064), and the project's server drives the part that touches GitHub, through a `CodeBackend` trait whose first implementation is GitHub (DEC-0107). When the coder is done, its session pushes the mission branch; the server opens one pull request labelled `minifactory`, writes its title and body from the mission and the report (milestones, tickets closed, product delta, fix rounds), and updates it at each round. Check runs reach the server by webhook, with a poll for a server GitHub cannot reach. A failed run at the head is a fix round with the failing jobs and the end of their logs, under DEC-0021's rounds; no agent reads it first and no Inbox item is made until round 3 fails. A passing run moves the mission to `in review`, and the reviewer runs nothing. A valid verdict squash-merges through the App, unless the mission goes through `human`, where the human's approval merges and a request for changes sends it back. A conflict reported by GitHub is a merge round (DEC-0042). Until the server dispatches (MIS-0167), sessions are started by hand (DEC-0110).

## Scope

**Out of scope.**
- The states, the `change` module, the `CodeBackend` trait with its GitHub App implementation, and the pull request opened and labelled by the server when the coder is done: MIS-0155.
- The webhook route, the poll, and runs recorded at the head only: MIS-0156.
- The fix rounds made from failed runs and the pull request body updated at each round: MIS-0157.
- Jobs, leases and runners: MIS-0151, MIS-0152. Moving `next_step` to the model: MIS-0151.
- The Checks page and the PR and Checks tabs of a mission: MIS-0130. This mission stores what those pages read, as events of the mission.
- Check runs in the warehouse: MIS-0154.
- The review pipeline of DEC-0086: MIS-0134. The reviewer here is the existing session, started only on a passing head.
- Gate policies (`veto`, `auto`) for the human gate before the merge: MIS-0128. Here a mission goes through `human` when the mission says so.
- Any code backend other than GitHub (DEC-0107).

**Accepted risks.**
- Tests never call GitHub: the GitHub implementation is tested against recorded requests and answers behind the trait. The real App is proven by one manual run on a scratch repository, linked in the report.
- The GitHub App's private key is a file named in `server.toml`. Whoever controls the server can merge on the repository: accepted, it is the project's own server (DEC-0104).

**Review focus.**
- A merge of a verdict that is not valid, with a check not green, or of a mission in `human`: milestone 1.
- GitHub types leaking out of the GitHub implementation into the model, the protocol or the server's flow: every milestone.

## Milestones

Each milestone is a commit, tests first.

1. **Review, the human gate, the merge.** The reviewer job is created for a mission in `in review` only; a valid verdict makes the server merge by squash, or moves the mission to `human` when the mission asks for one; the human's approve merges and request-changes returns it to `in progress`; a conflict makes a merge round. The local merge path and `checks.toml` on the merged result are removed. After a merge the human's clone follows the base by fetch.

## Checklist

- [ ] The reviewer is launched only on a mission in `in review`, and its instructions say it runs no build or test, shown by a test and the instructions file.
- [ ] A valid verdict with green checks merges by squash once and the mission is `done`; one with a red check, a verdict that is not valid, or a mission that asks for a human gate is not merged; on `human`, `approve` merges and `request-changes` returns it to `in progress`, shown by server tests.
- [ ] A mergeability conflict reported by GitHub makes a merge round to the coder, shown by a test.
- [ ] The local merge symbols this mission removes hit nothing in `crates/`, shown by a `git grep` in the report.
- [ ] One real run on a scratch public repository, from push to squash merge, is linked in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0127; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the reports of MIS-0146 and MIS-0147 first.
- Author's choices: the server reaches GitHub over HTTPS with reqwest and rustls (MIT or Apache-2.0) and signs the App's JWT with jsonwebtoken (MIT), each with its reason in `Cargo.toml`; webhook signatures with the `hmac` and `sha2` crates. The App rather than `gh` in a process, because the server merges without a human's login (DEC-0102). The poll exists for a server on a loopback address that GitHub cannot reach (DEC-0104).
- The view changes here are the mission states in the model the view reads and the `v` and `c` acts on a mission at `human`; the pages are MIS-0130.
- DEC-0093 (superseded) had the reviewer rerun tests and the orchestrator merge locally; DEC-0064 and DEC-0085 replace that. Say in the report which of its code you removed.
- Stop condition: if opening a change needs a git operation on the server (a clone, a push), stop and name it: the server holds no clone of the code.
