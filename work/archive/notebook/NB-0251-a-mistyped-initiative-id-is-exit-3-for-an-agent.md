+++
id = "NB-0251"
status = "fixed"
source = "MIS-0084 review 1, note 2"
file = "crates/minifactory-cli/src/note.rs"
commit = "e3adba8"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "fixed by MIS-0094 (DEC-0053)"
+++

An agent writing at an initiative that is missing (`INI-0099`) or done, and not its mission's, gets exit 3 "not the initiative of its session's mission" rather than exit 1 naming `minifactory list initiatives` or the status, because the model's check runs before the existence check (the order milestone 2 sets). Correct by the mission; the message may send an agent who mistyped the identifier to the wrong cause.

If wanted, a later mission names the missing initiative in the exit-3 message; small.
