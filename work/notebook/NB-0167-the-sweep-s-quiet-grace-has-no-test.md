+++
id = "NB-0167"
status = "fixed"
source = "MIS-0053 review 1, note 2"
file = "crates/minifactory-cli/src/session.rs"
commit = "0dbbb1f"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0113"
+++

`sweep` waits up to one grace when the group is not empty and no adopted child is found, for a member that is still exiting before its children are handed over. No test reaches that branch. With the wait made zero, all 16 `children` tests and a leader-ignores-TERM attack still pass, because a zombie leader is itself found as adopted and the rescan catches the descendant. Milestone 3 describes the behaviour, but no checklist line names a test for it, so a later edit could drop it unnoticed.

A later mission could add a test where a group member outside `run`'s children holds a detached child at KILL time. Small, but hard to make deterministic.
