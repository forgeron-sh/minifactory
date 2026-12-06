+++
id = "NB-0142"
status = "fixed"
source = "MIS-0040 review 1, note 1"
file = "crates/minifactory-cli/src/view/app.rs"
commit = "d15b082"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`h` is bound on every row of Queued, which includes done missions waiting for their merge. The report says the model refuses a hold it cannot make and shows the command's error, but names no test for it. Whether a done mission should be holdable at all is a human choice.

A later mission would test one hold on a done mission and either hide the key for it or keep the error; small.

Fixed by MIS-0041 (`684ff74`, valid at review 1, 2026-11-27).
