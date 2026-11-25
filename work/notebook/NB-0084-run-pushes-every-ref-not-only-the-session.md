+++
id = "NB-0084"
status = "open"
source = "MIS-0021 review 1, note 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "dae99e1"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run` pushes with `Store::push`, which sends every ref under `refs/minifactory/` in one atomic push. A heartbeat therefore also publishes any unsynced local work, and when any other Minifactory ref has diverged from the authority, every session push is refused and warns, although the session ref alone could have moved. The coder's report names this too.

A store push for one ref, or a decision that run's push is a full push; a small store mission.
