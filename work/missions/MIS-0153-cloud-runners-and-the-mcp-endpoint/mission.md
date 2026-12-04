+++
id = "MIS-0153"
title = "Cloud runners and MCP: a spike on starting Claude Code cloud sessions from a program, then the cloud pool kind; the server's remote MCP endpoint"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0103", "DEC-0100", "DEC-0010"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0103-a-machine-declares-its-projects-their-priority-and-its-runners.md",
  "work/decisions/DEC-0100-the-factory-state-lives-on-a-server-one-cloudflare-deployment-per-project.md",
]
touches = [
  "work/spikes/2026-12/**",
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/machine.rs",
  "crates/minifactory-cli/src/machine/**",
  "crates/minifactory-cli/tests/**",
  "docs/getting-started.md",
  "server/src/**",
  "server/test/**",
  "server/package.json",
  "server/package-lock.json",
]
drives = []
+++

## Objective

After MIS-0152 a machine runs `local` pools only. After this mission it can also run a `cloud` pool, whose slots are remote Claude Code sessions the machine starts and follows: the session clones the project from GitHub, runs the job with the job token alone, and pushes its branch; the machine renews the lease while the session lives and returns the job when it ends or cannot be reached. The mission starts with a spike, because DEC-0103 leaves open whether such a session can be started and followed from a program in a way the project may rely on. Independently, the project server gains a remote MCP endpoint carrying the same operations as GraphQL with the caller's token, so Claude can read the project and launch work.

## Scope

**Out of scope.**
- `container` pools.
- Any agent tool other than Claude Code for the `cloud` kind.
- A web view.

**Accepted risks.**
- If the spike finds no supported way to start and follow a cloud session from a program, the `cloud` kind is not built and the mission delivers the spike report and the MCP endpoint only. This is a stated outcome, not a failure.

**Review focus.**
- The machine's runner token, or a human token, reaching a cloud session: milestone 2.
- A cloud session that ended without the machine noticing, its lease kept alive by heartbeats: milestone 2.
- An MCP call with a runner token passing a human gate: milestone 3.

## Milestones

1. **Spike: starting a cloud session from a program.** Find the supported ways, current at the time of the mission, to start a Claude Code session in Anthropic's cloud from a program, give it a repository, a prompt and environment variables, follow its state, and stop it. Try the most promising end to end with a throwaway repository. Write `work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md`: what exists, with links, what was tried, timings, limits, cost, and a go or no-go for the `cloud` kind.
2. **The `cloud` pool kind, on go.** `machine.toml` accepts `kind = "cloud"` with `agent = "claude-code"`. For a claimed job, the runner starts a cloud session with the job token in its environment and nothing else secret, follows it, renews the lease while the session is alive, and ends or returns the job when the session ends, fails or cannot be reached for 5 minutes. Slots of a `cloud` pool are bounded only by `slots`.
3. **The MCP endpoint.** The Worker serves MCP over streamable HTTP at `/mcp`, with tools for the queries and mutations of the GraphQL endpoint and one to queue a factory agent's job (DEC-0092), each judged as on GraphQL with the bearer token of the caller. `docs/getting-started.md` says how to add it to Claude Code with a human token.

## Checklist

- [ ] The spike report exists, names each way it found with its source link, gives the timings of the one tried end to end, and ends with go or no-go and its reason, shown by the file.
- [ ] On go: a `cloud` pool claims a job, starts a session whose environment holds the job token and neither the runner token nor a human token, and the job ends `done` with the session's end, shown by a CLI test against a fake cloud API that records what it receives.
- [ ] On go: a cloud session that stops answering for 5 minutes has its job returned to the queue and no further heartbeat sent for it, shown by a CLI test with a controlled clock.
- [ ] On no-go: `kind = "cloud"` is still refused by name with the spike report's path in the message, shown by a unit test.
- [ ] An MCP client listing tools gets one tool per GraphQL query and mutation plus the job tool, shown by a server test using the MCP TypeScript SDK's client.
- [ ] An MCP call accepting a decision with a runner token is refused, and with a human token succeeds with actor `human`, shown by server tests.
- [ ] An MCP call with no token or a revoked token is refused with 401, shown by a server test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the report of MIS-0152 first, once merged: it says what the mission before this one built and measured. It is not in `context` because it does not exist when this mission is written.
- Author's choices: the spike comes first and decides milestone 2, since DEC-0103 says the kind is added only once it works end to end. The MCP endpoint uses the official MCP TypeScript SDK (MIT); give its reason in the report.
- The spike uses no account credentials of the human's beyond what the human gives the coder for it; if none is given, the spike stops at what public documentation says, and the report says the end-to-end test was not run.
- Tests made false: none expected. Search run: `git grep -n "\"cloud\"" crates/minifactory-cli/src` after MIS-0152, whose refusal of `cloud` by name changes on go; that test's new expectation is the accepted pool.
