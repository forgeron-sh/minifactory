+++
id = "NB-0048"
status = "obsolete"
source = "MIS-0008-review"
file = "crates/minifactory-cli/src/drive.rs"
commit = "66cf5ba"
+++

For the human. Drive::for_mission makes only the coder and the fixer writers, so the save at review not-valid is skipped in silence when a reviewer runs it and only a human saves. DEC-0004 gives the reviewer the findings, so a decision should say whether the reviewer may write the mission drive.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: DEC-0004 (writers `coder` then `fixer`) and DEC-0005 (coder and fixer propose in `findings/`, the reviewer writes the notebook) answer it; the reviewer's findings reach the store through the verdict (DEC-0031, DEC-0032). The silent skip now has its reason in a comment (`minifactory-cli/src/drive.rs:399`) and a reader's restore is read-only (`drive.rs:513`). See below
