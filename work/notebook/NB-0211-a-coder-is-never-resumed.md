+++
id = "NB-0211"
status = "open"
source = "MIS-0064 review"
file = "crates/minifactory-cli/src/run.rs"
commit = "b68fd26"
kind = "gap"
actor = "normal use"
evidence = "read the code: `run` launches every session fresh; there is no mechanism to resume an agent's earlier session"
disposition = "later; needs a decision on how a vendor-neutral agent.toml expresses a resume"
+++

`work/FLOW.md` and DEC-0042 say the coder is resumed for rounds 1 and 2 and for a merge round, \"when its session can be resumed\". In practice it never can: every round starts a fresh coder, which reads the brief and the branch but not its earlier reasoning. It works (the demo merge round would too), at the cost of context.
