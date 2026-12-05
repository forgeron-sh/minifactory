+++
id = "MIS-0153"
title = "MCP and cloud runners: the server's MCP endpoint over the protocol's operations; a spike on starting Claude Code cloud sessions from a program, then the cloud pool kind"
status = "draft"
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
  "work/spikes/2026-12/**",
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/machine.rs",
  "crates/minifactory-cli/src/machine/**",
  "crates/minifactory-cli/tests/**",
  "docs/getting-started.md",
  "docs/self-hosting.md",
  "Cargo.lock",
]
drives = []
+++

## Objective

After MIS-0152 the server is reached by the CLI and by local runners. After this mission it also serves MCP at each project's `/mcp`, that is `/p/<slug>/mcp` (DEC-0104, DEC-0105): one tool per query and command of the protocol, plus one to queue a factory agent's job (DEC-0092), each judged with the caller's bearer token like any other request, so Claude can read a project, pass a gate with a human token, and launch work. Then a spike answers what DEC-0103 left open: whether a Claude Code session in Anthropic's cloud can be started and followed from a program in a way the project may rely on. On go, `machine.toml` accepts `kind = "cloud"`: the machine starts remote sessions with the job token alone, follows them, renews their leases, and returns the job when they end or vanish.

## Scope

**Out of scope.**
- `container` pools.
- Any agent tool other than Claude Code for the `cloud` kind.
- A website.

**Accepted risks.**
- If the spike finds no supported way to start and follow a cloud session from a program, the `cloud` kind is not built and the mission delivers the MCP endpoint and the spike report. This is a stated outcome, not a failure.

**Review focus.**
- An MCP call with a runner or job token passing a human gate: milestone 1.
- The machine's runner token, or a human token, reaching a cloud session: milestone 3.
- A cloud session that ended without the machine noticing, its lease kept alive: milestone 3.

## Milestones

1. **The MCP endpoint, tests first.** The server serves MCP over the streamable HTTP transport with the official Rust SDK. Its tools are generated from the protocol's queries and commands, so a command added to the protocol becomes a tool without a second definition; each call goes through the same authorisation and the same project writer as HTTP and WebSocket. `docs/getting-started.md` and `docs/self-hosting.md` say how to add the endpoint to Claude Code with a human token.
2. **Spike: starting a cloud session from a program.** Find the supported ways, current at the time of the mission, to start a Claude Code session in Anthropic's cloud from a program, give it a repository, a prompt and environment variables, follow its state, and stop it. Try the most promising end to end on a throwaway repository. Write `work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md`: what exists with links, what was tried, timings, limits, cost, and go or no-go.
3. **The `cloud` pool kind, on go.** `machine.toml` accepts `kind = "cloud"` with `agent = "claude-code"`. For a claimed job, the runner starts a cloud session with the job token in its environment and nothing else secret, follows it, renews the lease while it is alive, and ends or returns the job when it ends, fails or cannot be reached for 5 minutes.

## Checklist

- [ ] An MCP client listing tools gets one tool per protocol query and command plus the job tool, shown by a server test using the SDK's client.
- [ ] An MCP call accepting a decision with a runner token is refused, and with a human token succeeds with actor `human`, shown by server tests.
- [ ] An MCP call with no token or a revoked token is refused with 401, shown by a server test.
- [ ] A write through MCP takes the next `syncId` and reaches WebSocket subscribers as a `delta`, shown by a server test.
- [ ] The spike report exists, names each way it found with its source link, gives the timings of the one tried end to end, and ends with go or no-go and its reason, shown by the file.
- [ ] On go: a `cloud` pool claims a job and starts a session whose environment holds the job token and neither the runner token nor a human token, and the job ends `done`, shown by a CLI test against a fake cloud API that records what it receives.
- [ ] On go: a cloud session that stops answering for 5 minutes has its job returned and no further heartbeat sent for it, shown by a CLI test with a controlled clock.
- [ ] On no-go: `kind = "cloud"` is still refused by name with the spike report's path in the message, shown by a unit test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the reports of MIS-0149 and MIS-0152 first, once merged.
- Author's choices: the MCP endpoint first, since it needs nothing of the spike and is useful at once. The official Rust MCP SDK (`rmcp`), with its streamable HTTP server feature; check its licence with `cargo deny` and give its reason.
- The spike uses no account credentials of the human's beyond what the human gives the coder for it; if none is given, it stops at what public documentation says, and the report says the end-to-end test was not run.
- Tests made false: on go, the test of MIS-0152 that refuses `cloud` by name changes to accept the pool; the report names it.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
