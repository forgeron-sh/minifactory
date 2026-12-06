+++
id = "NB-0321"
status = "open"
source = "MIS-0109 review 1, note 2"
file = "crates/minifactory-cli/src/view.rs"
commit = "98c423b"
kind = "trap"
actor = "maintainer"
evidence = "read"
disposition = "none"
+++

`end_if_gone` calls `process::exit(129)` from inside the screen scope when the terminal is gone, so the scope's destructors do not run on a hang-up. It is intended (restoring a dead terminal turns the exit into code 1, and ratatui's drop panics on it) and commented. Any cleanup added to the scope later is skipped on this path; such cleanup must also run before the exit in `end_if_gone`.
