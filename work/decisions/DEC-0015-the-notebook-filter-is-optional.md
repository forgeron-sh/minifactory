+++
id = "DEC-0015"
title = "Missions record the paths they may touch; reading the notebook filtered by them is an option, not the only way"
status = "superseded"
superseded_by = "DEC-0046"
kind = "process"
+++

## Context

DEC-0005 says a mission's brief includes only the notebook findings linked to its files. Missions in the store do not record which files they may change, so the filter cannot be computed. On 2026-11-25 the human asked for the filter, and asked that it stay optional: an agent may be trusted to pick the notes relevant to its work from the whole notebook.

## Choice

- A mission records its `touches`: the path globs it may change, written in its plan and kept in its snapshot.
- `minifactory notebook` lists the notes of the drive named `notebook`. With no option it lists every open note: no filter. With `--for <MIS-ID>` it lists only the notes whose `file` matches one of that mission's `touches`.
- Who uses the filter is a choice of the prompt or the agent, not a rule of the CLI. This narrows DEC-0005's "includes only" to "can include only".

## Consequences

- Plans gain a `touches` key; a mission created without one has an empty list, and `--for` on it says so and lists every open note.
- The notebook keeps no special mechanism (DEC-0005): it is read like any drive, under its readers rule.
