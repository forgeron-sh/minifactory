+++
id = "NB-0120"
status = "fixed"
source = "MIS-0032 review 2, note 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "ea0a78d"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A Ctrl-C during `merge::run` either kills one of its git commands, and the stop reads "git rev-parse refused: no output" (next `minifactory merge`, base unchanged), or it lands between commands, where only the watch sees it, and the merge completes with exit 0. Seen in review 2's stress run (`after-reviewer.txt`). Brief 1 required only "no merge started after it". DEC-0021 does not say whether a merge already under way should finish.

A human decides whether a merge under way finishes or stops; if it stops, `merge` would need the watch, and its failure would read "interrupted". Small.

Fixed by MIS-0036 (valid at review 2, 2026-11-26).
