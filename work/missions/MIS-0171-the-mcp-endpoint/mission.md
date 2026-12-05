+++
id = "MIS-0171"
title = "MCP: the server's endpoint at `/mcp`, one tool per protocol query and command, judged with the caller's token"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0105", "DEC-0103", "DEC-0104", "DEC-0010", "DEC-0092"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0105-one-protocol-crate-one-websocket-and-the-sync-engine.md",
  "work/decisions/DEC-0103-a-machine-declares-its-projects-their-priority-and-its-runners.md",
  "work/decisions/DEC-0010-human-gates-have-one-actor.md",
]
touches = [
  "crates/minifactory-server/**",
  "crates/minifactory-protocol/**",
  "docs/getting-started.md",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers the MCP endpoint. It is one slice of the feature below, first written as one mission, MIS-0153, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0162 merged first.

The feature as a whole, of which this slice does only its own milestones:

> After MIS-0152 the server is reached by the CLI and by local runners. After this mission it also serves MCP at each project's `/mcp`, that is `/p/<slug>/mcp` (DEC-0104, DEC-0105): one tool per query and command of the protocol, plus one to queue a factory agent's job (DEC-0092), each judged with the caller's bearer token like any other request, so Claude can read a project, pass a gate with a human token, and launch work. Then a spike answers what DEC-0103 left open: whether a Claude Code session in Anthropic's cloud can be started and followed from a program in a way the project may rely on. On go, `machine.toml` accepts `kind = "cloud"`: the machine starts remote sessions with the job token alone, follows them, renews their leases, and returns the job when they end or vanish.

## Scope

**Out of scope.**
- The spike and its report only: MIS-0172.
- The `cloud` pool kind: refused by name in MIS-0168 after the spike's no-go.
- `container` pools.
- Any agent tool other than Claude Code for the `cloud` kind.
- A website.

**Accepted risks.**
- The spike MIS-0172 concluded no-go: the `cloud` kind is not built, and this slice delivers the MCP endpoint alone.

**Review focus.**
- An MCP call with a runner or job token passing a human gate: milestone 1.

## Milestones

1. **The MCP endpoint, tests first.** The server serves MCP over the streamable HTTP transport with the official Rust SDK. Its tools are generated from the protocol's queries and commands, so a command added to the protocol becomes a tool without a second definition; each call goes through the same authorisation and the same project writer as HTTP and WebSocket. `docs/getting-started.md` and `docs/self-hosting.md` say how to add the endpoint to Claude Code with a human token.

## Checklist

- [ ] An MCP client listing tools gets one tool per protocol query and command, shown by a server test. The tool that queues a factory agent's job is not part of this slice: jobs do not exist in the protocol yet (MIS-0151 and the queue slices), and the tool comes with them.
- [ ] An MCP call accepting a decision with a runner token is refused, and with a human token succeeds with actor `human`, shown by server tests.
- [ ] An MCP call with no token or a revoked token is refused with 401, shown by a server test.
- [ ] A write through MCP takes the next `syncId` and reaches WebSocket subscribers as a `delta`, shown by a server test.
- [ ] `cargo fmt` and the tests of the touched crates pass; clippy and the workspace run are left to CI.
- [ ] The report maps each checklist line to the test or command that proves it.

## Notes for the coder

- This slice comes from MIS-0153; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the reports of MIS-0149 and MIS-0152 first, once merged.
- Author's choices: the MCP endpoint first, since it needs nothing of the spike and is useful at once. The endpoint is written by hand on axum rather than with `rmcp`: the transport needed is one POST in, one JSON message out, and the tools come from the protocol's own serde tags, which `rmcp` would ask to describe a second time with JSON schemas. The report says so.
- The spike uses no account credentials of the human's beyond what the human gives the coder for it; if none is given, it stops at what public documentation says, and the report says the end-to-end test was not run.
- Tests made false: none from the `cloud` kind, which stays refused by MIS-0168 after the spike's no-go.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
