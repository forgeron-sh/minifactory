+++
id = "NB-0186"
status = "open"
source = "demo with real agents, 2026-11-30"
file = "crates/minifactory-model/src/flow.rs"
commit = "1638a04"
kind = "question"
actor = "human"
evidence = "read the code"
disposition = "none"
+++

`mission resolve <MIS> abandoned` is accepted only from `problem`. A human who wants to drop a `running`, `ready` or `held` mission has no command: hold then release returns it to where it was. In the demo the stuck MIS-0001 could only be left as it was. Whether a human may abandon a mission in any open state is a decision to take.
