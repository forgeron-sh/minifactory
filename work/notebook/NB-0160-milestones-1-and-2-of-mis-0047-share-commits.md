+++
id = "NB-0160"
status = "obsolete"
source = "MIS-0047 review 1, note 2"
file = "crates/minifactory-cli/src/checks.rs"
commit = "83aa2a6"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The tests of milestones 1 and 2 are not cleanly ordered: `83aa2a6`, the code commit of milestone 1, already reshapes `Verdict::Interrupted` and carries the milestone 2 unit tests; the binary test of milestone 2 (`83a7ba8`) and its code (`6d9d801`) follow. The coder says hunks of both milestones share three files. Each commit compiles, and the milestone 2 unit tests did fail at the code commit as the report says. Process only; nothing in the result is false.

If it recurs, the mission would put the shared type change in its own first milestone.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: a process remark about a closed mission; covered by `write-milestone/SKILL.md:25`
