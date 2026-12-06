+++
id = "TSK-0308"
type = "TSK"
title = "launch_session and Attempt carry the mission-only steps behind Option checks"
status = "triage"
priority = ""
source = "NB-0308, MIS-0091 review 1, note 4 (coder's report)"
closed_by = ""
+++

## What

`launch_session` and `Attempt` carry the mission-only steps behind `Option` checks: `id`, `read`, the restore in `Recorder::start`, and the resume fallback. A future mission-only step added without its check would run for the steward or be skipped silently. A `Bound` enum (mission with its board, or project) would make the compiler ask.

Refactor `Attempt` and `Recorder::start` around one enum; medium.

## Where

- Note: `work/archive/notebook/NB-0308-launch-session-carries-mission-steps-behind-options.md` (kind `design`)
- File: crates/minifactory-cli/src/run.rs
- Commit: e2a7104
- Actor: normal use
- Evidence: read only
- Disposition: none
