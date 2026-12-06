+++
id = "NB-0203"
status = "obsolete"
source = "MIS-0063 review 1, candidate 2"
file = "crates/minifactory-cli/src/overview/model.rs"
commit = "62a5dda"
kind = "question"
actor = "human"
evidence = "read the code"
disposition = "obsolete: MIS-0068 made view --all count view's NEEDS YOU; DEC-0053; MIS-0115"
+++

The `waiting` count of a `view --all` line leaves out missions whose coder ended mid-way, which `view` now lists under NEEDS YOU, so the two counts can differ. The count is in the plain and JSON forms too.

Obsolete (MIS-0115, DEC-0053): MIS-0068 made `view --all` count what `view` lists under NEEDS YOU (`status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place` in `view/place_tests.rs`); no change in `view` here.
