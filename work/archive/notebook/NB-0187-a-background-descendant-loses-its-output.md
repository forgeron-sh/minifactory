+++
id = "NB-0187"
status = "open"
source = "MIS-0059 review 1, candidate 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "79136b9"
kind = "risk"
actor = "agent"
evidence = "reproduced"
disposition = "none"
+++

Since `run` pipes the agent's output, a background descendant left by an agent that exits normally delays `run` by 2 s, then its output is lost (not forwarded, not logged) and it gets EPIPE or SIGPIPE once `run` exits. Before the pipes, its output reached the terminal.
