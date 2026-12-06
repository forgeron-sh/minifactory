+++
id = "DEC-0114"
title = "The steward is dropped; a `triage` agent treats the tickets in `triage`, since everything to do is a ticket"
status = "accepted"
kind = "architecture"
supersedes = ["DEC-0051"]
+++

## Context

DEC-0051 gave the factory a steward that read the notes every N missions and proposed draft initiatives. Since then the work to do became tickets (DEC-0065): requests, defects, incidents, risks, debt and tasks, written by humans, by agents in every role, and by the inspection (DEC-0091). Every one of them starts in `triage` when an agent wrote it. The steward is too specific for that world: it reads a set of notes on a counter, proposes one kind of thing, and nothing treats the tickets that wait. On 2026-12-05 the human dropped it completely and asked for an agent whose job is the tickets in triage.

The human delegated the acceptance of decisions in this thread, so this decision is accepted by Claude in the human's name.

## Choice

**The steward is retired.** DEC-0051 is superseded. Its role, its `[steward]` table of the rules, its instructions, `run --steward`, the delivery origin `steward` and the "every N missions" interval go.

**A factory agent `triage` takes its place.** It is the role that treats tickets. It is bound to the project, not to a mission, works in no worktree and edits no code, no mission and no decision, like the steward before it (the role keeps what DEC-0051 gave a project-bound session: its session and drive are bound to the project, and it asks only non-blocking questions at the project scope).

**What it does.** For each ticket in `triage` (every type but a question, which DEC-0065 routes to an answer), it reads the ticket, the Product and Architecture, the accepted decisions, the open missions and deliveries and the other tickets, and does one of a closed set of things:

- **accept**: moves the ticket to `backlog`, with a priority and, when the ticket asks for it, a type fixed;
- **won't do**: moves it to `won't do` with a reason;
- **link**: marks it a duplicate of, or related to, another ticket, mission or delivery, and moves it to `won't do` when it is a duplicate;
- **group**: puts accepted tickets in a draft delivery (DEC-0063) with `origin = triage` and the tickets it gathered, never an initiative;
- **ask**: writes a non-blocking question at the project scope when the ticket cannot be judged without an answer;
- **shape**: asks for a pitch or a mission to be written, by moving the ticket to `shaping` or by writing a draft mission request that the `author` takes. It writes no mission itself.

**It acts through the gate, not around it.** Moving a ticket out of `triage` is the gate `gate.triage-ticket` of DEC-0065 and DEC-0074. Under the policy `human` the agent writes its choice as a recommendation on the ticket (a line on the ticket, shown in the Inbox next to the ticket) and the human confirms or overrides it; under `veto <delay>` the move passes at the deadline unless refused; under `auto` it passes now. Accepting a decision, a release or a risk stays `human` whatever is written (DEC-0074), so a ticket of type risk is always only recommended.

**When it runs.** The server queues a `triage` job when a ticket enters `triage`, with the other jobs of the queue (DEC-0102, DEC-0110), after a short settle time so that several tickets arrive as one batch. The factory setting `triage` is `auto` (default) or `manual`; under `manual` the job waits `held` and `minifactory run --triage` asks the server to release it. There is no counter of missions. The human can also start it by hand.

**Its cap.** One job treats at most the number of tickets a Settings key `triage_batch` says, oldest first, so a long backlog never produces one huge session.

## Consequences

- `Role::Steward` becomes `Role::Triage` with the same project-bound handling; the exhaustive matches, the role markers (DEC-0035) and the drive and question special cases follow it. `Origin::Steward` becomes `Origin::Triage`; the server rule "a delivery written by the steward is never an initiative" becomes the same rule for `triage`.
- DEC-0092's list of factory agents reads `inspection`, `triage`, `product`, `bench`; DEC-0110's `run --steward` reads `run --triage`; DEC-0063's draft deliveries come from `triage` (and the human), not from a steward; DEC-0065's gate names the triage agent where it named the steward.
- Settings lose the steward interval and gain `triage` and `triage_batch`.
- The inspection's recommendations (DEC-0091) are triage tickets and are treated by this agent, so the loop from friction to backlog needs no extra role.
- Not decided here: letting the triage agent decide risks or merge duplicates of a different type than its own. It does not.
