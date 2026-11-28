+++
id = "NB-0177"
status = "open"
source = "demo rehearsal 2026-11-28"
file = ".claude/skills"
commit = "d9bb6c2"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A project that runs on Minifactory gets no role instructions: `agents` writes only `AGENTS.md` from the accepted decisions, and the skills of `.claude/skills/` are written for this repository's file flow (`mission.md`, `report.md`) and never tell an agent to call `minifactory milestone`, `review`, `fix` or `question`. Everything rests on the prompt the human writes in `agent.toml`. The rehearsal guide carries the steps in its example prompt. Needs a decision: does Minifactory ship role instructions for the projects it runs, and how (installed by `agents`, or printed into the prompt by `run`).
