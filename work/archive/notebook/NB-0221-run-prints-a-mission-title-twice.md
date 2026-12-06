+++
id = "NB-0221"
status = "obsolete"
source = "test from scratch 2026-12-01, greet"
file = "crates/minifactory-cli/src/live.rs"
commit = "9d24088"
kind = "defect"
actor = "normal use"
evidence = "seen: `carrying MIS-0002` followed by `MIS-0002  Farewell` twice"
disposition = "obsolete: not reproduced, decided by a test in MIS-0115"
+++

When `run` carries a second mission, the live screen prints its title line twice.

Obsolete (MIS-0115): the test `two_missions_show_each_title_line_once_in_each_frame` of `tests/cli/run_screen.rs` runs `run MIS-0001 MIS-0002` on a pseudo-terminal and finds each title line once in every frame. The defect was never reproduced.
