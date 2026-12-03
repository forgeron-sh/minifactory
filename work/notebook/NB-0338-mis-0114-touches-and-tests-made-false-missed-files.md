+++
id = "NB-0338"
status = "open"
source = "MIS-0114 review 1"
file = "work/missions/MIS-0114-the-command-line-says-what-it-means/mission.md"
commit = "0b3822d"
kind = "question"
actor = "normal use"
evidence = "read in the mission"
disposition = "none"
+++

MIS-0114 asked to reuse `merge.rs` without listing it in touches, missed `tests/cli/notes.rs` (widened during the mission), and its DEC-0064 list of tests made false missed five files for the same behaviour (exit 2 of a malformed identifier): `coder.rs`, `review.rs`, `run.rs`, `run_missions.rs`, `notes.rs`. A `git grep` of the old exit code over `tests/cli/` would have found them.
