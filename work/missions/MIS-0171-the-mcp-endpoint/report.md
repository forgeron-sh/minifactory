# MIS-0171 report

## What was built

The server answers MCP at `POST /p/<slug>/mcp`, on the streamable HTTP transport: one JSON-RPC message in, one JSON message out, no session and no server-initiated stream (`GET` and `DELETE` answer 405, a notification answers 202). It speaks `initialize`, `ping`, `tools/list` and `tools/call` for the revisions 2025-06-18, 2025-03-26 and 2024-11-05.

The tools come from the protocol: `minifactory-protocol` gains `tools.rs` with `TOOLS`, `Call` and `Command::tool` / `Query::tool`. A call's arguments get the serde tag of the command or query added and are read by the types that already exist, so a field of a command changes its tool with no second definition. The two `tool` matches have no `_` arm: a variant added to `Command` or `Query` does not compile until it has its entry in `TOOLS`. The request is judged by the same `reach` as every route (token, project, protocol header) and a write goes through `Project::write`, so the human gate of DEC-0010 and the `syncId` and delta broadcast of MIS-0162 apply unchanged. A refused call is a tool result with `isError` set and the `Refusal` as its JSON; a missing, unknown or revoked token is a plain 401 before any MCP message is read.

## Choices not in the mission

- Written by hand on axum, not with `rmcp`. The transport needed is one POST and one JSON answer, `rmcp` would ask for a JSON schema of every model type to describe the tools a second time, and it brings a large dependency tree with a session manager for a server that keeps none. No dependency was added to the server. Tools carry `{"type": "object"}` as input schema and a one-line description of the arguments. If a client needs full schemas, they can be generated later from the model's types.
- The tool that queues a factory agent's job is not built: jobs do not exist in the protocol yet. It comes with the job queue slices as one more entry of `TOOLS`.
- `docs/self-hosting.md` does not exist; the instructions to add the endpoint to Claude Code are in a new section of `docs/getting-started.md`, added to the touches.
- The tests use `ureq` as the MCP client, not the SDK's client, since the SDK is not used.

## Checklist

- Tools listed, one per command and query: `mcp::a_client_initializes_and_lists_one_tool_per_command_and_query`, and in the protocol crate `tools::tests` (tool name is the serde tag, arguments become the message). The job tool is not part of this slice.
- Runner refused, human accepts as actor `human`: `mcp::a_human_token_accepts_a_decision_and_a_runner_token_is_refused`.
- No, unknown or revoked token is 401: `mcp::no_token_an_unknown_one_and_a_revoked_one_are_refused_with_401`.
- A write takes the next `syncId` and arrives as a delta: `mcp::a_write_through_mcp_takes_the_next_sync_id_and_reaches_websocket_subscribers`.
- Local gates, as the human asked on 2026-12-05: `cargo fmt`, `cargo test -p minifactory-protocol` (8 pass) and `cargo test -p minifactory-server --test server mcp` (6 pass). Clippy and the workspace run are left to CI.
