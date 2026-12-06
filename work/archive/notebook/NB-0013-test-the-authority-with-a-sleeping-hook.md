+++
id = "NB-0013"
status = "fixed"
source = "MIS-0003 review"
file = "crates/minifactory-store/tests/store/sync.rs"
commit = "e25f871"
+++

To test the authority's own compare-and-swap, both pushes must get the same advertisement. A `pre-receive` hook that sleeps makes the race deterministic. A barrier before `git push` does not. (Addressed by MIS-0005 milestone 5.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `pre-receive` hook that sleeps 3 s (`minifactory-store/tests/store/sync.rs:502-522`); MIS-0005 milestone 5
