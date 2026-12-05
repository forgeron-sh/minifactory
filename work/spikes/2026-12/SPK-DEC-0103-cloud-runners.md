# SPK-DEC-0103: can a program start a Claude Code cloud session the project may rely on

Spike of MIS-0172, read on 2026-12-05 against the public documentation of that day and Claude Code 2.1.337.

## The question

DEC-0103 lets a machine run a `cloud` pool whose runners start a session in Anthropic's cloud instead of on the machine. For each job the runner must:

1. start the session on the job's repository and branch, with a prompt;
2. give it the job's token alone (DEC-0104: a job token cannot pass a gate), never the machine's runner token and never a human's credentials;
3. follow its state, so the runner can renew the job's lease while the session lives;
4. stop it, and return the job when the session ends or can no longer be reached.

Every one of the four must be possible from a program, through a surface Anthropic documents and supports. A surface that does three of them is not enough: a lease that cannot be tied to the session's life is either renewed blindly or lost.

## What exists

### 1. `claude --cloud` from the CLI

Source: [Use Claude Code in the cloud](https://code.claude.com/docs/en/claude-code-on-the-web), section "Move tasks between terminal and cloud".

- Start: `claude --cloud "<task>"` creates a cloud session on the current directory's GitHub remote at the current branch. Several calls run in parallel.
- Send: `claude -p "<message>" --cloud <session-id> --output-format json` queues a message into a running session and prints `{ok, session_id, url}`.
- Follow: nothing. The CLI can pull a session into a terminal (`--teleport`), which copies it and is interactive, but it cannot read a session's state or its end.
- Stop: nothing. Archive and delete are in the web UI only.
- Credentials: a claude.ai sign-in (`claude auth login`), that is the human's own account. API keys and Console sign-ins are refused. The session gets the environment's variables, set in the web UI per environment, not per session.
- Limits: plans Pro, Max, Ultra, Team and Enterprise with cloud sessions allowed; usage shared with all of the account's Claude use; GitHub only for clone and push.

It starts and steers, but cannot follow or stop, and it starts with the human's account.

### 2. Cloud scheduled tasks (formerly routines) and their API trigger

Sources: [Automate work with scheduled tasks](https://code.claude.com/docs/en/routines), [Trigger a routine through the API](https://platform.claude.com/docs/en/api/claude-code/routines-fire).

- Start: `POST https://api.anthropic.com/v1/claude_code/routines/{trig_id}/fire` with a per-routine bearer token (`sk-ant-oat01-...`) and an optional `text` of up to 65,536 characters, returns `{claude_code_session_id, claude_code_session_url}`. The repository, environment, model and prompt are fixed by the routine; only `text` changes per fire.
- Follow, stop: none. The token is "scoped to a single routine ... no read access". The API is marked experimental.
- Credentials: the routine token is made in the web UI only, "There is no public API for token management". It is not the human's account credential, but it is not the job's token either: the job token could only reach the session inside `text`, that is in the transcript.
- Limits: 30 fires per hour per routine, 100 API fires per hour per account, no idempotency key (a retry starts a second session), research preview.

It starts with a narrow token, but cannot follow or stop, cannot choose the branch per job, and has no place for a per-job secret.

### 3. Self-hosted environments for cloud sessions

Source: [Self-hosted environments](https://code.claude.com/docs/en/self-hosted-environments).

- Cloud sessions run on runners an organization hosts; the control plane stays Anthropic's. Sessions are started from the same surfaces, plus `claude --environment <ccpool_id>`.
- Public beta, Team and Enterprise only, off by default, turned on by an Owner.
- It moves where a session runs, not how a program follows it: starting still needs a claude.ai sign-in, and the lease, heartbeat and requeue of the documentation are the runner's with Anthropic's queue, not ours.

It answers a different question (where sessions execute) and is out of reach on a personal plan.

### 4. Claude Managed Agents (Claude API)

Sources: [overview](https://platform.claude.com/docs/en/managed-agents/overview), [Start a session](https://platform.claude.com/docs/en/managed-agents/sessions), [Accessing GitHub](https://platform.claude.com/docs/en/managed-agents/github), [Authenticate with vaults](https://platform.claude.com/docs/en/managed-agents/vaults), [Reference](https://platform.claude.com/docs/en/managed-agents/reference).

- Start: `POST /v1/sessions` with an agent (model, system prompt, tools, MCP servers, skills), an environment (an Anthropic cloud sandbox), `resources` holding a `github_repository` with `url`, `checkout` (a branch or a commit) and an `authorization_token` for clone and push, and `initial_events` holding the prompt. One call creates the session already running. An optional `budget` caps its list cost.
- Job token: a vault per session (`vault_ids`) holds either a `static_bearer` credential keyed by an MCP server URL, injected when the agent calls that server, or an `environment_variable` credential that the sandbox sees only as a placeholder, replaced by the real value at egress. "The agent never sees the secret value." The job token can reach the project's MCP endpoint (MIS-0171, `/p/<slug>/mcp`) this way and never enter the transcript.
- Follow: `GET /v1/sessions/{id}`, the event stream `GET /v1/sessions/{id}/events/stream` (SSE) and the event list, plus webhooks. Status events: `session.status_running`, `session.status_idle` with a `stop_reason`, `session.status_rescheduled`, `session.status_terminated`, and `session.usage` with tokens and list cost.
- Stop: a `user.interrupt` event, then archive or delete the session.
- Credentials: a Claude API key of a Console workspace. Not the human's claude.ai account; the machine holds it in the system's credential store like any other secret (DEC-0103).
- Limits and cost: beta (`managed-agents-2026-04-01`); 300 create and 1,200 read requests per minute per organization, plus the API's spend limits. [Pricing](https://platform.claude.com/docs/en/about-claude/pricing#claude-managed-agents-pricing): tokens at the model's API rates, plus $0.08 per session-hour, metered only while the session is `running`; its worked example puts a one-hour Opus 5.5 session at $0.43 to $0.58. It is billed to the API account, not to the Claude subscription, though Max, Ultra and Team plans include monthly API credits. Not eligible for zero data retention.
- What it is not: Claude Code. The harness is Anthropic's agent harness with its own tools (bash, file operations, web, MCP); it loads skills from the repository's `.claude/skills`, and the branding rules forbid presenting it as Claude Code.

It does all four steps from a program, but it is a different product from the one DEC-0103 names.

### Not counted

- Claude Code in GitHub Actions ([docs](https://code.claude.com/docs/en/github-actions)) runs on GitHub's runners, which a `container`-like pool would describe better than `cloud`.
- The Agent SDK and `claude -p` run where the program runs: that is a `local` runner.
- A public session API for claude.ai sessions was asked for in [anthropics/claude-code#76437](https://github.com/anthropics/claude-code/issues/76437) and closed as not planned on 2026-09-19 with no answer from Anthropic.

## What was tried

Nothing end to end. The mission allows the spike to use only credentials the human gives for it, and none was given: no Claude API key for Managed Agents and no routine token. The container this spike ran in has the `claude` CLI 2.1.337, whose `--help` lists `--cloud [description|session_id|url]` and `--environment <environment_id>` as the documentation says; starting a session with it would have used the human's own claude.ai account, which the mission rules out. There are therefore no measured timings; the numbers above are the documentation's.

The one worth trying end to end is Managed Agents: create an agent and an environment once, then per job one `POST /v1/sessions` on a throwaway repository with a branch, a prompt and a vault holding a fake job token as `static_bearer`; read the stream until `session.status_idle`; send `user.interrupt` to a second session and archive it. Measure the time from the create call to the first `session.status_running`, the time to the first tool call, and the cost reported by `session.usage`. It needs an API key with a small spend limit.

## Verdict

**No-go for `cloud` as DEC-0103 words it, a Claude Code session in Anthropic's cloud.** No supported surface lets a program follow or stop such a session: `claude --cloud` starts and steers with the human's claude.ai account, the routine API starts with a start-only token and no per-job branch or secret, and the request for a session API that would close the gap was closed as not planned, for inactivity, with no answer from Anthropic. A runner built on them would renew leases blindly and could not return a job when its session dies, which DEC-0103 requires.

**A conditional go for Managed Agents as the backend of a `cloud` pool,** under a new decision, since it changes what DEC-0103 assumed: the tool is Anthropic's agent harness rather than Claude Code, it bills an API account rather than the subscription, and it is in beta. It meets each of the four steps, and its vault gives the job token a better home than any Claude Code surface does: the session reaches the project's MCP endpoint with it and never sees it.

So MIS-0173 delivers the refusal: `machine.toml` refuses `kind = "cloud"` by name, with a message that names this report. If the human accepts a decision for Managed Agents, a later slice builds that pool, with `tool = "claude-agent"` rather than `claude-code`, after the end-to-end run above.
