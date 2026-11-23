+++
id = "DEC-0007"
title = "Human gates stay human; an MCP lets a human govern from Claude as the actor human via mcp"
status = "superseded"
superseded_by = "DEC-0010"
kind = "architecture"
+++

## Context

An agent must never accept a decision, answer a question, approve a mission or make it ready. Today that is guaranteed by a confirmation on a real terminal. A human also wants to supervise several repositories from one place and decide from inside Claude.

## Choice

- Reading is free: `inbox`, `show`, `explain`, through the CLI, an MCP server or a supervision app. State is plain git refs, so a reader fetches `refs/minifactory/*` and replays the logs with `minifactory-model`.
- Human writes (`accept`, `answer`, `approve`, `ready`) keep their gates. From a terminal the actor is `human`. Through the MCP the actor is `human via mcp`, and every call needs a confirmation from the human that the agent cannot supply, tied to the hash of what is accepted.
- The two actors are distinct in the log.

## Consequences

- The guarantee is weaker through the MCP: a client configured to approve calls automatically would defeat it. This limit is part of the decision.
- Build order: read-only MCP and multi-repository app first, then the write tools.
- Repositories in `solo` mode push nothing, so they are not visible to a remote app.
