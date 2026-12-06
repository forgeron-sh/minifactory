+++
id = "NB-0131"
status = "obsolete"
source = "MIS-0037 review 1, note 1"
file = "work/missions/MIS-0037-two-writers-of-refs-heads/mission.md"
commit = "187f744"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The mission's milestone 1 says `update-ref` "would run [the `reference-transaction` hook] without the helper's isolation", and its checklist asks for a store test that fails before the change. At `243b0c7` the push's receive side already ran with `core.hooksPath=/dev/null`, so `the_base_move_runs_no_reference_transaction_hook` passes there; it fails only if the isolation is removed from `git_in` (reproduced in scratch). The checklist line cannot hold as written; the test is a guard.

A human may reword the line when the mission is closed; nothing to change in code.

Closed as obsolete by the triage of 2026-11-28 (`work/notebook/TRIAGE-2026-11-28.md`), approved by the human: wording of a closed mission's checklist; nothing in the code
