+++
id = "NB-0340"
status = "open"
source = "MIS-0115 review 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "9a126f4"
kind = "design"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

`Screen::stop` is called from `run_one` and `step_one` only. The `orchestrate` queue's `carry` does not call it, so a stop before any launch shows no history screen and a stopped mission's screen has no blank line after it, unlike `run`.
