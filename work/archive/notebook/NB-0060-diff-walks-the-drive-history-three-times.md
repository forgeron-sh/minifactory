+++
id = "NB-0060"
status = "fixed"
source = "MIS-0012 review 1, note 3"
file = "crates/minifactory-cli/src/diff.rs"
commit = "4856fad"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`diff::run` walks the content ref's history three times (`drive_history`, then once inside each `drive_save_files` call) and checks the readers rule three times. Correct, and consistent under concurrent saves since saves are only appended, but linear work repeated for a long-lived drive.

A later mission could add a store call that returns both saves from one history walk; small.

Fixed by MIS-0048 (`8ef1ccb`, valid at review 1, 2026-11-27).
