+++
id = "NB-0238"
status = "fixed"
source = "MIS-0078 review 1"
file = "crates/minifactory-cli/src/note.rs"
commit = "27f7f01"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0093"
+++

`note write alert` with no entity link fails with `ALR-4294967295 must link at least one entity`: the message shows the placeholder identifier the write validates with before allocating (MIS-0077). Reproduced with `minifactory note write alert --scope project --title t --level critical --link src/a.rs@<sha>`.

A later mission would print no id in that refusal; trivial.
