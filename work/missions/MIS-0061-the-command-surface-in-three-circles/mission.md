+++
id = "MIS-0061"
title = "The command surface in three circles: run carries missions and steps through phases, orchestrate carries the queue, status, show, view --all, answer, abandon"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0040", "DEC-0017", "DEC-0021", "DEC-0025", "DEC-0026", "DEC-0030", "DEC-0035", "DEC-0037"]
context = ["CLAUDE.md", "work/decisions/DEC-0040-the-command-surface-in-three-circles.md", "work/decisions/DEC-0021-orchestrator-defaults.md", "work/decisions/DEC-0025-a-stopped-mission-is-held.md", "work/decisions/DEC-0030-the-overview-of-several-projects.md", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/src/orchestrate/queue.rs", "docs/getting-started.md"]
touches = [
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/**",
  "crates/minifactory-model/tests/**",
  "crates/minifactory-cli/src/**",
  "crates/minifactory-cli/instructions/*.md",
  "crates/minifactory-cli/tests/cli/**",
  "docs/getting-started.md",
  "README.md",
]
drives = []
+++

## Objective

Build DEC-0040 (accepted). Read it in full: it is the specification, its tables included. This mission changes which commands exist, what they are called and what `run` and `orchestrate` do. It does not change how any output looks: that is DEC-0041 and the next mission, so keep each command's current text form, only renamed where the command is.

Touches are wide on purpose: the surface crosses the binary. Stay inside them; never edit a decision.

## Milestones

1. **`run` carries missions, `--step` takes one phase.** `run <MIS-ID>...` takes one or more missions and, for each in the order given, does what `orchestrate <MIS-ID>` does today after MIS-0058: it makes or finds the worktree, launches the role whose turn it is from that worktree, resumes a coder at running round 0 when the run starts, reads the mission after each session, merges a done mission, and stops where only a human can go on with the reason and the next command. Several missions: a stop on one ends the run (exit 1), as the single-mission orchestrate does; say in the report if another rule seemed better. `run <MIS-ID> --step` takes only the next phase (one session of the role whose turn it is, or the merge of a done mission) and stops, printing the phase that comes next as `next: minifactory run <MIS-ID> --step`, or the human's command when the next phase is the human's; it takes exactly one MIS-ID. `--timeout` and `--dry-run` keep their meaning (`--dry-run` prints the next phase's command, as `run --dry-run` does today, and launches nothing). The old forms are removed: `run <MIS-ID> <role>` and `orchestrate <MIS-ID>`. The single-session launcher stays as internal code; only its command form goes. Tests: the existing `run` and `orchestrate` CLI tests are rewritten on the new forms; add tests for `--step` going coder → reviewer → merge on a stand-in agent, for `--step` resuming a coder, and for `run` with two missions.

2. **`orchestrate` carries the queue and picks up new missions.** `orchestrate` takes no mission (an argument is a usage error, exit 2). It carries the validated missions in turn, oldest validation first, with its current rules for a stop (question or problem left as is, any other stop holds the mission, interrupt ends the run), and after each mission it reads the queue again, so a mission validated while it runs is carried too; it ends when no validated mission is left that it has not already stopped on. One session at a time. Tests on the queue module and one CLI test where a second mission is validated during the run.

3. **`status`, `show` of a mission, `view --all`, `answer`.** `inbox` becomes `status`: what waits on the human as today, then one line counting running and queued missions with `minifactory view` as the command. `board` goes: `show <MIS-ID>` prints what `board` printed (with `--json`, what `board --json` gave), and `show` of any other entity is unchanged. `overview` becomes `view --all` with the same behaviour (terminal or not, `--json`). `question answer` becomes `answer <QST-ID> "<text>"`; `question ask` stays for agents. The view's own act on a question runs `answer`. Tests renamed and kept.

4. **`abandon` and `accept` that writes AGENTS.md.** In `minifactory-model`, a human `Abandoned` event is accepted from draft, ready, running, review, held and problem, and refused from done and abandoned; `resolve` keeps its rules. In the CLI, `mission abandon <MIS-ID>` is a human gate that is refused while a session of that mission is live (its end not recorded and its heartbeat younger than the configured heartbeat times three), with the reason and `minifactory logs <MIS-ID>` as fix. `decision accept` writes `AGENTS.md` as `agents` does, in the main working tree, after the decision is recorded, and prints one line saying to commit it; a failure to write it is a warning, never a failure of `accept`. Model tests for each state; CLI tests for abandon of a running mission with and without a live session, and for `accept` writing the file.

5. **`list` filters and JSON lines.** `list <type>` takes `--state <state>` and `--mission <MIS-ID>` (the entities linked to that mission; refused with a fix line for a type that has no link to a mission). With `--json`, `list` prints one JSON object per line instead of one array. Tests.

6. **Help in circles.** `minifactory --help` lists, in this order and under these headings, `Work` (init, decision, mission, run, orchestrate, answer, sync), `Read` (status, view, show, logs, log, list, search, notebook, diff), and hides the agents' circle (instructions, milestone, review, fix, question, drive save) and the repair commands (worktree, merge, checks, agents, drive create/caps/clean); with `MINIFACTORY_ROLE` set to an agent role, an `Agent` heading with the agents' circle comes first. Hidden commands still answer `--help` by name and still run. If clap cannot group subcommands under headings, write the help text by hand in one place and test it. `--help` ends with the exit codes of DEC-0041 (0, 1, 2, 3, 124); making the code match them is the next mission, so here only `2` for a usage error must hold.

7. **Instructions, guide, README.** The four texts in `instructions/` name the new commands wherever they named `board`, `inbox`, `question answer` or the old `run`/`orchestrate` forms; the test that checks every command named exists keeps passing. `docs/getting-started.md` is rewritten for the new surface: the cycle uses `run` and `run --step`, the supervision table uses `status`, `view`, `show`, `logs`, `view --all`; repair commands get one short section. README's command lines follow.

## Checklist

- [ ] No removed name is left in `src/`, `instructions/`, the guide or the README, except in a test that checks it is refused.
- [ ] Exhaustive matches on project enums, no `_` on `Command`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder.

## Out of scope

- How output looks, the plain and human forms, exit codes beyond 2 (DEC-0041, next mission).
- Several sessions at once.
- Session logs in the store (MIS-0060).
