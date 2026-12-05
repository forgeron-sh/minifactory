+++
id = "NB-0308"
status = "open"
source = "MIS-0091 review 1, note 4 (coder's report)"
file = "crates/minifactory-cli/src/run.rs"
commit = "e2a7104"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`launch_session` and `Attempt` carry the mission-only steps behind `Option` checks: `id`, `read`, the restore in `Recorder::start`, and the resume fallback. A future mission-only step added without its check would run for the steward or be skipped silently. A `Bound` enum (mission with its board, or project) would make the compiler ask.

Refactor `Attempt` and `Recorder::start` around one enum; medium.
