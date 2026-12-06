+++
id = "QST-0338"
type = "QST"
title = "MIS-0114 asked to reuse merge.rs without listing it in touches, missed tests/cli/notes.rs (widened during the…"
status = "open"
priority = ""
source = "NB-0338, MIS-0114 review 1"
closed_by = ""
blocking = false
+++

## What

MIS-0114 asked to reuse `merge.rs` without listing it in touches, missed `tests/cli/notes.rs` (widened during the mission), and its DEC-0094 list of tests made false missed five files for the same behaviour (exit 2 of a malformed identifier): `coder.rs`, `review.rs`, `run.rs`, `run_missions.rs`, `notes.rs`. A `git grep` of the old exit code over `tests/cli/` would have found them.

## Where

- Note: `work/archive/notebook/NB-0338-mis-0114-touches-and-tests-made-false-missed-files.md` (kind `question`)
- File: work/missions/MIS-0114-the-command-line-says-what-it-means/mission.md
- Commit: 0b3822d
- Actor: normal use
- Evidence: read in the mission
- Disposition: none
