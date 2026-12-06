# MIS-0265 report

This mission is only partly done. One commit writes the procedure of the `triage` agent with the commands that exist today. The server work of milestone 1 and the Inbox work of milestone 2 are not done, for the reasons below.

## What changed

- `crates/minifactory-cli/instructions/triage.md` replaces the placeholder. The agent reads the decisions, the open missions and deliveries and the other tickets, then does one thing per ticket: accept (`ticket accept`), won't do or duplicate (`ticket wontdo`), group into a draft delivery (`delivery new`, which the CLI already marks `origin = triage`, never an initiative), ask (`question ask` at the project scope, not blocking), or leave the ticket for shaping with a question. A risk and a question are never moved.
- Where the gate `gate.triage-ticket` refuses the agent (policy `human`, or a risk), it writes its choice as a non-blocking project question that begins "Recommend accept for <ID>" or "Recommend won't do for <ID>". This stands in for the recommendation field of DEC-0114 until that field exists.
- Instructions version 4.6.0 with its changelog entry. The required words of the triage text and its test now name the four writes.

## Not done, and why

- **The `triage` job cannot be queued yet.** The `jobs` table, `Job`, `JobScope` and the job token are all keyed by a mission. A project-bound job has no mission, so queueing it after a settle time, one at a time, capped by `triage_batch`, means changing the claim, the token scope and the runner. That is a design choice larger than this mission's text, and `run --triage` already sends a request that the server cannot queue (`run_of_the_triage_is_a_request_the_server_cannot_queue_yet`).
- **No recommendation field on the ticket.** `TicketEvent` has `Accepted`, `WontDo` and `Followed` only. The gate sweep (`Due::PassGate`) therefore has nothing to read for a ticket in `triage`, and `passage` in `crates/minifactory-server/src/sweep.rs` returns `None` for `Gate::TriageTicket`. The `Due::AcceptTicket` item of MIS-0184 is still open.
- **The Settings keys `triage` and `triage_batch` do not exist yet.**
- **No `link`, `shape` or `ticket recommend` command.** The procedure uses a question for each.
- **`ticket accept` sets no priority or type**, and no server rule refuses a risk: the text makes both the agent's own rule. The server refuses the agent under `veto` until the deadline, and nothing passes the ticket at the deadline yet. `triage_may` still lets the agent attempt delivery moves and initiative writes; only the server refuses them. The session has no `triage_batch` cap.
- **The Inbox row with confirm and override keys is not built.**

## Suggested cut

1. Model and server: `Recommendation` on the ticket, the `TicketEvent::Recommended` event, `Due::AcceptTicket` in both sweeps, and the server refusal of a risk.
2. Server and protocol: a project-bound job (mission optional in `jobs`, `Job` and `JobScope`), the settle time, the one-at-a-time rule, the Settings keys and `run --triage`.
3. CLI: `ticket recommend`, the Inbox row, and the move of the procedure from questions to the recommendation.

## Checklist

- The procedure text and its guard: `cargo test -p minifactory-cli`: 734 bin tests passed and 1 failed (`events::tests::every_builtin_view_answers_on_an_empty_warehouse`, no `duckdb` binary, as on main); the instructions tests and `instructions_version` pass.
- Every other checklist line of the mission is not done.

## Tests removed

Renamed, same assertions except the expected version, because the instructions version moved from 4.5.0 to 4.6.0: `the_version_is_4_5_0_and_its_changelog_entry_stands_above_4_4_0` is `the_version_is_4_6_0_and_its_changelog_entry_stands_above_4_5_0`. Nothing else is removed.
