+++
id = "NB-0310"
status = "open"
source = "MIS-0091 review 2, note 2 (fixer's report)"
file = "crates/minifactory-model/src/drive.rs"
commit = "f6959ba"
kind = "design"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`may_clean` tells a steward's drive by its data, `writers == [Role::Steward]`, and not by a typed bound. A session drive created by hand with that writer list, on a session whose mission ref is missing, becomes cleanable at any time. A future change to the steward drive's writers would silently make it uncleanable again.

Give `BoundState` a variant for a session bound to the project when `drive/tests.rs` can be touched; small.
