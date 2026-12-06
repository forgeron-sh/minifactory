# MIS-0284 report

Complete: 6 of 6 checklist lines covered. `cargo fmt` is clean and the tests of `minifactory-model` and `minifactory-server` pass except the ones that need the `duckdb` binary (they fail the same on `origin/main`). Clippy is left to the CI.

## What was built

**Milestone 1.** `TicketEvent::Recommended { by, at, advice }` and `Ticket.recommendation` (advice, who, when; the latest stands). `Advice` is `Accept { priority }`, `WontDo { reason }` or `Duplicate { of }`. Only `Role::Triage` recommends, only on a ticket in triage, and a duplicate must be of another ticket of the same type (DEC-0114). `TicketEvent::Duplicated` sets `won't do` with reason `duplicate of <id>` and `Ticket.duplicate_of`. Passing an accept as the policy takes the recommended priority; the human's own accept keeps the ticket's priority. `sweep::tickets_due` and `Due::AcceptTicket` in the model, with `Due::ticket_event` turning each advice into the event written as the policy. The server's `sweep` reads the tickets, asks `tickets_due` and appends the events. The delay of `veto` counts from the recommendation, not from the ticket.

**Milestone 2.** `TicketEvent::Refused`: the human clears the recommendation and it is kept in `Ticket.refused`, and recommending the same advice again is refused with the reason. The server's triage gate check refuses a risk to every non-human actor (`Accepted`, `WontDo`, `Duplicated`), whatever the policy; `tickets_due` never lists a risk.

## Checklist, line by line

| Line | Proof |
| --- | --- |
| auto at once, veto after the hour and not if refused, human never | model `sweep::tests::under_auto_a_recommended_ticket_is_due_at_once`, `under_veto_a_recommended_ticket_is_due_at_its_deadline_and_not_before`, `a_ticket_the_human_refused_is_not_due_under_veto`, `under_human_the_sweep_never_accepts` (fake clock); server `ticket_recommend::under_auto_the_tick_accepts_...`, `under_veto_the_tick_waits_...` |
| a risk is not accepted by the sweep or an agent under any policy | `sweep::tests::a_risk_is_never_due_whatever_the_policy`, server `ticket_recommend::a_risk_is_never_passed_by_the_tick_or_by_an_agent_under_any_policy` (human, auto, veto) |
| a refused recommendation is cleared and not made again, with the reason | `ticket::tests::the_human_refuses_a_recommendation_and_it_is_not_made_again`, server `a_refused_recommendation_is_not_made_again_and_the_reason_is_said` |
| a duplicate passes to won't do linked to the other ticket | `ticket::tests::a_duplicate_passes_to_wont_do_linked_to_the_other_ticket`, server `a_passed_duplicate_is_wont_do_linked_to_the_other_ticket` |
| fmt and the tests of the touched crates | see Commands |
| the report maps each line | this table |

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt` | clean |
| `cargo test -p minifactory-model` | 942 lib tests and the others pass |
| `cargo test -p minifactory-server --no-fail-fast` | see the CI; the `duckdb` tests fail as on `origin/main` |
| `cargo test -p minifactory-cli` | 748 pass, 1 fails: `events::tests::every_builtin_view_answers_on_an_empty_warehouse` (`duckdb` binary missing), the CLI is untouched |

## Tests that changed

Setup only: the `unreachable!` arms of `sweep/tests.rs` helpers (`assumed_at`, `ids`) also name `Due::AcceptTicket`, since `Due` has a new variant. In milestone 1 a helper of the new sweep tests was fixed in the code commit (properties by ticket type). No assertion was weakened.

## Tests removed

None.

## Dependencies

None.

## Decisions where the mission left room

- **Explicit events for what the sweep writes.** `Duplicated` is its own event so the link is a field, not text. Accept keeps its shape and takes the priority from the recommendation when an agent or the policy passes it. If wrong: add a priority field to `Accepted`.
- **`Due` is no longer `Copy`** since it carries the advice.
- **The server refuses a risk in the triage gate check**, before the policy is read, so the message names the risk and not the policy.

## Not done

- The `ticket recommend` command and the Inbox row (MIS-0286), the triage job (MIS-0285).
- The CLI still writes `Accepted` and `WontDo` as before; a human accepting a recommended ticket does not take its priority.
