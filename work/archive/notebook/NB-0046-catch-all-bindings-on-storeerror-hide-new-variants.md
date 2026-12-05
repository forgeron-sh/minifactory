+++
id = "NB-0046"
status = "obsolete"
source = "MIS-0008-review"
file = "crates/minifactory-cli/src/drive.rs"
commit = "66cf5ba"
+++

The bindings other => in cli/drive.rs, mission.rs and Err(err) => Err(err) in store/drive.rs keep the letter of the no-underscore rule but a new StoreError variant falls in silently. A codebase-wide question.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: obsolete once the rule's wording covers it; see "Global decisions" below. Every remaining arm passes the error on unchanged (`minifactory-store/src/drive.rs:870, 1055`, `merge.rs:176`, `transport.rs:90, 517`) or wraps it into a store fault (`minifactory-cli/src/mission.rs:207`), which is the right answer for any new variant
