+++
id = "DEC-0075"
title = "The Bench is a pipeline for a rational decision: a problem goes in, research, options and tries come out, a workshop loops with the human until they are satisfied, and it ends in a proposed decision"
status = "proposed"
kind = "process"
+++

## Context

Choosing a library, a behaviour or a way of working is done today in a conversation, and what was compared, measured and rejected is lost with it. `forgeron-sh/bench` showed for its own stack that the same small task, done once per candidate and measured by the same script, settles a technical choice better than an argument.

On 2026-12-04 the human asked for the Bench to become an agentic pipeline for rational decisions. A problem is posed, whether technical, product or process, and the pipeline finds a solution. It may include a workshop with the human, who works from their own Claude, gives feedback, and the loop goes round again.

## Choice

A bench (prefix `BEN`) has:

- its kind: `tech`, `product` or `process`;
- who asked it (the human, the product role or the steward), and what it is for (a pitch, a mission, a feature);
- the problem;
- its constraints, taken from the decisions and the Architecture;
- its criteria, each weighted `must`, `high` or `low`.

It goes through seven stages:

1. **Frame:** the problem, its constraints and its criteria.
2. **Research:** candidates gathered; those that break a constraint are dropped with their reason. What it learns is written as research (DEC-0071).
3. **Options:** the survivors, side by side.
4. **Try:** a session per option does the same small task, in a throwaway worktree or a sketch (DEC-0072), measured by the same script.
5. **Workshop:** a human gate in a loop.
   - The bench shows what it found, and the human answers in one of three places:
     - in the view;
     - with `minifactory bench feedback <BEN-ID> "<text>"`;
     - from their own Claude, with `minifactory bench workshop <BEN-ID>`, which pulls the bench and pushes back what they said.
   - Each round records who spoke, where, what was said and what it changed: a criterion, an option, a must.
   - The bench tries again, until the human is satisfied.
6. **Recommend:** an option, with its confidence and the evidence.
7. **Decide:** the human chooses, with `minifactory bench choose`. The bench writes a proposed decision (DEC-0068): what we gain, what we risk and the size come from its measures, and its delta drafts the libraries, tools, conventions, features or terms the choice implies.

Its states are `asked`, `researching`, `trying`, `workshop`, `recommended`, `decided` and `dropped`. It is in the Inbox while it waits on the human, in `workshop` and in `recommended`.

## Consequences

- A `bench` agent role runs the stages; its model is set in the factory's Settings (DEC-0074).
- The workshop works from the human's own Claude because `bench workshop` reads and writes the bench through the CLI, like any agent the human drives (DEC-0010): the human's answers are the human's.
- The view shows the Bench under Discovery. A bench opens on its pipeline (the stages, the loop, the rounds and an answer box), then its problem and its options.
