+++
id = "MIS-0156"
title = "Flow: check runs reach the server by signed webhook or by poll, at the head only, and a passing run moves the mission to review"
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
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/flow/**",
  "crates/minifactory-store/src/group.rs",
  "crates/minifactory-cli/src/view/ticket.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.toml",
  "Cargo.lock",
  "deny.toml",
]
drives = []
+++

## Objective

This mission delivers the webhook route, the poll, and runs recorded at the head only. It is one slice of the feature below, first written as one mission, MIS-0127, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0155 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The orchestrator merges a mission locally and runs `checks.toml` on the result, and the reviewer runs the checks again. After this mission the flow is `in progress → checks → in review → human → done` (DEC-0064), and the project's server drives the part that touches GitHub, through a `CodeBackend` trait whose first implementation is GitHub (DEC-0107). When the coder is done, its session pushes the mission branch; the server opens one pull request labelled `minifactory`, writes its title and body from the mission and the report (milestones, tickets closed, product delta, fix rounds), and updates it at each round. Check runs reach the server by webhook, with a poll for a server GitHub cannot reach. A failed run at the head is a fix round with the failing jobs and the end of their logs, under DEC-0021's rounds; no agent reads it first and no Inbox item is made until round 3 fails. A passing run moves the mission to `in review`, and the reviewer runs nothing. A valid verdict squash-merges through the App, unless the mission goes through `human`, where the human's approval merges and a request for changes sends it back. A conflict reported by GitHub is a merge round (DEC-0042). Sessions are still launched by `minifactory orchestrate` on the human's machine, reading the state from the server, until MIS-0151 and MIS-0152.

## Scope

**Out of scope.**
- The states, the `change` module, the `CodeBackend` trait with its GitHub App implementation, and the pull request opened and labelled by the server when the coder is done: MIS-0155.
- The fix rounds made from failed runs and the pull request body updated at each round: MIS-0157.
- The review start, the squash merge or the human gate, merge rounds on conflict, and the removal of the local merge: MIS-0158.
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
- A run at a commit other than the head counted: milestone 1.
- A webhook with a bad signature changing anything: milestone 1.
- GitHub types leaking out of the GitHub implementation into the model, the protocol or the server's flow: every milestone.

## Milestones

Each milestone is a commit, tests first.

1. **The checks.** The project names its gating workflow in its section of `server.toml` until MIS-0128 moves it into Settings. The server receives `check_run`, `check_suite` and `pull_request` webhooks at `/p/<slug>/github`, verifies their signature, and records the runs of a mission's change at its head only, by run number, with jobs and their states, as events of the mission. With `github.poll` set in `server.toml`, the server reads the checks of every open change at that interval instead. A pending run waits; a passing run moves the mission to `in review`.

## Checklist

- [ ] A run whose head sha is not the pull request's head is ignored, shown by a test with two runs.
- [ ] A webhook with a wrong signature is refused with 401 and changes nothing, shown by a server test.
- [ ] With `github.poll` set and no webhook, a passing run is seen within one interval, shown by a server test with a controlled clock.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0127; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the reports of MIS-0146 and MIS-0147 first.
- Author's choices: the server reaches GitHub over HTTPS with reqwest and rustls (MIT or Apache-2.0) and signs the App's JWT with jsonwebtoken (MIT), each with its reason in `Cargo.toml`; webhook signatures with the `hmac` and `sha2` crates. The App rather than `gh` in a process, because the server merges without a human's login (DEC-0102). The poll exists for a server on a loopback address that GitHub cannot reach (DEC-0104).
- The view changes here are the mission states in the model the view reads and the `v` and `c` acts on a mission at `human`; the pages are MIS-0130.
- DEC-0093 (superseded) had the reviewer rerun tests and the orchestrator merge locally; DEC-0064 and DEC-0085 replace that. Say in the report which of its code you removed.
- Stop condition: if opening a change needs a git operation on the server (a clone, a push), stop and name it: the server holds no clone of the code.
