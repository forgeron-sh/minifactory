+++
id = "NB-0215"
status = "fixed"
source = "MIS-0065 review 2, N3"
file = "crates/minifactory-cli/src/view/draw_tests.rs"
commit = "9d74630"
kind = "test"
actor = "normal use"
evidence = "read the tests"
disposition = "fixed by MIS-0068 at e5e57b3 and 36af2b6"
+++

The assertion on the colour of the review mark (◎, warning) was dropped with the fixture row it sat on; nothing asserts it now. Cheap to restore on another row.
