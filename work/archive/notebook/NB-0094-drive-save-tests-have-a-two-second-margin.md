+++
id = "NB-0094"
status = "fixed"
source = "MIS-0024 review 1, note 4"
file = "crates/minifactory-cli/tests/cli/run_sessions.rs"
commit = "33273fd"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_file_left_unchanged_for_five_seconds_is_saved_while_the_agent_runs` and `with_an_authority_the_drive_saves_reach_it` give the save 9 s. The save is due between 5 and 7 s after the write (2 s scan, 5 s quiet), plus the save and the push, so the margin is about 2 s. On a loaded machine they may fail. They passed in 5 of 5 runs here.

If they flake, wait for the content ref with a deadline in the fake agent instead of a fixed sleep.

Fixed by MIS-0047 (`821a2e6`, valid at review 1, 2026-11-27).
