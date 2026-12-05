+++
id = "MIS-0127"
title = "Flow on the server: a mission goes through a pull request (opened by the server, checks read from GitHub Actions by webhook, failure back to the coder, squash merge), with the states `checks` and `human`, behind the code backend interface"
status = "draft"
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

The orchestrator merges a mission locally and runs `checks.toml` on the result, and the reviewer runs the checks again. After this mission the flow is `in progress → checks → in review → human → done` (DEC-0064), and the project's server drives the part that touches GitHub, through a `CodeBackend` trait whose first implementation is GitHub (DEC-0107). When the coder is done, its session pushes the mission branch; the server opens one pull request labelled `minifactory`, writes its title and body from the mission and the report (milestones, tickets closed, product delta, fix rounds), and updates it at each round. Check runs reach the server by webhook, with a poll for a server GitHub cannot reach. A failed run at the head is a fix round with the failing jobs and the end of their logs, under DEC-0021's rounds; no agent reads it first and no Inbox item is made until round 3 fails. A passing run moves the mission to `in review`, and the reviewer runs nothing. A valid verdict squash-merges through the App, unless the mission goes through `human`, where the human's approval merges and a request for changes sends it back. A conflict reported by GitHub is a merge round (DEC-0042). Sessions are still launched by `minifactory orchestrate` on the human's machine, reading the state from the server, until MIS-0151 and MIS-0152.

## Scope

**Out of scope.**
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
- A run at a commit other than the head counted: milestone 2.
- A failure after round 3 not stopping, or an Inbox item made before round 3: milestone 3.
- A merge of a verdict that is not valid, with a check not green, or of a mission in `human`: milestone 4.
- A webhook with a bad signature changing anything: milestone 2.
- GitHub types leaking out of the GitHub implementation into the model, the protocol or the server's flow: every milestone.
- The pull request body losing a fix round on update: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The states, the change, and the pull request.** `checks` and `human` in the flow, as pure transitions of the model; a `change` module in the model naming a mission's change, its checks and its merge without git words (DEC-0107); the pull request text as a pure function of the mission, the report and the rounds. In the server, the `CodeBackend` trait (open or update a change, label it, read its checks at a head, read the end of a failed job's log, merge by squash, mergeability, read the base) and its GitHub implementation through the App (id, installation and key from `server.toml`, JWT then installation token). When the coder is done, its session pushes the branch and writes the step; the server opens the change and moves the mission to `checks`.
2. **The checks.** The project names its gating workflow in its section of `server.toml` until MIS-0128 moves it into Settings. The server receives `check_run`, `check_suite` and `pull_request` webhooks at `/p/<slug>/github`, verifies their signature, and records the runs of a mission's change at its head only, by run number, with jobs and their states, as events of the mission. With `github.poll` set in `server.toml`, the server reads the checks of every open change at that interval instead. A pending run waits; a passing run moves the mission to `in review`.
3. **A failure.** A failed run makes a fix round carrying the failing jobs and the last lines of each log; rounds 1 and 2 resume the coder, round 3 a fresh fixer, then the mission stops with an Inbox item. The decision is a pure function of the model; the server applies it in the writer.
4. **Review, the human gate, the merge.** `orchestrate` launches the reviewer on a mission in `in review` only; a valid verdict makes the server merge by squash, or moves the mission to `human` when the mission asks for one; the human's approve merges and request-changes returns it to `in progress`; a conflict makes a merge round. The local merge path and `checks.toml` on the merged result are removed. After a merge the human's clone follows the base by fetch.

## Checklist

- [ ] With the recorded GitHub, a coder's done mission gets one pull request with label `minifactory` and a body naming its milestones, and the mission is `checks`, shown by a server test.
- [ ] A run whose head sha is not the pull request's head is ignored, shown by a test with two runs.
- [ ] A webhook with a wrong signature is refused with 401 and changes nothing, shown by a server test.
- [ ] With `github.poll` set and no webhook, a passing run is seen within one interval, shown by a server test with a controlled clock.
- [ ] A failed run sends the mission to `in progress` as fix round 1 with the failing job names and their last log lines in the fix item, and makes no Inbox item; the third failure makes a fixer round and the fourth stops the mission with one Inbox item, shown by tests.
- [ ] The reviewer is launched only on a mission in `in review`, and its instructions say it runs no build or test, shown by a test and the instructions file.
- [ ] A valid verdict with green checks merges by squash once and the mission is `done`; one with a red check, a verdict that is not valid, or a mission that asks for a human gate is not merged; on `human`, `approve` merges and `request-changes` returns it to `in progress`, shown by server tests.
- [ ] A mergeability conflict reported by GitHub makes a merge round to the coder, shown by a test.
- [ ] A second round updates the pull request body, which then lists both rounds and their causes, shown by a test.
- [ ] No type of the GitHub implementation appears outside its module, and the model and the protocol name a change, not a pull request, shown by a `git grep` in the report.
- [ ] The local merge symbols this mission removes hit nothing in `crates/`, shown by a `git grep` in the report.
- [ ] One real run on a scratch public repository, from push to squash merge, is linked in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the reports of MIS-0146 and MIS-0147 first.
- Author's choices: the server reaches GitHub over HTTPS with reqwest and rustls (MIT or Apache-2.0) and signs the App's JWT with jsonwebtoken (MIT), each with its reason in `Cargo.toml`; webhook signatures with the `hmac` and `sha2` crates. The App rather than `gh` in a process, because the server merges without a human's login (DEC-0102). The poll exists for a server on a loopback address that GitHub cannot reach (DEC-0104).
- The view changes here are the mission states in the model the view reads and the `v` and `c` acts on a mission at `human`; the pages are MIS-0130.
- DEC-0093 (superseded) had the reviewer rerun tests and the orchestrator merge locally; DEC-0064 and DEC-0085 replace that. Say in the report which of its code you removed.
- Stop condition: if opening a change needs a git operation on the server (a clone, a push), stop and name it: the server holds no clone of the code.
