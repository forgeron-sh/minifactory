+++
id = "DEC-0049"
title = "A question is a note entity that is blocking or not; the notebook's questions become questions"
status = "superseded"
superseded_by = "DEC-0066"
kind = "process"
+++

## Context

DEC-0017 made the question an entity that stops the agent until the human answers. Reviewers also needed to ask things that should not stop anything, and wrote them as notebook notes of kind `question`: 36 of them on 2026-12-01. Two channels for one thing means some questions never reach the inbox.

On 2026-12-01 the human approved the supervising agent's proposal and delegated the decision.

## Choice

- The question of DEC-0017 takes the base of DEC-0046: it keeps its prefix `QST`, its counter, its options and its answer, and gains `scope`, `links` and a `blocking` property, `true` or `false`.
- A blocking question behaves exactly as in DEC-0017: the agent stops, `run` refuses the role until it is answered.
- A non-blocking question stops nothing. It waits in `minifactory inbox` after the blocking ones, and the agent carries on.
- Its life cycle is `open` → `answered`. Answering stays a human gate. An answer that must last links to the decision that records it.
- A question may be asked outside a mission, at the initiative or project scope, by a reviewer or the human.

## Consequences

- This amends DEC-0017; everything it says of a blocking question stands.
- The notebook's questions are imported as non-blocking questions (DEC-0046).
