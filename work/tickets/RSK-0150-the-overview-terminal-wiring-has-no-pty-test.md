+++
id = "RSK-0150"
type = "RSK"
title = "view::run's mapping of Exit::Interrupt to quit, and the raw-mode wiring in overview::screen, have no test…"
status = "triage"
priority = ""
source = "NB-0150, MIS-0043 review 1"
closed_by = ""
+++

## What

`view::run`'s mapping of `Exit::Interrupt` to quit, and the raw-mode wiring in `overview::screen`, have no test through a real terminal. MIS-0041 added a pty test for `view` (rustix dev-dependency); the same harness could cover the overview's Ctrl-C confirmation and its signals.

## Where

- Note: `work/archive/notebook/NB-0150-the-overview-terminal-wiring-has-no-pty-test.md` (kind `risk`)
- File: crates/minifactory-cli/src/overview/screen.rs
- Commit: 6b015b0
- Actor: normal use
- Evidence: read only
- Disposition: none
