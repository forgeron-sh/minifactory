+++
id = "NB-0156"
status = "open"
source = "MIS-0044 review 1"
file = "crates/minifactory-store/src/drive.rs"
commit = "0a43c7e"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`saved_by` parses `Role::as_str` back with `str::parse`. The two round-trip for the existing roles, as tested, but a role added later whose `as_str` is not accepted by `FromStr` would read `None`. A test over `Role::ALL` would keep them in step.
