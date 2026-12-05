+++
id = "MIS-0251"
title = "Server tick: each project's server runs a periodic sweep that does what has come due, starting with assuming the questions whose delay has passed, as the policy and not as a person"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0066", "DEC-0074", "DEC-0104", "DEC-0110", "DEC-0010"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0066-a-question-is-a-ticket.md",
  "work/decisions/DEC-0074-factory-settings-gate-policies-and-preferences.md",
  "work/decisions/DEC-0110-the-cli-is-the-factory-and-the-server-starts-the-work-by-itself.md",
  "work/missions/MIS-0192-assumed-and-contradicted-questions/report.md",
  "crates/minifactory-server/src/checks_flow.rs",
  "crates/minifactory-cli/src/question.rs",
]
touches = [
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-model/src/question/**",
  "crates/minifactory-model/src/sweep.rs",
  "crates/minifactory-model/src/sweep/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/question/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
  "crates/minifactory-model/src/role.rs",
  "crates/minifactory-model/src/role/tests.rs",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/alert/tests.rs",
  "crates/minifactory-model/src/plain_note/tests.rs",
  "crates/minifactory-model/src/risk/tests.rs",
  "crates/minifactory-model/src/trap/tests.rs",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-cli/src/run.rs",
  "work/missions/MIS-0251-the-server-sweeps-what-is-due/report.md",
]
drives = []
+++

## Objective

MIS-0192 made a non-blocking question with an assumption `assumed` once the project's delay has passed, but `question::assume_due` only runs when a session asks a question: the orchestrator loop that called it is gone (DEC-0110) and the server has no tick, so a due question waits for the next asker. After this mission each project's server runs one periodic sweep, every minute by default, that finds what has come due and writes it. The first sweep assumes every question whose delay has passed, with the actor recorded as the policy (DEC-0074), not as a person and not through a token, so `Assumed` stays refused to every agent role and to every request that comes in over HTTP, MCP or the WebSocket. The sweep is the one place later missions hang a time-based passage on: the `veto` deadline of a gate (MIS-0181) is read by it.

## Scope

**Out of scope.**
- The `veto` gate deadlines themselves: MIS-0181 adds them to the sweep.
- Lease expiry of jobs: MIS-0166 has its own rule and clock, and may call the sweep's helper if it wants.
- Contradicting an assumed question: MIS-0192, unchanged.

**Accepted risks.**
- The sweep runs in each server process; two servers on one data directory are refused already (DEC-0104), so no second sweeper exists.
- A sweep that fails on one project says so once on stderr and tries again at the next tick, as the checks poll does.

**Review focus.**
- `Assumed` reachable from a request: milestone 2.
- A question assumed twice, or assumed before its delay, after a restart: milestone 1.
- A sweep that holds the project's writer longer than one transaction per question: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **What is due, as a pure function.** A `sweep` module of the model takes the project's snapshots, its Settings and a time, and returns the writes that have come due: for now the `Assumed` of each question for which `Question::assumption_due(delay, now)` holds, the actor being a policy actor the model names. The same call twice returns nothing the second time once its writes are applied.
2. **The tick on the server.** Each project's server task runs the sweep every `sweep.every` seconds (a key of `server.toml`, default 60, at least 5) and writes what it returns through the project's writer, one transaction per write, as an internal command that no route, tool or message can send. The event keeps the policy actor and no token id. The CLI's `assume_due` and its call when a session asks a question are removed.

## Checklist

- [ ] On a project with three non-blocking questions asked 3 days, 1 day and 1 hour ago and a delay of 2 days, the first sweep assumes the first only; after the delay has passed for the second on a controlled clock, the next sweep assumes it, shown by server tests.
- [ ] Running the sweep twice, and restarting the server between two sweeps, writes each `Assumed` once, shown by a server test.
- [ ] A blocking question, an answered one and a declined one are never assumed, shown by model tests.
- [ ] An `Assumed` event sent as a request with a human token, a runner token, a job token or an owner token, over HTTP, the WebSocket and MCP, is refused, shown by server tests.
- [ ] The assumed event's actor is the policy and it carries no token id, shown by a server test reading the event.
- [ ] A sweep that fails on a project is said once on stderr and the next tick runs, shown by a server test with a failing writer.
- [ ] `git grep -n "assume_due" crates/` hits nothing outside tests that assert its absence, shown in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the report of MIS-0192 first: it says why the tick is missing and how `Assumed` is refused to agents today.
- Why `checks_flow.rs`: `poll` is the pattern for a periodic task on a project (an interval, an error said once, the next tick tries again). Reuse its shape.
- Author's choice: the sweep is in the server, not in the runner, because the server is the orchestrator (DEC-0110) and a project with no runner must still assume its questions. The actor is the policy because DEC-0074 records veto and auto passages that way; if the model has no policy actor yet, add the smallest one that the gate check of DEC-0010 treats as not human.
- Needs MIS-0192 and MIS-0180 merged; both are.
- Stop if the model cannot express "the policy as actor" without changing DEC-0010's rule that a human gate has one human actor; say so in the report.
