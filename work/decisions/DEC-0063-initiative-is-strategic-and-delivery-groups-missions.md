+++
id = "DEC-0063"
title = "An initiative is the strategic level: a result aimed at over a period, with a measure; what DEC-0048 called an initiative, a group of missions under one goal, is renamed a delivery"
status = "accepted"
amended_by = ["DEC-0114"]
kind = "architecture"
+++

## Context

DEC-0048 named "initiative" the entity that groups missions under one goal, with its own drive, and DEC-0051 made the steward propose them in `draft`. In practice an initiative is a unit of delivery: a goal, the missions that serve it, a place for their detail. Nothing in the model holds the level above it: the result aimed at over a quarter, and whether the work reaches it.

The factory prototype (`docs/prototypes/factory-shell.py`) needs that level. It sits above the pitches of the shaping track and above the groups of missions. Linear names it "initiative", above its projects; the Opportunity Solution Tree calls it the outcome at the top of the tree. A pitch, once bet on, also needs a home for its missions that is not the pitch itself: a pitch is a proposal, and a proposal that holds missions blurs two life cycles.

On 2026-12-04 the human decided the naming: "initiative" becomes the strategic level, and the entity of DEC-0048 is renamed "delivery".

## Choice

**The hierarchy.** Initiative (strategy) > Pitch (proposal) > Delivery (deliverable) > Mission (execution) > Ticket (unit of work).

**Delivery.** The entity of DEC-0048, renamed, with prefix `DLV` and its own counter. Everything DEC-0048 says of an initiative holds for a delivery: a `title`, a `goal`, a status, the missions that name it, a drive of its scope, notes of its scope, and activation as a human gate (DEC-0010). It adds:

- an `origin`, one of:
  - `pitch`, with the pitches whose bet created it;
  - `steward`, with the tickets or notes the steward gathered;
  - `human`;
- an optional `initiative`: the strategic initiative it serves.

Its life cycle is the initiative's, with the same glyphs: `draft` → `planned` → `active` → `review` → `done`, or `abandoned` from any state but `done`.

- Anyone may write a draft delivery, the steward included (DEC-0051).
- Only an accepted decision moves it to `planned` (DEC-0068): the bet on its pitches, or a decision that authorizes `plan DLV-x`. The bet of DEC-0048 is that decision.
- Starting it (`active`) is a human gate; the author then writes its missions.
- When its missions are merged it goes to `review`: a session sets the goal against what merged, and the human closes it as `done` or `abandoned`, with the reason.

A pitch never holds missions. The bet on a pitch creates a delivery, or adds the pitch to an active delivery; the author then writes the missions, which name the delivery.

"Delivery" is chosen over the alternatives:

- "project" already names the repository, and the `project` scope of DEC-0046 and DEC-0047;
- "delivery" is the word the human used from the start ("a mission leads to a delivery");
- "epic" and "deliverable" carry the meaning of other methods.

Blume uses "delivery" for the unit of work that crosses its phases, which is closer to our mission. Here a delivery is a group of missions under one goal, never a single unit of work.

**Initiative.** A new entity with prefix `INI` and its own counter. It holds:

- a `title`;
- `why`, in a few lines;
- a `measure`: what is counted, in words;
- a `target`, and the `current` value with its history;
- a `period`, such as a quarter;
- a status: `draft` → `planned` → `active` → `review` → `achieved`, or `dropped` from any of them.

Anyone may write a draft initiative. Only an accepted decision moves it to `planned` (DEC-0068): the decision says what reaching the target gains, what it risks and how big it is. Starting it (`active`) is a human gate. At the end of its period, or when its measure reaches the target, it goes to `review`: a session writes the review (the measure against the target, the deliveries that served it, what they cost), and the human closes it as `achieved` or `dropped`, with the reason. Every move but the draft is a human gate (DEC-0010). An agent may update `current` from a measure the CLI can run, never the target. A pitch and a delivery may name one initiative.

**The steward.** DEC-0051 stands, with "initiative" read as "delivery": the steward proposes draft deliveries, with `origin` set to `steward`. It proposes no initiative.

## Consequences

- This decision amends DEC-0048 and DEC-0051. Their choices stand under the new names, so they are not superseded whole.
- The `initiative` scope of DEC-0046 and DEC-0047 becomes `delivery`. A drive or a note of that scope belongs to a delivery.
- The entity named initiative in the store and the CLI is renamed, once:
  - each `INI-NNNN` becomes `DLV-NNNN` with the same number;
  - links that name it are rewritten;
  - the old id stays readable in the event log as an alias;
  - `minifactory initiative` becomes `minifactory delivery`, and `minifactory initiative` then serves the new entity.
- The `INI` counter starts again for strategic initiatives, after the renaming, so no id names two entities at the same time.
- The view shows Initiatives at the top of the sidebar, above Tickets, and Deliveries under Build (DEC-0076).
- The code that implements DEC-0048 (`activate_initiative` in `minifactory-store`, the role checks of DEC-0051) is renamed by a mission of its own. Until then, the code and this decision disagree on the name.
