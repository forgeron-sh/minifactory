+++
id = "NB-0066"
status = "open"
source = "MIS-0016 review 1, note 2 (coder's candidate)"
file = "crates/minifactory-cli/src/main.rs"
commit = "c373925"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run`'s warning about a planted `.minifactory/agent.toml` is an `Output` warning, which `main.rs` prints after the command returns, so for a launch the human sees it only after the session ends, possibly hours later. A dry run shows it at once. The mission asks for one warning line, not for its timing.

A later mission could print configuration warnings before the spawn; small, but it touches `main.rs` or the `Output` flow.
