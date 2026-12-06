+++
id = "DEF-0264"
type = "DEF"
title = "Two init --authority started at once on one clone race in set_authority on git's config lock (could not lock…"
status = "triage"
priority = ""
source = "NB-0264, MIS-0090 review 1, note 4 (coder's candidate)"
closed_by = ""
+++

## What

Two `init --authority` started at once on one clone race in `set_authority` on git's config lock (`could not lock config file`), before any drive code. This existed before this mission. The race test of MIS-0090 records the authority beforehand to stay off it. The coder saw the failure and reported it. I did not reproduce it.

A retry of `set_authority` on a config lock conflict, or taking the store lock around it. Small.

## Where

- Note: `work/archive/notebook/NB-0264-two-init-authority-started-at-once-on-one.md` (kind `defect`)
- File: crates/minifactory-store/src/config.rs
- Commit: 661ff4d
- Actor: normal use
- Evidence: read only
- Disposition: none
