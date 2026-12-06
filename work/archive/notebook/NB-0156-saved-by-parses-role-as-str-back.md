+++
id = "NB-0156"
status = "obsolete"
source = "MIS-0044 review 1"
file = "crates/minifactory-store/src/drive.rs"
commit = "0a43c7e"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`saved_by` parses `Role::as_str` back with `str::parse`. The two round-trip for the existing roles, as tested, but a role added later whose `as_str` is not accepted by `FromStr` would read `None`. A test over `Role::ALL` would keep them in step.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: `FromStr for Role` is defined as the inverse of `as_str` over `Role::ALL` (`minifactory-model/src/role.rs:78-87`), so the two cannot drift
