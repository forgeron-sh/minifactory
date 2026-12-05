+++
id = "NB-0096"
status = "fixed"
source = "MIS-0025 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "b521833"
kind = "defect"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`answers` looks only at the role's latest session on the mission. When a launch after a waiting session fails (a typo in `agent.toml`'s command), that failed launch is recorded `exited 1` (NB-0085) and becomes the latest session, so the next agent that actually runs gets no `MINIFACTORY_ANSWERS`, and no agent is ever told the answers. Reproduced through the binary: SES-0002 `Exited { code: 1 }`, SES-0003's environment has no `MINIFACTORY_ANSWERS`. This follows milestone 3 as written; the checklist line "the next agent gets `MINIFACTORY_ANSWERS`", read literally, is false for this input. The same holds for a role whose waiting session is followed by a session that timed out or was interrupted before the agent read anything.

A later mission could skip sessions that ended by a launch failure when looking for the previous one, or record a launch failure as its own ending (NB-0085); small.

Fixed by MIS-0028 (valid at review 1, 2026-11-26), commit 62cd884.
