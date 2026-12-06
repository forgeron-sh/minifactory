+++
id = "NB-0014"
status = "fixed"
source = "MIS-0003 reviews 2 and 3"
file = "crates/minifactory-store/src/stored.rs"
commit = "bae6fb9"
+++

A gate written as a method of a public trait is only as strong as the trait is closed. A rule the store must enforce cannot live in an unsealed trait the caller can implement: seal it with a private supertrait (a public trait in a private module), which gives E0277 to an implementor outside the crate and E0603 to one that tries to name the module. (Addressed by the second round of fix of MIS-0003.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `Stored` sealed (`minifactory-store/src/stored.rs:110-121`), `compile_fail` doc test at `stored.rs:30`; MIS-0003 fix round 2
