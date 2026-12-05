+++
id = "DEC-0010"
title = "A human gate is passed by the human, whatever the tool: the CLI, or an agent the human drives"
status = "accepted"
amended_by = ["DEC-0104", "DEC-0109"]
kind = "process"
supersedes = ["DEC-0007"]
+++

## Context

DEC-0007 kept two human actors in the log, `human` (a command typed in a terminal) and `human via mcp` (the human saying yes to Claude), and tied the second to a confirmation the agent could not supply. That distinction costs a confirmation mechanism and a special case in the CLI, and it protects against nothing that matters here. When the human tells an agent to accept a decision, the human accepted it. The MCP was never the point: it is one transport among others.

## Choice

- A human gate (`accept`, `answer`, `approve`, `ready`) is passed by the human. If the human types the command, or tells an agent they drive to run it, the actor in the log is `human`. There is no `human via mcp` and no `human via agent`.
- One rule stays, because DEC-0002 depends on it: an agent session that the orchestrator launches to do a role (`author`, `coder`, `reviewer`, `fixer`) carries a role marker, and the CLI refuses it every human gate. A coder cannot accept its own work.
- The actors in the log are `human` and `agent:<role>`. Anything that does not carry a role marker is the human.
- An MCP server, if one is ever built, is an optional transport for the same commands. It is not part of the design and needs no confirmation of its own.
- Reading is free: `inbox`, `show`, `log`, through the CLI or any transport.

## Consequences

- The CLI has no confirmation prompt and no special case for a relayed decision.
- The guarantee is weaker than a confirmation on a real terminal: an agent that drops its role marker, or writes refs with `git` directly, can pass a gate. This is detected after the fact, not prevented (DEC-0006), and is acceptable for one person or a small trusted team.
- DEC-0007 is superseded. Its read-only-first build order for a supervision app and an MCP stays a useful order, not a rule.
