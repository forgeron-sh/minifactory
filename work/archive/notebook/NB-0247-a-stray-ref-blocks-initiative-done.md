+++
id = "NB-0247"
status = "fixed"
source = "MIS-0083 review 1, note 1"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "94c4f88"
kind = "design"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "fixed by MIS-0094"
+++

`initiative done` refuses on any stray `list` reports in the missions folder, not only on a mission ref that fails to read: a misnamed ref (`refs/minifactory/missions/junk`) or a ref of another kind blocks every initiative's `done` until it is removed. Reproduced: exit 1, `refs/minifactory/missions/junk cannot be read, and may be a mission of INI-0001 that is under way`. The coder chose it as the safe answer; it is not a block, since the mission asks for refusal when the check cannot be made.

A later mission could refuse only on strays whose name parses as a mission identifier; a few lines in `under_way`.
