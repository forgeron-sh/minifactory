+++
id = "NB-0154"
status = "obsolete"
source = "MIS-0045 review 1, note 3"
file = "crates/minifactory-store/tests/store/sync.rs"
commit = "65aa101"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The push case of the broken-ref test and the `run` warning test pass on the code before the mission, because gix already names the ref. They guard the behaviour, they do not prove the change. Only the `sync` case proves milestone 2.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: a test-quality remark; the tests guard behaviour and the `sync` case proves the change
