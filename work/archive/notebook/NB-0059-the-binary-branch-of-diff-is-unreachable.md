+++
id = "NB-0059"
status = "obsolete"
source = "MIS-0012 review 1, note 2"
file = "crates/minifactory-cli/src/diff.rs"
commit = "4856fad"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The `binary <path> differs` branch of `diff` cannot be reached through the store: `drive save` refuses a non-UTF-8 file and `checked_files` refuses a save holding one (`ContentIssue::NotUtf8`). The checklist line asking for an end-to-end test of the binary listing is met only by unit tests plus an end-to-end test that the refused save never prints its bytes, under the mission's accepted risk on the content check.

If drives ever accept binary files (DEC-0004 would change), add the end-to-end test of the binary listing; one test.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: unreachable while DEC-0004 keeps drives text only (`content.rs` refuses non-UTF-8); the branch has unit tests. The note itself says nothing to do unless DEC-0004 changes
