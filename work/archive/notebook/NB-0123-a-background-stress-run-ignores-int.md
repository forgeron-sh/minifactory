+++
id = "NB-0123"
status = "obsolete"
source = "MIS-0032 review 3, note 2"
file = "crates/minifactory-cli/tests/cli/orchestrate.rs"
commit = "c1d10f1"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A stress script started with `&` from a non-interactive shell runs its children with INT ignored, so the watch skips INT and the interrupt tests fail for the wrong reason (the fixer's candidate). A driver that resets INT, TERM and HUP to default before exec avoids it (`notes/reviews/round-3/drive.py`).

Nothing to fix in the code; worth a line in the reviewer's method if stress runs become routine.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: a reviewer's shell trap from MIS-0032, nothing in the code
