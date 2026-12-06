+++
id = "DEC-0001"
title = "This repository does not run on Minifactory: decisions and missions are plain files in work/"
status = "accepted"
amended_by = ["DEC-0119"]
kind = "process"
+++

## Context

The legacy repository built Minifactory with Minifactory. Its own state machine, guards and frozen checks got in the way of changing them: a mission that removed a guard was refused by that guard. The cost of that bootstrap was higher than the value of testing the tool on itself.

## Choice

Decisions and missions of this repository live as plain files in `work/`, read and edited directly, with their status in the front matter. No part of the CLI is required to work on this repository until the CLI is stable enough to be worth trying on a separate project.

## Consequences

- No dogfooding, and no bootstrap problem.
- A decision's `status` is a field of its file. Only a human changes it.
- `work/missions/` holds one folder per mission, with a `mission.md` and, at the end, a `report.md`.
- Trying the CLI on a real project is a later, separate step.
