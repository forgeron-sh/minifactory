+++
id = "NB-0068"
status = "fixed"
source = "MIS-0017 review 1, note 2"
file = "crates/minifactory-cli/src/agents.rs"
commit = "8c9a2ef"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

A decision title holding a line break, given by a human or agent through `decision propose --title $'Two\nlines'` and accepted, is written as `## DEC-0003: Two` followed by a line `lines`, so the second line of the title reads as the start of the body in `AGENTS.md`. The model accepts such a title (pre-existing, `minifactory-model`); `digest` copies it as the mission says. The file stays stable and `--check` passes, so no line of MIS-0017 is false.

A later mission refuses control characters in titles in the model, or `digest` folds them; a few lines either way.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
