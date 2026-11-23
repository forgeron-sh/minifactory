+++
id = "NB-0046"
status = "open"
source = "MIS-0008-review"
file = "crates/minifactory-cli/src/drive.rs"
commit = "66cf5ba"
+++

The bindings other => in cli/drive.rs, mission.rs and Err(err) => Err(err) in store/drive.rs keep the letter of the no-underscore rule but a new StoreError variant falls in silently. A codebase-wide question.
