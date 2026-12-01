+++
id = "DEC-0005"
title = "Findings: agents propose in the mission drive, the reviewer integrates them into the notebook, a shared drive"
status = "superseded"
superseded_by = "DEC-0046"
kind = "process"
+++

## Context

Agents notice things the next agent should know ("this module is fragile"). Without a place for them, the knowledge is lost between missions.

## Choice

- The repository notebook is a drive (DEC-0004) named `notebook`: scope `shared`, lifetime `permanent`, free layout of one file per finding, writers `reviewer`, readers everyone. It has no special mechanism of its own.
- The coder and the fixer write what they find in the `findings/` folder of their mission drive, as proposals.
- The reviewer decides whether and how each one enters the notebook. Only reviewers write to it, one after another. Nothing is ever deleted, only added.
- Each finding points to a file and a commit and has a status: open, fixed or obsolete. The fixer notes "I think it is fixed"; the reviewer closes it on the next review.
- A mission's brief includes only the findings linked to its files.
- A finding is an observation, not a rule. A remark that must last is promoted to a decision, which a human accepts.

## Consequences

The notebook is a project memory detached from the codebase. Without a status and a commit link it fills with false remarks, so both are required. Other permanent shared drives can exist beside it, for example one holding reference material that several missions read.
