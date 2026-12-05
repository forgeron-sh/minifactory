+++
id = "NB-0118"
status = "fixed"
source = "MIS-0032 review 1, note 3"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "35f8734"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

An interrupt that kills `minifactory run` before it records a session stops `orchestrate` with "minifactory run launched no reviewer session (exit code 130)" and `run ... --dry-run` as next, not "interrupted": the flag `spawn_and_wait` caught was lost (NB-0100). Seen at delay 0.050 in review 1's sweep. A stop, so the run is safe; the reason misleads.

Likely gone with fix brief 1, item 1.1 (orchestrate's own flags); otherwise treat exit codes 129, 130, 143 of `run` like an interrupt. Small.

Fixed by MIS-0032 fix round 2, item 2.1: an error in a launch after a signal is the stop "interrupted".
