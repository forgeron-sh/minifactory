+++
id = "NB-0224"
status = "fixed"
source = "test from scratch 2026-12-01, greet, SES-0009"
file = "crates/minifactory-cli/instructions/coder.md"
commit = "09705e6"
kind = "gap"
actor = "normal use"
evidence = "seen: MIS-0003 (Hi) and MIS-0004 (Welcome) both rewrote greet; the merge round coder kept Welcome, overriding MIS-0003, said in its log that the human should confirm, and the reviewer judged it valid; status then said nothing waits on you"
disposition = "fixed by MIS-0071 at 3a80ce4"
+++

When the two sides of a merge round cannot both stand, the coder chose between two missions the human validated, a choice of behaviour a user sees, and nothing reached the human.
