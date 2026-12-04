+++
id = "DEC-0083"
title = "The Inbox holds everything that waits on the human, in a fixed order by kind, and nothing else"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0060 sends to the Inbox what `status` lists as waiting on the human. DEC-0063 to DEC-0081 add kinds that wait on the human, and each one says it goes to the Inbox, but none of them gives the whole list or the order. The prototype `docs/prototypes/factory-shell.py` (DEC-0082) has both.

## Choice

The Inbox lists, in this order:

1. **Questions to the human:** first those a mission is blocked on, then those an agent could not answer and routed to the human (DEC-0066).
2. **Initiatives in review:** is the target reached? (DEC-0063)
3. **Deliveries:** a draft with no plan proposed for it, then those in review (DEC-0063).
4. **Tickets to triage**, except questions, which come first (DEC-0065).
5. **Proposed decisions**, with their kind and size: accepting one applies its delta (DEC-0068).
6. **Missions:**
   - a draft to validate;
   - held, with the reason;
   - at a human gate, with that gate.
7. **Shaped pitches:** bet or drop (DEC-0072).
8. **Release candidates** to cut (DEC-0077).
9. **Proposed improvements:** trial or dismiss (DEC-0073).
10. **Sketches in review:** choose a variant (DEC-0072).
11. **Benches:** recommended, to choose; or in workshop when it is the human's turn (DEC-0075).
12. **Failed check runs** that did not go back to a coder by themselves (DEC-0078).

Each row gives:

- the record's id and title;
- a short line of what waits, in the human's words ("review: is its goal met?", "draft from the steward: propose its plan");
- the act keys of DEC-0082.

A record leaves the Inbox when the human acts on it, or when an agent moves it on. Within a kind, rows are listed oldest first.

## Consequences

- `minifactory status` lists in this order, so the Inbox still shows what `status` lists, in its order, as DEC-0060 says.
- The Inbox count in the sidebar is the number of distinct records listed.
- A kind added later states its place in this order, in its own decision.
