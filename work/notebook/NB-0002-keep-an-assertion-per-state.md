+++
id = "NB-0002"
status = "obsolete"
source = "MIS-0001 review"
file = "crates/minifactory-model/src/progress/tests.rs"
commit = "5f25735"
+++

A model type that moves data from enum variants to fields can silently drop an in-flight assertion. Keep one assertion per intermediate state when you correct tests in a code commit.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: advice for writing tests from MIS-0001, with no code defect; covered by the tests-first rule of `.claude/skills/implement-mission/SKILL.md:30`
