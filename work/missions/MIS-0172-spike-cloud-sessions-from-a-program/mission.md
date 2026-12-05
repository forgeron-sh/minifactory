+++
id = "MIS-0172"
title = "Spike: can a program start a Claude Code cloud session the project may rely on, with go or no-go"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0105", "DEC-0103", "DEC-0104", "DEC-0010", "DEC-0092"]
context = [
  "CLAUDE.md",
  "work/plan.md",
  "work/decisions/DEC-0103-a-machine-declares-its-projects-their-priority-and-its-runners.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0010-human-gates-have-one-actor.md",
]
touches = [
  "work/spikes/2026-12/**",
  "work/missions/MIS-0172-spike-cloud-sessions-from-a-program/**",
]
drives = []
+++

## Objective

This mission delivers the spike and its report only. It is one slice of the feature below, first written as one mission, MIS-0153, and cut on 2026-12-05 into slices of a few hours each. It needs nothing beyond `main` merged first.

The feature as a whole, of which this slice does only its own milestones:

> After MIS-0152 the server is reached by the CLI and by local runners. After this mission it also serves MCP at each project's `/mcp`, that is `/p/<slug>/mcp` (DEC-0104, DEC-0105): one tool per query and command of the protocol, plus one to queue a factory agent's job (DEC-0092), each judged with the caller's bearer token like any other request, so Claude can read a project, pass a gate with a human token, and launch work. Then a spike answers what DEC-0103 left open: whether a Claude Code session in Anthropic's cloud can be started and followed from a program in a way the project may rely on. On go, `machine.toml` accepts `kind = "cloud"`: the machine starts remote sessions with the job token alone, follows them, renews their leases, and returns the job when they end or vanish.

## Scope

**Out of scope.**
- The MCP endpoint: MIS-0171.
- The `cloud` pool kind: MIS-0173.
- `container` pools.
- Any agent tool other than Claude Code for the `cloud` kind.
- A website.

**Accepted risks.**
- If the spike finds no supported way to start and follow a cloud session from a program, the `cloud` kind is not built and the mission delivers the MCP endpoint and the spike report. This is a stated outcome, not a failure.

## Milestones

1. **Spike: starting a cloud session from a program.** Find the supported ways, current at the time of the mission, to start a Claude Code session in Anthropic's cloud from a program, give it a repository, a prompt and environment variables, follow its state, and stop it. Try the most promising end to end on a throwaway repository. Write `work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md`: what exists with links, what was tried, timings, limits, cost, and go or no-go.

## Checklist

- [ ] The spike report exists, names each way it found with its source link, gives the timings of the one tried end to end, and ends with go or no-go and its reason, shown by the file.
- [ ] The spike changes no code: the diff holds only the report, this mission and its `report.md`, shown by `git diff --stat origin/main`.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0153; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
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

## Refreshed on 2026-12-05

Set `ready` against `main` at 376379ba. This slice writes the spike and nothing else: the MCP endpoint is MIS-0171 and the `cloud` pool kind MIS-0173, so the code touches, the `rmcp` note and the test made false belong to them: those two notes above are void for this slice. `touches` keeps only the spike's folder and this mission's. DEC-0105 stays in `decided`, since the `cloud` pool will speak that protocol, but leaves `context`, since the spike does not touch it; DEC-0104 joins `context`, for the job token a delegated session carries.
