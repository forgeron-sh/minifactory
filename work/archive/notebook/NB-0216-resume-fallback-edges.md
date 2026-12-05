+++
id = "NB-0216"
status = "fixed"
source = "MIS-0067 review, candidates 3, 4, 6"
file = "crates/minifactory-cli/src/run.rs"
commit = "67cf05a"
kind = "risk"
actor = "normal use"
evidence = "replayed with a recording fake agent"
disposition = "fixed by MIS-0069 at babeda0"
+++

Three edges of the resume (DEC-0045): a fallback after a failed resume gets its own `--timeout`, so one call of `run` can last twice the timeout; after a fallback, round 2 resumes the coder's original agent session, not the fresh one that did round 1; the merge round's resume has unit tests only, no integration test.
