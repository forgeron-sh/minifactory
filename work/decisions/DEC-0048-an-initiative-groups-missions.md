+++
id = "DEC-0048"
title = "An initiative is an entity that groups missions under one goal; a human validates it"
status = "accepted"
amended_by = ["DEC-0063", "DEC-0068"]
kind = "architecture"
+++

## Context

`docs/direction.fr.md` lists initiatives among the governance entities, but the model has none. Drives (DEC-0047) and notes (DEC-0046) now take an initiative as a scope, and work such as the notes themselves spans several missions that share a goal and a place for their detail.

On 2026-12-01 the human approved the supervising agent's proposal and delegated the decision.

## Choice

- An initiative is an entity with its own ref (DEC-0009), prefix `INI` and counter. It holds a `title`, a `goal` in a few lines, and its `status`: `draft`, `active`, `done` or `abandoned`.
- A mission may name one initiative. The initiative lists its missions by reading them; it holds no list of its own, so a mission and its initiative cannot disagree.
- Moving an initiative from `draft` to `active`, and to `done` or `abandoned`, is a human gate (DEC-0010). A draft initiative appears in `minifactory inbox` like a draft mission.
- An initiative is `done` only when none of its missions is under way.
- An active initiative has a drive of scope `initiative`, created with it, and may carry notes of scope `initiative`.

## Consequences

- `minifactory initiative` creates, shows and lists initiatives; `show` lists the missions and the open notes of its scope.
- The overview of DEC-0027 and DEC-0030 can group missions by initiative.
