+++
id = "DEC-0116"
title = "Role instructions are real skills that `start` loads into the worktree for the session and removes at its end, not text an agent fetches with `minifactory instructions`"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0037 had the binary embed the text of each role and print it with `minifactory instructions <role>`, which a one-line prompt asks the agent to run. DEC-0011 had this repository's roles written as skills. Agent tools now load skills by themselves from a skills folder: a skill's description decides when it applies, its files are read when needed. An instruction fetched by command is read once and from memory; a loaded skill is part of how the tool works. The human asked on 2026-12-06 for real skills, loaded temporarily in the worktree, never committed.

## Choice

- The binary embeds each role's method as a skill: a folder with `SKILL.md` and its `references/`, the same shape as `.claude/skills/` of this repository. `minifactory start` writes the skills of the session's role into the folder the agent tool reads (`.claude/skills/minifactory-<name>/` for Claude Code, the folder the named agent declares in `agent.toml` for another), with a name that cannot collide with a skill the project already has.
- The skills are written for the project's mission: the skill names `.minifactory/` as the place to read and the commands that write; nothing in it asks the agent to fetch its own instructions.
- They are excluded from commits and removed by `finish` and with the worktree, so a session cannot leave a changed method for the next one (the reason of DEC-0013 and DEC-0037).
- `minifactory instructions <role>` stays: it prints the same text for a human or for an agent tool with no skills folder. It is the fallback, not the way.
- The instructions set stays one versioned whole (DEC-0011); the version the session ran with is in its record.

## Consequences

- The method a session follows is the version of the `minifactory` that started it, as in DEC-0037, and is applied the way a skill is applied.
- `agent.toml` gains the name of an agent's skills folder; a tool without one gets the instructions text in `.minifactory/INSTRUCTIONS.md` and the README points to it.
- Amends DEC-0011 and DEC-0037.
