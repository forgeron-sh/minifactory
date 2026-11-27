+++
id = "NB-0145"
status = "open"
source = "MIS-0042 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/run.rs"
commit = "7121400"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_prompt_naming_the_lane_needs_the_lane` now proves that the mission's lane fills `{lane}`, and the case of its name (no lane at all) is proved by the unit test `a_mission_without_a_lane_takes_the_flag_or_refuses_naming_the_fix`. The name no longer says what the binary test checks.

A later mission renames it, a line.
