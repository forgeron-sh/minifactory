+++
id = "NB-0331"
status = "open"
source = "MIS-0092 review 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "726c6b4"
kind = "question"
actor = "normal use"
evidence = "read in the history"
disposition = "none"
+++

Commit `cff0784` (`wip`) declares `mod steward;` with no file behind it, so it does not compile and would stop a `git bisect`; the report said it compiled. Tests-first still holds. Whether a coder may leave a commit that does not build is not written in `implement-mission`.
