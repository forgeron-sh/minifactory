+++
id = "NB-0119"
status = "fixed"
source = "MIS-0032 review 1, note 4"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "35f8734"
kind = "risk"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`orchestrate` passes no `--lane` to `run`, so a prompt template that uses `{lane}` stops the run at the first launch (the coder's own candidate). Also, an INT sent to the orchestrator's pid alone (`kill -INT <pid>`, not Ctrl-C) during a session is not forwarded to the session: the session runs to its end, then the run stops. DEC-0021 speaks of the terminal's interrupt, which reaches the whole group.

Read the lane from the mission when the model holds it; forward a pid-only INT as `run` forwards TERM. Small each.

The signal part is fixed by MIS-0036 (8edca45); the lane part stays open.

Fixed by MIS-0042 (`7121400`, valid at review 1, 2026-11-27) for the lane: `orchestrate` carries the mission's lane through `run` (DEC-0029). The pid and INT part was fixed by MIS-0036.
