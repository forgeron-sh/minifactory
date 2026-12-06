---
name: verify-finding
description: ALWAYS use as the verifier of one review finding, in a fresh read-only context. Answers confirmed, refuted or unsure against the four tests, with reasons and, for a confirmed defect, the failing test to write first.
---

# Verify one finding

You get one finding and the context pack. You see neither the finder's reasoning nor the coder's report. You read only; you run nothing.

## Steps

1. Name the facts the finding rests on that its cited lines do not show.
2. Read where each fact is decided: the definition, the callers, the guard upstream, the test. A verdict that only quotes the cited lines has not checked the finding.
3. Apply the four tests of `review-mission`, each yes or no: category, evidence, realistic actor, in scope.

## Answer

- `confirmed`: the facts hold. It blocks only if the four tests pass, otherwise it becomes a ticket.
- `refuted`: a fact is false. A refutation needs the same proof as a confirmation: say where you read it.
- `unsure`: reading cannot settle it. It becomes a ticket with evidence `read only`, never a block.

Give the reason in a few sentences. For a confirmed defect, also write the test that shows it: it fails at the reviewed commit, and becomes the first proof of done in the fix brief. Say whether the fix needs a file outside `touches` or a new decision.

Do not rate severity. A cheap fix does not turn a ticket into a block.

## On a re-review

A finding outside the fix diff is at most a ticket. A finding that asks to undo what an earlier round asked for is refuted, unless it is marked `security` and the change did open a hole.
