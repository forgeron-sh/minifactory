+++
id = "NB-0228"
status = "fixed"
source = "MIS-0073 reviews 1 and 2"
file = "crates/minifactory-cli/src/live.rs"
commit = "0c59221"
kind = "defect"
actor = "normal use"
evidence = "pty replays by the reviewer"
disposition = "fixed by MIS-0115"
+++

Two leftovers of the run screen: a redraw shows `● coder running` just before a launch that is then refused, and a stop decided by the plan before any launch draws no screen at all (so no history). Also seen under load: `checks::an_interrupt_just_after_a_check_ends…` failed once and passed alone three times (close to NB-0146).

First two points fixed by MIS-0115: a phase is drawn running only once its session is recorded, and a stop decided before any launch draws the screen with the mission's history. The third point (`checks::an_interrupt_just_after_a_check_ends`) was fixed by MIS-0108 (NB-0304).
