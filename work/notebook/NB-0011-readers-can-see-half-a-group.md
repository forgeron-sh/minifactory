+++
id = "NB-0011"
status = "fixed"
source = "MIS-0003 review"
file = "crates/minifactory-store/src/write.rs"
commit = "e25f871"
+++

A ref transaction on the files backend is all-or-none for writers, but readers that take no lock, `git push` included, can see half of it between renames. Atomic local write plus atomic push is not atomic end to end without a lock around both. (Addressed by MIS-0005 milestone 1.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): store-wide lock around group writes and push reads (`minifactory-store/src/lock.rs:1-4`, `transport.rs:566-570`); MIS-0005 milestone 1
