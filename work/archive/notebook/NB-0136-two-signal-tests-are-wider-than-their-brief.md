+++
id = "NB-0136"
status = "fixed"
source = "MIS-0036 review 2, items 1.2 and 1.3"
file = "crates/minifactory-cli/tests/cli/orchestrate_queue.rs"
commit = "0d6c92d"
kind = "test"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Two tests are a little wider than fix brief 1's wording. The queue test, when MIS-0001 is held, accepts either form of MIS-0001's line with either form of MIS-0002's line. So it also accepts plain `held (…)` with `MIS-0002  not reached (interrupted)`, which was never observed (0 of 270). The `checks` test lets the signal land in the second check, a `sleep 5`, and asserts that the third never runs, where the brief said the second does not start. Neither lets a step start after the signal is seen.

Pair the lines in the queue test: a few lines.

Fixed by MIS-0039 (valid at review 1, 2026-11-26).
