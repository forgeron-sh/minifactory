+++
id = "DEC-0114"
title = "This repository's own work follows the Nanofactory method v0.2: one agent per mission, a targeted review on triggers, tickets instead of the notebook"
status = "proposed"
kind = "process"
gain = "Missions run end to end in one session, without a review of every mission or a fix brief, so a slice of a few hours costs a few hours; open findings become sortable tickets; the work/ folder takes the shape of Minifactory's own model (DEC-0063 to DEC-0075), so it can be imported once the factory runs."
risk = "Fewer missions get a second reader: a defect only a reviewer would have seen, and that no CI check covers, can merge. The skills of the former flow stay installed until TSK-0348 is done, so two methods are visible for a while."
size = "M"
size_means = "One migration of work/ and CLAUDE.md, no code; every later mission of this repository is run differently."
review_if = "log.md shows the same cause (contract, review-loop) repeating over a delivery, or a defect a full review would have caught escapes to main."
from = "human"
superseded_by = ""
amended_by = []
+++

## Context

The owner asked on 2026-12-05 to port Nanofactory into this repository now, by migration, keeping existing numbers. Nanofactory v0.2 (`.nanofactory/METHOD.md`) is Minifactory's work model kept in plain files: the entities, prefixes, fields and states of DEC-0063 to DEC-0075, with deliberate differences listed in its §9. This repository already keeps its work as plain files (DEC-0001), but in the shape of the former flow: four roles with their skills (DEC-0002, DEC-0011), a review of every mission against a fixed checklist (DEC-0085) run as a pipeline (DEC-0086), fix briefs and rounds, a notebook of findings, and `work/FLOW.md` with launch prompts.

Since 2026-12-05 missions are slices of a few hours (`work/plan.md`); a full review and fix round on each costs as much as the slice. On the same day, 31 missions were left `ready` while their `report.md` exists (TSK-0347): the bookkeeping of the former flow drifts.

## Decision

The work of this repository follows Nanofactory v0.2, as `.nanofactory/METHOD.md` and `work/README.md` say:

- one agent runs a mission end to end (`nf-run`); a fresh agent reviews only when the mission's `review` field names a trigger (`.nanofactory/review.md`), one pass and at most one round of fixes;
- the gate is the repository's check in CI, plus the checklist of `.nanofactory/checklist.md`;
- work to do is a row of `work/tickets.md`; the notebook's open notes became tickets in `triage`, numbered from their notes; the notebook, `FLOW.md` and the launch prompts are kept unchanged in `work/archive/`;
- `work/flow-log.md` becomes `work/log.md`, its rows kept; new lines follow METHOD §8;
- missions keep their numbers, folders and front matter; new missions use `.nanofactory/templates/mission.md`;
- the `nf-*` skills replace the skills of the former flow, which move to `work/archive/skills/` once `crates/minifactory-cli/tests/debrief.rs` no longer requires every skill to carry the DEC-0091 debrief (TSK-0348).

This decision is about how this repository is worked on. It changes nothing in the product Minifactory builds: the model, the CLI and the server keep the decisions that describe them.

If accepted, for this repository's own work only:

- it would supersede DEC-0011 (each role follows a versioned skill; findings go to the notebook) and amend DEC-0002 (four roles, three fix rounds), DEC-0008 (the author chooses difficulty and model: Nanofactory missions carry neither), DEC-0085 (every mission reviewed against a fixed checklist) and DEC-0086 (the review as a pipeline): their review becomes targeted;
- it would amend DEC-0001: decisions and missions stay plain files in `work/`, in Nanofactory's layout;
- DEC-0021 and DEC-0029 are architecture decisions about the product's orchestrator and mission fields; `work/archive/FLOW.md` applied them locally (one fix round instead of three, lane, difficulty and model in `mission.md`). That local application ends; the decisions themselves are not changed;
- DEC-0094 (the author lists the tests a mission makes false) and DEC-0097 (orchestration on one machine) stay as they are and remain compatible.

None of these decisions is edited by this one; the owner records the links when accepting it.

## Options set aside

- **Keep the former flow.** Rejected by the owner's request of 2026-12-05.
- **Rewrite history** (missions, notes and log converted to the new fields). Rejected: the owner asked for a mechanical, faithful conversion; the archive keeps the old files as they were.
- **Wait for the factory to run this repository** (dogfooding). DEC-0001 still holds: the CLI is not required to work on this repository.

## Consequences

- A mission without a review trigger merges on CI alone.
- `touches` becomes indicative in METHOD §6, but CI's `minifactory check mission` (DEC-0086 stage 2, `crates/minifactory-cli/src/check.rs`) still fails a `claude/mis-*` branch that changes a file outside `touches`, and reads `## Milestones` from `mission.md`. Until the owner decides otherwise, the CI wins: keep `touches` complete, or widen it in the mission.
- Until TSK-0348 is done, the skills of the former flow remain in `.claude/skills/` and the `nf-*` skills are not installed; `CLAUDE.md` and `work/README.md` point to `.nanofactory/METHOD.md`.
- The code comments of `crates/minifactory-cli/src/instructions.rs` still name `work/notebook/` and `.claude/skills/`; they change with the code, in a mission.

## Delta

None applied by this migration: `work/product.md` was seeded with an Identity taken from `README.md` and `docs/direction.fr.md`, and `work/architecture.md` is empty.
