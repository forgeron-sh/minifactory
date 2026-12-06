+++
id = "NB-0214"
status = "fixed"
source = "MIS-0065 review 2, N2 and N6"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "9d74630"
kind = "defect"
actor = "normal use"
evidence = "reproduced in a pty"
disposition = "fixed by MIS-0068 at e5e57b3 and 36af2b6"
+++

Two edge cases of "each mission once": a running mission with no session and no question (an orphan), or a review mission waiting on a question, is shown under NEEDS YOU but not counted as running; a done mission with a leftover live session shows under RUNNING and DONE. The single rule should give each of them exactly one place and one count.
