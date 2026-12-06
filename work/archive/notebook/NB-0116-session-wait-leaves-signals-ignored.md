+++
id = "NB-0116"
status = "fixed"
source = "MIS-0032 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "35f8734"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`spawn_and_wait` unregisters its signal-hook actions on return, and signal-hook does not restore the default action: every caller that calls it once ignores INT, TERM and HUP for the rest of its life. `run` exits right after, so it hardly matters there; `orchestrate` lives on and swallowed a Ctrl-C (review 1, finding 1). Any future long-lived caller (the queue) inherits the trap.

A later mission could restore the previous disposition (`signal_hook::low_level::emulate_default_handler` or a sigaction save and restore) in `session.rs`. Small.

Fixed by MIS-0036 (valid at review 2, 2026-11-26).
