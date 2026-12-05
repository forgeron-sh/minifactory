+++
id = "NB-0147"
status = "obsolete"
source = "MIS-0042 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/create.rs"
commit = "7121400"
kind = "trap"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`mission_new_refuses_a_plan_without_the_three_fields_or_with_a_bad_one` passes on the stubbed code of `897a47c`, because the old plan already refused unknown keys, and was closed only by the later commits `d61e995` and `de19e08` (the accepted plan and the `list missions` check). On its own its refusals do not prove that the three keys are required. The final form does prove it, since the good plan is accepted at the head.

None needed; a trap for a reviewer who runs a test on the stub alone.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: a reviewer's trap; the final test does prove the rule
