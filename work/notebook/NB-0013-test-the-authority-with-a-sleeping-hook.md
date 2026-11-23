+++
id = "NB-0013"
status = "open"
source = "MIS-0003 review"
file = "crates/minifactory-store/tests/store/sync.rs"
commit = "e25f871"
+++

To test the authority's own compare-and-swap, both pushes must get the same advertisement. A `pre-receive` hook that sleeps makes the race deterministic. A barrier before `git push` does not. (Addressed by MIS-0005 milestone 5.)
