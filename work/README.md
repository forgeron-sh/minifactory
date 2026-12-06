# Work in this repository

Work is planned and recorded here with the Nanofactory method 0.3.0: `.nanofactory/METHOD.md`, the checklist, the review and the skills `nf-*` (DEC-0119, proposed). This file only says how this repository applies it. Decisions and missions stay plain files (DEC-0001): no CLI is needed to use them.

## Local conventions

- **Check**: CI (`.github/workflows/ci.yml`). Locally, `codebase check`, then `cargo check`, `cargo fmt` and `cargo clippy` of the crates touched (`AGENTS.md`); `python3 .nanofactory/check.py` verifies `work/`, in CI too.
- **Branches**: a mission's branch is `claude/mis-NNNN-<slug>`, pushed first: it is the claim. That name makes CI run `minifactory check mission`, which fails a file changed outside `touches` and checks `## Milestones`: each milestone gets its commits, tests first, with `milestone N` in the subject. Keep `touches` complete, or widen it in the mission.
- **Missions before the migration** keep their own fields (`difficulty`, `model`, `drives`, `lane`) and sections (Objective, Scope, Milestones, Checklist, Notes for the coder), and their reports have no front matter. The open ones also carry the 0.3.0 fields; a new mission uses `.nanofactory/templates/mission.md`, with `## Milestones` when CI should check its commits.
- **Review triggers of the open missions** were set by the migration from what they touch: `contract` for `minifactory-protocol`, `data` for `minifactory-server` or `minifactory-events`, plus `concurrency` and `secrets` for MIS-0248; none for the CLI-only missions, the docs and MIS-0281 (tests only). Their `budget` comes from `difficulty`: low 120, medium 180, high 240 minutes. The author adjusts both when refreshing a mission.
- **Decisions** before DEC-0119 keep their front matter (`kind`, `superseded_by`, `amended_by`); new ones use `.nanofactory/templates/decision.md`.
- **Skills**: `nf-*` are this repository's method, each ending with the DEC-0091 Debrief that `crates/minifactory-cli/tests/debrief.rs` asks of every skill. The other skills of `.claude/skills/` are the source of the product's instruction texts (`crates/minifactory-cli/src/instructions.rs`, `instructions/`), kept in line with them by hand.
- `spikes/` keeps the spikes' reports and prototypes; code reads one of them (`crates/minifactory-cli/src/machine.rs`).

## What the migration of 2026-12-06 did

- The notebook, `FLOW.md`, `prompts/`, `flow-log.md` and the plan of waves (`plan.md`) → `archive/`, unchanged.
- The 60 open notes → one ticket file each in `tickets/`, numbered with the note's number, typed from the note's kind (defect DEF, risk RSK, debt, refactor and smell DBT, question QST, the rest TSK), with the note's body and fields. The notes `fixed` and `obsolete` stay in the archive only.
- Statuses: 104 missions whose `report.md` is on `main` but were still `draft` or `ready` → `done`; MIS-0096, replaced by MIS-0113 to MIS-0115 and never carried out → `abandoned`.
- The 31 open missions, all `draft` → DLV-0001 (`deliveries/`), the one active delivery of `plan.md`, with their Needs in the plan of waves as `depends_on`, `mode = "afk"`, `review` and `budget` as above. Open while a merged pull request names them: MIS-0258 (MIS-0258's was its planning pull request).
- `nanofactory.toml` marks everything numbered before the migration as history for the check.
