<!-- codebase:begin agents/base -->
# minifactory: instructions for agents

Run `codebase check` before every commit: it certifies that the repository follows
`codebase.toml`.

- If .codebase/update/GUIDE.md exists, an update of the layers is in progress: read it first and follow it.
- Commit messages are Conventional Commits.
- Never commit a secret. Pin versions as `codebase.toml` says, and commit the lockfile.
- `CLAUDE.md` is one line, `@AGENTS.md`: edit this file, not that one.
<!-- codebase:end -->

<!-- codebase:begin agents/rust -->
## Rust

- No `unsafe`, `unwrap`, `expect`, `panic` or indexing in library code: the workspace lints say so.
- Add a crate with `codebase add crate <name> --lang rust`. Do it first in a new repository: until it has a crate, `codebase run check` stops on CBK-0522 (its steps `fmt`, `clippy` and `test` select no task).
- Run `codebase run check`: `codebase check`, then `fmt`, `clippy` and `test` of every crate. `codebase run deny` runs `cargo deny check` when cargo-deny is installed.
<!-- codebase:end -->


Minifactory is a development method for software built by agents: a CLI, a model of the work, and agents with distinct roles. This repository restarts the project from the decisions in `work/decisions/`.

## Where things are

- `work/decisions/` the decisions. The `status` in a decision's front matter is the authority: `proposed`, `accepted`, `rejected` or `superseded`. Only a human changes it. Do not build on a `proposed` decision as if it were settled.
- `work/missions/` the missions to carry out. One folder per mission, with a `mission.md`.
- `work/plan.md` the active delivery and what comes next; `work/deliveries/` its missions' delivery; `work/tickets/` the work to do, one file per ticket.
- `docs/direction.fr.md` the direction the decisions come from. French, the one exception to the English rule. When it disagrees with an accepted decision, the decision wins.
- `.nanofactory/` the work method (Nanofactory 0.3.0, DEC-0119 proposed): `METHOD.md`, the checklist, the review, the templates and `check.py`. Managed outside this repository: do not edit it here. `work/README.md` says how this repository applies it; the former flow is in `work/archive/`.
- `.claude/skills/` the `nf-*` skills of the method, which this repository is worked with, and the skills of the instructions set (DEC-0011), versioned as one set in `instructions/` and kept as the source of the product's instruction texts.
- `docs/research/` the research behind the instructions set, dated 2026-11-24.
- `docs/legacy.md` what to look at, and what not to copy, in `forgeron-sh/minifactory-legacy`.
- `crates/` the CLI: `minifactory-model` (model and rules, no I/O), `minifactory-store` (the model kept in git refs, one ref per entity) and `minifactory-cli` (the binary).

This repository does not run on Minifactory (DEC-0001): decisions and missions are plain files in `work/`, read and edited directly.

## Working on a mission

Missions follow the Nanofactory method (the region at the end of this file): read `.nanofactory/METHOD.md`, then the mission's `mission.md` and the documents it lists under context. `work/README.md` gives the local conventions: the branch `claude/mis-NNNN-<slug>`, `touches` and milestones as CI's `check mission` reads them.

1. A decision the mission lists as decided is not open for discussion. If it looks wrong, stop and say so in the report.
2. Never edit a decision during a mission.
3. End with a `report.md` in the mission's folder, with the front matter of `.nanofactory/templates/report.md`.

## Code rules

- At the start of a session, run `scripts/install-duckdb.sh` and put its destination (`~/.local/bin`) on PATH: the warehouse, view and `doctor` tests call the `duckdb` binary and fail without it. The CI uses the same script.
- `cargo check -p <crate>` after each edit; at the end, `cargo fmt` what you touched and `cargo clippy -p <crate> --all-targets -- -D warnings`.
- No unwrap, panic, `let _ =` on a fallible result, or unchecked index outside tests.
- Libraries use thiserror, the binary uses anyhow. `#[expect(lint, reason = "...")]`, never `#[allow]`.
- Exhaustive match, without `_`, on the enums of this project, wherever a new variant would need its own answer. Exception: `matches!` or `if let` may test one variant when every other variant, present or future, gets the same answer and that answer is the safe one (false, none, nothing done); add a comment when that is not obvious.
- A rule here that makes one piece of code clearly worse may be broken there, once, with a comment that says why. The reviewer judges the reason; a reason that would apply everywhere is a request to change the rule, not an exception.
- No GPL, AGPL or LGPL dependency. No dependency without a reason.
- `minifactory-model` does no I/O.

## Writing

- Everything is in English: code, comments, documentation, names of roles, fields and commands. Exception: `docs/direction.fr.md`.
- Comments say why, never what. No session history in documentation.
- Smallest change. Do not reformat what you did not touch.
- Command output stays short: details in a file, the error and its cause on one line.

<!-- codebase:begin agents/nanofactory -->

## Work method: Nanofactory

Work is planned and recorded in `work/` with the Nanofactory method: read `.nanofactory/METHOD.md` before a mission.

- Decisions in `work/decisions/` are the authority when `accepted`. Do not build on a `proposed` one. Only a human changes a decision's status.
- The next mission belongs to the `active` delivery of `work/plan.md`: the first `ready` one whose `depends_on` are all `done`.
- One agent runs a mission end to end (skill `nf-run`). It claims the mission by pushing its branch first; a branch that exists means the mission is taken. Past its `budget`, it stops with `problem`.
- A mission writes only its folder, the code, and the tickets it creates or closes. A finding becomes a ticket without a number in `work/tickets/triage/`; numbers are given when tickets are sorted (`nf-plan`).
- A second, fresh agent reviews only when the mission's `review` field names a trigger (`.nanofactory/review.md`).
- A choice between real options is a decision (`nf-decide`); if it needs measuring, a bench first (`nf-bench`).
- Stop and ask only in the cases of `.nanofactory/METHOD.md` section 6.
- Several missions at once: skill `nf-orchestrate`. An orchestrator merges alone only `afk` missions without review and with green CI; the owner merges the rest.
- Run `python3 .nanofactory/check.py` before pushing.

<!-- codebase:end -->
