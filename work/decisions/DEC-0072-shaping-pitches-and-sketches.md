+++
id = "DEC-0072"
title = "Shaping: a pitch is a proposal shaped before any mission, as in Shape Up, and a sketch is a space to think it through, with variants a human chooses"
status = "proposed"
kind = "process"
+++

## Context

Today the work starts at the mission: the author writes it from what the human asks. Nothing holds the step before, when a problem is understood, its worth is set, and a solution is tried on paper or as a prototype before anyone writes code. DEC-0063 places the pitch between the initiative and the delivery but does not describe it.

The prototype has a Shaping page and a page first called Workspaces. On 2026-12-04 the human renamed Workspaces to Sketches, to cover prototypes, drawings and any space where thinking comes before the work.

## Choice

**A pitch** (prefix `PIT`) is a proposal from the shaping track, as in Shape Up. It holds:

- the problem;
- the appetite: what it is worth, not what it costs;
- the solution, at the level of a sketch;
- rabbit holes and no-gos;
- the product delta it proposes (DEC-0069);
- its research (DEC-0071), its sketches, and the tickets it answers;
- the initiative it serves, if any (DEC-0063).

Its states are `idea` → `exploring` → `shaped` → `bet`, or `dropped` with a reason. A pitch never holds missions. Betting on it is accepting the decision that authorizes the bet (DEC-0068).

**A sketch** (prefix `SKT`) is where an idea is thought through before the code. It holds:

- its kind: `prototype` (it runs), `mockup` (a text frame or an image to compare), or `drawing`;
- its variants, side by side;
- its status: `active` → `in review` → `settled`, or `archived`;
- the variant a human chose.

A sketch is a drive of a new scope, `sketch`, written by the product role and the bench and read by everyone. A human chooses a variant when the sketch is `in review`. A mission links a sketch as a resource, so its coder reads it under `.minifactory/sketches/`. When a mission has an outcome review, it compares the result with the chosen variant. For a terminal product, the chosen variant is a text frame, which becomes the outcome check itself.

## Consequences

- This amends DEC-0047: a fifth drive scope, `sketch`, permanent until the sketch is archived, then cleaned by the human gate of DEC-0014.
- The view shows Shaping (a board by state) and Sketches under Discovery.
- The product role writes pitches and sketches; the human bets and chooses variants.
