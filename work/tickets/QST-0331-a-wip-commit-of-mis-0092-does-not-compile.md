+++
id = "QST-0331"
type = "QST"
title = "Commit cff0784 (wip) declares mod steward; with no file behind it, so it does not compile and would stop a…"
status = "open"
priority = ""
source = "NB-0331, MIS-0092 review 1"
closed_by = ""
blocking = false
+++

## What

Commit `cff0784` (`wip`) declares `mod steward;` with no file behind it, so it does not compile and would stop a `git bisect`; the report said it compiled. Tests-first still holds. Whether a coder may leave a commit that does not build is not written in `implement-mission`.

## Where

- Note: `work/archive/notebook/NB-0331-a-wip-commit-of-mis-0092-does-not-compile.md` (kind `question`)
- File: crates/minifactory-cli/src/orchestrate.rs
- Commit: 726c6b4
- Actor: normal use
- Evidence: read in the history
- Disposition: none
