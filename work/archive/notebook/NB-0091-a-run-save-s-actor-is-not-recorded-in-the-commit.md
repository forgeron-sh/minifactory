+++
id = "NB-0091"
status = "fixed"
source = "MIS-0024 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The checklist line "every save is made as the session's role, shown by an end-to-end test" is held by reading `Recorder::save` (`Actor::Agent(self.role)`). No test can fail if the actor became the human: a drive's save commit does not record who saved it, and the human may save the drives the test uses. A save as another agent role would be caught, because `save_drive` refuses a role that may not save.

A later mission could record the saving actor in the drive's save commit (store), which would make the line testable. Small, but outside this mission's touches.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
