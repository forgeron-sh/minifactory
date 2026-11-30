+++
id = "NB-0207"
status = "open"
source = "MIS-0060 review 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "a73dcc6"
kind = "risk"
actor = "normal use"
evidence = "read the code"
disposition = "none"
+++

The end-of-session push sends the session ref and the log ref atomically, so a log ref diverged at the authority (the same session id written in two clones) would stop the session ref too. Not reachable by normal use, since identifiers are allocated through the authority.
