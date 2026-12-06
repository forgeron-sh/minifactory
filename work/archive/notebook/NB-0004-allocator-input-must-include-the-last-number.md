+++
id = "NB-0004"
status = "fixed"
source = "MIS-0002 review"
file = "crates/minifactory-model/src/id.rs"
commit = "f8b02a1"
+++

A pure allocator that takes "the identifiers seen" is safe only if its input includes the last number handed out. Test it with the highest identifier removed, not only a low one. (Addressed by MIS-0003 milestone 1.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): the allocator now takes the counter's last value, `next(last)` (`minifactory-model/src/id.rs:133-139`), read from the counter ref (`minifactory-store/src/allocate.rs:43-64, 134`); MIS-0003
