+++
id = "MIS-0067"
title = "The coder's earlier agent session is resumed for its later rounds when agent.toml says how (DEC-0045)"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0045", "DEC-0042", "DEC-0029", "DEC-0021", "DEC-0016"]
context = ["CLAUDE.md", "work/decisions/DEC-0045-a-coder-session-is-resumed-when-the-agent-can.md", "work/decisions/DEC-0029-*.md", "work/notebook/NB-0211-a-coder-is-never-resumed.md", "work/FLOW.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-model/src/session.rs", "docs/getting-started.md"]
touches = [
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/session/**",
  "crates/minifactory-store/src/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/tests/cli/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Build DEC-0045 (accepted). Today every session `run` launches is fresh, though FLOW.md and DEC-0042 say the coder is resumed for its later rounds (NB-0211). After this mission, each session has an agent session id offered as `{agent_session}`, and `run` resumes the coder's earlier agent session through `resume` in `agent.toml` when the decision's conditions hold, falling back once to a fresh launch.

## Milestones

1. **The agent session id.** The session record gains two optional fields: its agent session id (a random UUID v4 made by `run`) and the agent session id it resumed. Sessions stored before read back without them. `{agent_session}` is a placeholder of `command`, `resume` and `prompt`; the list of placeholders in errors and in the guide says so. Model and config tests.

2. **`resume` in agent.toml.** An optional argument list, validated like `command` (same rules, same errors naming the key). Config tests: absent, valid, invalid.

3. **When to resume.** `run` resumes, with `resume` and the earlier id, exactly when DEC-0045's conditions all hold (coder; fix round 1 or 2, merge round, or milestones under way; last coder session has an id; same host; `resume` configured), and launches fresh otherwise. Unit tests for each condition false alone.

4. **Fallback.** A resumed process that exits non-zero without moving the mission is followed by one fresh coder launch, and the session log says `resume of <id> failed, launching fresh`. Integration tests with a fake agent: a resume that works (the fake agent sees the earlier id), one that fails then the fresh launch, and a mission continued on another host (fresh).

5. **Guide.** The Claude Code configuration in `docs/getting-started.md` gains `--session-id {agent_session}` in `command` and a `resume` line with `--resume {agent_session}` in its place, with one sentence on what it gives and that the agent's sessions are local to the machine.

## Checklist

- [ ] Without `resume`, behaviour and output are unchanged: the existing run tests pass unmodified.
- [ ] No test writes large output to the test runner's real stdout or stderr.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] `report.md` in this folder, citing NB-0211.

## Scope

- Out of scope: resuming the reviewer or the fixer, carrying an agent's session to another host, any vendor-specific code.
- Review focus: the conditions of milestone 3, the fallback, and that nothing vendor-specific enters the code.
