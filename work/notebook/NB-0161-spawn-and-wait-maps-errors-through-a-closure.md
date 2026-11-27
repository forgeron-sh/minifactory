+++
id = "NB-0161"
status = "open"
source = "MIS-0047 review 1, note 3"
file = "crates/minifactory-cli/src/session.rs"
commit = "83aa2a6"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The Unix `spawn_and_wait` wraps its post-spawn block in an immediately-called closure only to map its errors to `NotWaited`. The coder proposes the same. A named function returning `io::Result<Ended>` would read better and re-indent less.

A later mission could extract it (small, no behaviour change).
