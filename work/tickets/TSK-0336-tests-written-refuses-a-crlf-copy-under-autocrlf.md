+++
id = "TSK-0336"
type = "TSK"
title = "With core.autocrlf=true, a committed file whose working copy has CRLF line ends differs from its blob, so…"
status = "triage"
priority = ""
source = "NB-0336, MIS-0114 review 1"
closed_by = ""
+++

## What

With `core.autocrlf=true`, a committed file whose working copy has CRLF line ends differs from its blob, so `tests-written` refuses it for good although it is committed and unchanged. A coder writing LF files never meets it; a checked-out CRLF file does.

## Where

- Note: `work/archive/notebook/NB-0336-tests-written-refuses-a-crlf-copy-under-autocrlf.md` (kind `trap`)
- File: crates/minifactory-store/src/hash.rs
- Commit: 0b3822d
- Actor: normal use
- Evidence: reproduced
- Disposition: none
