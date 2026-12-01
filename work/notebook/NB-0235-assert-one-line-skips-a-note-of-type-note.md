+++
id = "NB-0235"
status = "open"
source = "MIS-0077 review 1, note 5 (from the coder's report)"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "9703963"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`assert_one_line` skips lines starting with `note `, taken as hint lines; the output of `note write note` and of any move on a note of type `note` starts with `note NTE-...`, so `step_as` on those commands fails. The coder worked around it in three steps of `tests/cli/notes.rs`. MIS-0078, which reads notes, will meet it again.

Matching the hint prefix more strictly (for example `note: `) in `common.rs`, checking the other callers; small.
