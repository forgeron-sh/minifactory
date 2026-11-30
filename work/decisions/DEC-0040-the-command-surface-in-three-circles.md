+++
id = "DEC-0040"
title = "The command surface has three circles: a short set for the human, structured reads for agents and scripts, and the agents' own steps; run carries missions, orchestrate carries the queue"
status = "accepted"
kind = "architecture"
+++

## Context

The first run with real agents (2026-11-30) showed a surface of 28 commands in one flat list. The human could not tell `run` from `orchestrate`, nor `board` from `show` and `log`, nor `inbox` from `view` and `overview`; the agents' own steps (`milestone`, `review`, `fix`) sat next to `orchestrate` in `--help`; `worktree` and `merge` are steps `orchestrate` already takes.

On 2026-11-30 the human reviewed a proposal from the supervising agent, approved it, added that `run` must resume where the mission is and carry the rest on its own by default, with an option to take one phase at a time by hand, and delegated the decision and its execution ("Go en autonomie sur prise de décision et exécution").

Practice for CLIs used by agents (articles and guides read on 2026-11-30, no standard): one machine format on every command, results on stdout and everything else on stderr, no prompt, stable exit codes, commands safe to retry, few built-in filters with `jq` for the rest.

## Choice

### The human's circle

| Command | What it does |
| --- | --- |
| `init` | Sets up the project (unchanged). |
| `decision propose / accept / reject / supersede` | As today. `accept` also rewrites `AGENTS.md` and says to commit it. |
| `mission new / ready / hold / release / abandon / resolve` | As today, plus `abandon`, which a human may run on any open mission (draft, ready, running, review, held, problem) when no session of it is live. `resolve` keeps deciding a mission in problem. |
| `answer <QST-ID> "<text>"` | Answers a question (was `question answer`). |
| `run <MIS-ID>...` | Carries each mission, in the order given, from where it is to merged: it makes the worktree, launches whichever role's turn it is, resumes a coder whose milestones are under way, launches the next role, and merges a done mission. It stops where only a human can go on, saying why and the next command. |
| `run <MIS-ID> --step` | Takes only the next phase (coder, reviewer, fixer, or the merge of a done mission), then stops and names the phase after it. Running it again takes that one. This is how a human goes one phase at a time. |
| `orchestrate` | Takes no mission. Carries every validated mission in turn, oldest validation first, and looks for newly validated ones after each, until none is left. One session at a time (DEC-0021). |
| `status` | What waits on the human, then one line of what runs and what is queued, each with the command that acts on it (was `inbox`). |
| `view [--all]` | The terminal view; `--all` is the view of every project of `projects.toml` (was `overview`). |
| `show <ID>` | One entity; for a mission, what `board` showed. |
| `logs <ID> [-n N] [-f]` | Unchanged (DEC-0038). |
| `sync` | Unchanged. |

`run` and `orchestrate` keep `--timeout` and `--dry-run` (which prints the next phase's command and launches nothing).

### Structured reads, for agents and scripts

`show`, `log`, `logs`, `list`, `search`, `notebook` and `diff` stay. `list <type>` takes `--state <state>` and `--mission <MIS-ID>`; any finer filter is the reader's `jq` or `grep`. With `--json`, a list prints one JSON object per line.

### The agents' circle

`instructions`, `milestone`, `review`, `fix`, `question ask` and `drive save` keep their names and their rules. `minifactory --help` lists only the human's circle and the reads; with `MINIFACTORY_ROLE` set it lists the agents' circle first. The role instructions name their commands as they are.

### Removed or hidden

- Removed: `board` (in `show`), `inbox` (`status`), `overview` (`view --all`), `question answer` (`answer`), and the `orchestrate <MIS-ID>` and `run <MIS-ID> <role>` forms (`run`, `run --step`).
- Hidden from `--help` but kept for repair and for CI: `worktree`, `merge`, `checks`, `agents`, `drive create / caps / clean`. Their help still works by name.

## Consequences

- `run` changes meaning: it no longer launches one session in the current directory. A human who wants one phase uses `--step`; `--step` always works in the mission's worktree.
- `orchestrate` stays sequential. Running several agents at once is a later decision: missions have no dependencies, but two missions that touch the same files conflict at merge, as MIS-0001 and MIS-0002 did in the demo.
- The guide, the role instructions and the tests follow the new names in the same mission. No alias is kept: Minifactory has no users yet.
- How each reader sees the output is DEC-0041.
