+++
id = "NB-0204"
status = "fixed"
source = "MIS-0063 review 1, candidate 3"
file = "crates/minifactory-cli/src/view/app.rs"
commit = "62a5dda"
kind = "defect"
actor = "human"
evidence = "reproduced"
disposition = "fixed by MIS-0065 at 9d74630"
+++

When NEEDS YOU is empty, `view` opens with nothing selected and an empty right panel (`Selection::first` is the Waiting section); it should select the first row of the first section that has one.
