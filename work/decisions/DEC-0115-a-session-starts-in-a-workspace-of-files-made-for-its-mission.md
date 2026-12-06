+++
id = "DEC-0115"
title = "A session starts in `.minifactory/`, a workspace of files made for its mission: everything it reads is a file, the CLI is for writing and for looking further"
status = "accepted"
kind = "architecture"
+++

## Context

Agents work best on files and folders: `ls`, `cat` and `grep` need no manual. Today a session learns its mission by asking the CLI (`show`, `milestone`, `minifactory instructions <role>`), one command per fact, each costing a turn and a guess about what to ask. The human asked on 2026-12-06 to load everything at the start instead: the milestones, the drives, what the mission needs, adapted to the mission, and to keep the CLI for writing and for going further when the agent really needs to. The human delegated the acceptance of decisions in this thread, so this decision is accepted by Claude in the human's name.

## Choice

**`minifactory start` makes the workspace.** `minifactory start <MIS-ID | SES-ID>` (the runner runs it before it launches the agent; a human or an agent may run it again to refresh) writes, in the worktree of the session, the folder `.minifactory/`:

- `mission.md` the mission as the server holds it, with its state and what is left;
- `milestones/NN.md` one file per milestone with its state, its text, its checklist lines and the files it may touch;
- `decisions/DEC-NNNN.md` each decision the mission lists as decided, in full, and `context/` the other files and entries it lists under context, as they are on the mission's base;
- `tickets/` the tickets the mission closes, `questions/` the open questions that concern it, `review/` the last review and fix brief when the session is a fix or a re-review;
- `product/` and `architecture/` the entries linked to the mission's paths (DEC-0089, MIS-0216);
- `drives/` the drives the role may read, kept up to date (DEC-0117);
- `README.md` a page that says what each folder holds, which commands write, and how to ask for more.

What is written depends on the role and the mission: a reviewer gets the diff's mission, the reports and the checklist, not the coder's scratch drive.

**Reading is files, writing is the CLI.** The generated files are read-only on disk, so a session cannot edit its own brief by mistake; every change of state goes through the CLI (`milestone`, `question`, `report`, `finish`...), which the server judges. The CLI also reads on demand what the pack does not hold: another mission, a milestone of a sibling, an entity by id.

**It is never committed.** `.minifactory/` is added to the worktree's exclusion file (`info/exclude`) by `start`, and `check` refuses a commit that holds it. It is removed with the worktree.

**It is fresh.** `start` reads one snapshot of the server (one `syncId`) so the files agree with each other; `minifactory start --refresh` rewrites the files that changed since, and the watcher of DEC-0117 does it for drives continuously. A session started again after a crash gets the same layout with its own progress in it.

## Consequences

- A session needs no `show` to begin: its first action is `cat .minifactory/README.md`. The prompt the runner gives is one line pointing there.
- The context brief of MIS-0216 is written into this layout rather than into the prompt.
- Amends DEC-0037 (the instructions are no longer fetched by command, see DEC-0116). Not decided here: what a role's skill says (DEC-0116) and how drives stay in sync (DEC-0117).
