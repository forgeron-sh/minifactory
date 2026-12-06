+++
id = "DEC-0119"
title = "This repository's own work follows the Nanofactory method 0.3.0: one agent per mission, a targeted review on triggers, tickets instead of the notebook"
status = "accepted"
kind = "process"
gain = "Missions run end to end in one session, in parallel where safe, without a review of every mission or a fix brief, so a slice of a few hours costs a few hours; open findings become sortable ticket files; the work/ folder takes the shape of Minifactory's own model (DEC-0063 to DEC-0075), so it can be imported once the factory runs."
risk = "Fewer missions get a second reader: a defect only a reviewer would have seen, and that no CI check covers, can merge on a mission without a review trigger."
size = "M"
size_means = "One scripted migration of work/ and AGENTS.md, no code; every later mission of this repository is run differently."
review_if = "Report front matter shows the same cause repeating over a delivery, or a defect a full review would have caught escapes to main."
from = "human"
superseded_by = ""
amended_by = []
+++

## Context

The owner accepted this decision on 2026-12-06.

The owner asked on 2026-12-05 to port Nanofactory into this repository, keeping existing numbers, and on 2026-12-06 to migrate it completely to Nanofactory 0.3.0 so that agents run on it. Nanofactory (`.nanofactory/METHOD.md`) is Minifactory's work model kept in plain files: the entities, prefixes, fields and states of DEC-0063 to DEC-0075, with the differences listed in its §9. This repository already keeps its work as plain files (DEC-0001), but in the shape of the former flow: four roles with their skills (DEC-0002, DEC-0011), a review of every mission against a fixed checklist (DEC-0085) run as a pipeline (DEC-0086), fix briefs and rounds, a notebook of findings, and `work/FLOW.md` with launch prompts.

Missions are slices of a few hours; a full review and fix round on each costs as much as the slice. The bookkeeping of the former flow drifts: at the migration, 104 missions had their `report.md` on `main` while still `draft` or `ready`.

## Decision

The work of this repository follows Nanofactory 0.3.0, as `.nanofactory/METHOD.md` and `work/README.md` say:

- one agent runs a mission end to end (`nf-run`), several in parallel through `nf-orchestrate`; a fresh agent reviews only when the mission's `review` field names a trigger (`.nanofactory/review.md`), one pass and at most one round of fixes;
- the gate is CI, plus the checklist of `.nanofactory/checklist.md` and `python3 .nanofactory/check.py`;
- work to do is a ticket file in `work/tickets/`; the notebook's open notes became tickets numbered from their notes; the notebook, `FLOW.md`, the launch prompts, the flow log and the plan of waves are kept unchanged in `work/archive/`;
- missions keep their numbers, folders and front matter; their statuses are set from `main` (a report means done); the open ones belong to DLV-0001 with their Needs as `depends_on`; new missions use `.nanofactory/templates/mission.md`;
- the `nf-*` skills are this repository's method; the skills of the former flow stay in `.claude/skills/` as the source of the product's instruction texts (`crates/minifactory-cli/src/instructions.rs`), not as the way this repository is worked on.

This decision is about how this repository is worked on. It changes nothing in the product Minifactory builds: the model, the CLI and the server keep the decisions that describe them.

For this repository's own work only:

- it supersedes DEC-0011's use of the skills as this repository's method (each role follows a versioned skill; findings go to the notebook) and amends DEC-0002 (four roles, three fix rounds), DEC-0008 (the author chooses difficulty and model: Nanofactory missions carry neither), DEC-0085 (every mission reviewed against a fixed checklist) and DEC-0086 (the review as a pipeline): their review becomes targeted;
- it amends DEC-0001: decisions and missions stay plain files in `work/`, in Nanofactory's layout;
- DEC-0021 and DEC-0029 are architecture decisions about the product's orchestrator and mission fields; `work/archive/FLOW.md` applied them locally. That local application ends; the decisions themselves are not changed;
- DEC-0094 (the author lists the tests a mission makes false) and DEC-0097 (orchestration on one machine) stay as they are and remain compatible.

None of these decisions is edited by this one beyond the link: each lists DEC-0119 in `amended_by`.

## Options set aside

- **Keep the former flow.** Rejected by the owner's request of 2026-12-05.
- **Rewrite history** (missions, notes and reports converted to the new fields). Rejected: a mechanical, faithful conversion; the archive keeps the old files as they were.
- **Wait for the factory to run this repository** (dogfooding). DEC-0001 still holds: the CLI is not required to work on this repository.

## Consequences

- A mission without a review trigger merges on CI alone; the orchestrator merges alone only `afk` missions with `review = []` and green CI.
- `touches` is indicative in METHOD §6, but CI's `minifactory check mission` (DEC-0086 stage 2) still fails a `claude/mis-NNNN-*` branch that changes a file outside `touches`, and checks the order of `## Milestones` commits. The CI wins: keep `touches` complete, or widen it in the mission.
- The code comments of `crates/minifactory-cli/src/instructions.rs` still name `work/notebook/`; they change with the code, in a mission.

## Delta

None: `work/product.md` was seeded with an Identity taken from `README.md` and `docs/direction.fr.md`, and `work/architecture.md` is empty.
