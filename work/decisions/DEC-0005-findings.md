+++
id = "DEC-0005"
title = "Findings: agents propose, the reviewer integrates into the repository notebook"
status = "proposed"
kind = "process"
+++

## Context

Agents notice things the next agent should know ("this module is fragile"). Without a place for them, the knowledge is lost between missions.

## Choice

- The coder and the fixer write what they find in the `findings/` folder of their mission's drive, as proposals.
- The reviewer decides whether and how each one enters the repository notebook, a folder with one file per finding, readable with `grep`.
- Only reviewers write to the notebook, one after another. Everyone else reads it, read-only. Nothing is ever deleted, only added.
- Each finding points to a file and a commit and has a status: open, fixed or obsolete. The fixer notes "I think it is fixed"; the reviewer closes it on the next review.
- A mission's brief includes only the findings linked to its files.
- A finding is an observation, not a rule. A remark that must last is promoted to a decision, which a human accepts.

## Consequences

The notebook is a project memory detached from the codebase. Without a status and a commit link it fills with false remarks, so both are required.
