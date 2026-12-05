+++
id = "DEC-0006"
title = "Missions, decisions and conversation live in git refs, like an external service"
status = "accepted"
amended_by = ["DEC-0100", "DEC-0104", "DEC-0109"]
kind = "architecture"
+++

## Context

In the legacy design, content (decisions, missions, checks) lived in the tree and state in refs. Content had to go through a pull request to be pushed, although a human gate (accepting a decision, making a mission ready) is the real review. An agent cannot accept a decision on its own anyway.

## Choice

- Missions (drafts included), decisions, initiatives, questions, findings and drives are events and trees in git refs, created and accepted directly, with no intermediate state between draft and ready. It behaves like calling an external service such as Linear.
- They no longer exist in the project's code. They are materialized as folders only in the working environments, so agents read them with `cat` and `grep`.
- What runs against the code (tests, checks, skills, rules) stays in the tree, because it must be at the right version when an old commit is checked out.
- `AGENTS.md` stays in the tree as a generated digest of what is accepted.

## Consequences

- GitHub does not show these refs: no diff, blame or search. The CLI must offer `show`, `log`, `search` and `diff` of good quality from the start.
- A new clone has nothing until the refspec is set by `minifactory init`, and CI must fetch the refs as well.
- GitHub cannot protect these refs against a force push. Misuse is detected afterwards, not prevented.
- Until the CLI exists, this repository keeps its own decisions and missions as files in `work/` (DEC-0001).
