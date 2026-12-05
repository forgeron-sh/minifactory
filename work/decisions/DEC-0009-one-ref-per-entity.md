+++
id = "DEC-0009"
title = "Every entity with its own page and thread has its own ref, under a global identifier"
status = "accepted"
amended_by = ["DEC-0100", "DEC-0104", "DEC-0109"]
kind = "architecture"
+++

## Context

A dashboard will list every milestone of the repository, and a human will click one to see its state and its discussion thread, the way a Linear issue works. With one event stream per mission, listing milestones means fetching every mission and replaying its log. Nesting milestones under their mission in ref names is also impossible: git refuses a ref that is both a file and a directory, so `missions/MIS-0001` and `missions/MIS-0001/J1` cannot coexist. A human commenting on one milestone while the coder advances another should not write to the same ref either.

## Choice

**The rule.** Whatever has its own page, its own state and its own thread has its own ref, named by a global identifier.

| Entity | Ref | Identifier |
| --- | --- | --- |
| mission | `refs/minifactory/missions/MIS-0001` | `MIS-NNNN` |
| milestone | `refs/minifactory/milestones/MIL-0001` | `MIL-NNNN` |
| fix item | `refs/minifactory/fixes/FIX-0001` | `FIX-NNNN` |
| decision | `refs/minifactory/decisions/DEC-0001` | `DEC-NNNN` |
| drive | `refs/minifactory/drives/DRV-0001` | `DRV-NNNN` |

**Links are fields, not names.** A milestone carries `mission` and its `position`. A fix item carries `mission` and its `round`. A mission holds the ordered list of its milestone identifiers. A dashboard shows "MIS-0001, milestone 2" from these fields.

**What a ref holds.** Events as commits (state steps, comments, verdicts). The tree of the latest commit holds a snapshot of the current state, so a reader shows an entity without replaying its history. A thread is the comment events on the entity's own ref.

**Identifiers.** Global per type and sequential, so they stay short and readable. A counter ref per type, `refs/minifactory/counters/<type>`, is advanced by compare-and-swap on the authority: the writer that wins takes the number, the other retries. A number is never reused.

**Content stays in drives.** The folder `milestones/<id>/` with notes and attempts lives in the mission drive (DEC-0004). The milestone ref holds state and discussion, not those files.

**Transitions that touch several entities** (the last milestone done and the mission moving to review) are pushed in one atomic push of several refs.

## Consequences

- A dashboard lists an entity type by listing its refs, and reads one entity from its latest commit.
- The progress steps of DEC-0003 are events on the milestone or fix item they concern, not on the mission.
- The ref count grows, about ten per mission. If that becomes a cost, closed entities can be archived into their mission.
- MIS-0001 models identifiers and progress for a work item inside a mission. A follow-up mission adjusts the model to the identifiers and per-entity events of this decision.
- Which writer may write which ref is a rule of the CLI, not of git. GitHub cannot protect these refs (DEC-0006).
