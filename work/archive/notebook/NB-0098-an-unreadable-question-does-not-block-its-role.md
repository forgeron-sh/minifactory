+++
id = "NB-0098"
status = "fixed"
source = "MIS-0025 review 1, note 3"
file = "crates/minifactory-cli/src/run.rs"
commit = "b521833"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`questions` and `sessions` in `run.rs` skip every entry that cannot be read (`if let Ok(Some(entry))`). An open question whose ref is corrupt or unreadable therefore does not block its role, and a session that asked it is recorded `exited` rather than `waiting`. Reaching that state needs a damaged ref, not a CLI path; the comment leaves the report to `list questions`. Same pattern as NB-0071.

A later mission could refuse the launch, or warn, when a question cannot be read; small.

Fixed by MIS-0047 (`821a2e6`, valid at review 1, 2026-11-27).
