+++
id = "NB-0083"
status = "fixed"
source = "MIS-0021 review 1, note 1, and review 2, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "c73ba4e"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Pushes to the authority are synchronous on the poll loop. With an authority that takes seconds to fail, `run` outlasts its agent by each push (`slow_authority.sh` at `c73ba4e`, push 4 s, agent of 2 s: 25 s), and a hanging agent is stopped late: push 3 s, `--timeout 2`, agent of 30 s gave `exit=124 elapsed=20s`, the deadline judged only after the heartbeat push in progress. The agent is no longer charged for recording, which was fix item 1.1, but the timeout is enforced only after the push in progress. The fixer names this too. It is the same cause as review 1, note 1 (signals forwarded late).

Push from a background thread, or bound the push with a timeout; small, in `run.rs`, and it would settle review 1, note 1.

Review 1, note 1 is merged here: while a push runs, a signal `run` caught is passed on to the agent only after the push returns, so Ctrl-C reaches the agent seconds late.

Fixed by MIS-0027 (valid at review 3, 2026-11-26).
