+++
id = "DEC-0113"
title = "The `cloud` kind is Claude Code started with `claude --cloud` from a machine signed in to the human's claude.ai account; the session reports itself to the server and a lease expires if it falls silent; Managed Agents becomes a second kind, not planned"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0111 picked Claude Managed Agents for the `cloud` kind, because the spike MIS-0172 found Claude Code cloud sessions could not be driven by a program. On 2026-12-05 the human corrected the aim: Claude cloud is Claude Code run with `claude --cloud`, executed and sandboxed on Anthropic's machines, started from a machine of theirs. An old PC can then hold about twenty such runners, since the work and its sandbox are at Anthropic and only a start command runs locally. Its usage counts on the human's subscription.

The spike refused mainly for two reasons: the start needs the human's claude.ai login, and the session cannot be followed or stopped by API. The first is wanted here: the machine is the human's own. The second is met by making the session report itself.

What the documentation (checked 2026-12-05, `code.claude.com/docs/en/claude-code-on-the-web` and `cli-reference`) gives:

- `claude --cloud "task"` creates a new cloud session for the current directory's GitHub remote at the current branch (`--remote` is a deprecated alias). Each call is its own session, and several run at once.
- `claude -p "message" --cloud <session-id>` queues a message into an existing session and exits without waiting; `--output-format json` gives `{ok, session_id, url}` or an error.
- It needs a claude.ai sign-in, not an API key, a plan with cloud sessions, and a branch pushed to GitHub with the Claude GitHub App installed or the repository bundled.
- Cloud sessions share the account's rate limits with all other Claude usage, and there is no separate charge for the VM.
- There is no command to list, follow or stop a session from the CLI; a session is archived or deleted in claude.ai.

## Choice

**The `cloud` kind of DEC-0103 is Claude Code `--cloud`.**

```toml
[[account]]
name = "claude-max"
provider = "anthropic"
billing = "subscription"
slots = 20

[[pool]]
name = "claude-cloud"
kind = "cloud"
agent = "claude-code"
account = "claude-max"
models = ["opus", "sonnet"]
slots = 20
builds = true
```

- The machine must be signed in to the account of the pool. The runner checks it before it claims anything and refuses the pool by name otherwise.
- The pool's `slots` is the number of cloud sessions at once, bounded by the account's `slots` (DEC-0111). A subscription's rate limits are shared across them, so the human sets `slots` to what the plan sustains.
- A `cloud` pool's account is `subscription` or `metered` as for any other: the billing is the account's, not the kind's.

**Starting.** For a claimed job the runner pushes the job's branch, then runs `claude --cloud` with the job's prompt in a checkout of the repository on that branch, and keeps the session id and url it returns. The prompt carries the job's token, so the session can use the project's MCP endpoint (DEC-0104, MIS-0171), and the instructions below. The token is the job's and no more, and it dies with the lease. The runner's own token never leaves the machine. The server's URL must be reachable from the cloud environment's network access setting, which the human sets in claude.ai; `machine show` says so.

**The session reports itself.** The runner cannot follow a cloud session, so the session does:

- it renews the lease by calling a heartbeat tool of the project's MCP at least every 60 s of work, and when it waits on a tool for longer it says so, so as not to expire;
- it saves its drives and pushes its branch as any session does;
- it ends by calling the job's `finish` tool with `done` or `failed` and its report, which returns the slot to the pool.

**The lease is the guard.** A cloud job whose lease is not renewed for 5 minutes, or whose session never called `finish` after its job's time limit, is marked `lost` and queued again, as DEC-0102 says. Its slot is free again at once. The runner then sends the old session a stop message with `-p ... --cloud <id>`, best effort, so it does not keep working on a branch another session takes up. A human cancelling a job gets the same message.

**What the server knows.** The runner holds a slot per started cloud job until the server says the job ended. It does not poll Anthropic. A runner stopped while cloud jobs live leaves them to their leases, since it cannot end them.

**Usage.** The loopback receiver of MIS-0242 reaches only local sessions. A cloud session's tokens are not visible to the runner, so its usage is one record per job with its duration and `reported_nothing` set, billed as the account says, until an export of its telemetry to the server is possible (a later decision). Its valued cost is therefore absent, not estimated (DEC-0112).

**Managed Agents** (DEC-0111) is kept as a second kind, `managed`, on a `metered` Anthropic account, for the day a project wants sessions that the runner can follow and stop, at API prices. It is not planned and `kind = "managed"` stays refused by name.

## Consequences

- An old machine carries twenty cloud runners at the cost of one process, and the work uses the subscription. The risks are the plan's shared rate limits and a session that falls silent, bounded by the 5-minute lease.
- A cloud job's token is in a prompt Anthropic's session can read. It is scoped to one job and expires with its lease. A project that cannot accept that does not enable the pool.
- The job prompt gains the heartbeat and finish instructions for `cloud` jobs only. The project's MCP must offer the heartbeat and finish tools (MIS-0171 and MIS-0166).
- Cloud usage has no token counts for now. Cost shows these jobs as unpriced and counts them, which keeps the dashboard honest.
- Amends DEC-0111 (the Claude in the cloud paragraph) and DEC-0103 (the `cloud` kind and how a delegated session is followed). DEC-0102's lease rules stand.
