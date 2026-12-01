+++
id = "DEC-0045"
title = "agent.toml may say how to resume an agent session: Minifactory gives each session an agent session id, and resumes the coder's earlier session for its later rounds when a resume command is configured"
status = "accepted"
kind = "architecture"
+++

## Context

`work/FLOW.md`, DEC-0021 and DEC-0042 say the coder is resumed for fix rounds 1 and 2 and for a merge round. Nothing does it: `run` launches every session fresh (NB-0211). A fresh coder reads the brief and the branch, but not the reasoning of its earlier session, and spends time and tokens rebuilding it.

`agent.toml` is vendor-neutral (DEC-0016, DEC-0029): a command and a prompt with placeholders. Claude Code can be given a session id at launch (`--session-id <uuid>`) and resume it (`--resume <uuid>`); other agents have their own form, or none.

On 2026-12-01 the human approved the supervising agent's proposal and delegated the decision and its execution.

## Choice

- Every session `run` launches gets an **agent session id**, a random UUID that Minifactory makes, records on the session, and offers to `command` and `prompt` as the placeholder `{agent_session}`. An agent that takes no id ignores it.
- `agent.toml` gains an optional key `resume`: an argument list like `command`, with the same placeholders, where `{agent_session}` is the agent session id of the session being resumed. The prompt is the same as for a fresh launch.
- `run` resumes rather than launches fresh when all of these hold: `resume` is configured; the role is the coder; the mission's last coder session recorded an agent session id and ran on this host; and the coder is called for a fix round 1 or 2, a merge round, or milestones left under way. The new session records the id it resumed, and its own agent session id is that same id.
- A resumed process that exits non-zero without moving the mission is followed by one fresh launch of the coder, and the session log says so. Any other outcome is handled as for a fresh session.
- Without `resume`, everything is as today. The fixer of round 3 and the reviewer are always fresh.
- The guide shows the configuration for Claude Code: `--session-id {agent_session}` in `command`, and `resume` with `--resume {agent_session}` in its place.

## Consequences

- In the code, fix rounds 1 and 2 are launched under the role `fixer` with the coder's model (DEC-0029). "The coder" above means the coder's agent session: a fixer launch at round 1 or 2 resumes it, as `work/FLOW.md` has always said; round 3 is fresh (supervisor's note at MIS-0067's review, 2026-12-01).

- With Claude Code, a fix round or a merge round starts with the coder's full context, as FLOW.md has always said.
- An agent's own session store is local: a mission continued on another host starts fresh, by the rule above.
- The session record gains two optional fields (its agent session id, and the id it resumed); sessions stored before read back without them.
