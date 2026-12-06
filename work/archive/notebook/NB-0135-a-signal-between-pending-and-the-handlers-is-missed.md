+++
id = "NB-0135"
status = "fixed"
source = "MIS-0036 review 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "0d6c92d"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run` reads `watch.pending()` for the `Relay`, then `spawn_and_wait_with` registers its own flags. A signal that lands between the two sets only the watch's flag, which nobody reads again: the agent is launched and the session does not end `interrupted`. The window is a few instructions wide. The coder's candidate also stands: the creation-to-spawn path (`watch.raised()` before the spawn) has no deterministic test.

`spawn_and_wait_with` could take the watch, or re-read it after its handlers are set and before the fork: small, in `run.rs` and `session.rs`.

Fixed by MIS-0039 (valid at review 1, 2026-11-26).
