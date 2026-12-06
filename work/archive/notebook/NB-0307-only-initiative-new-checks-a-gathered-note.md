+++
id = "NB-0307"
status = "open"
source = "MIS-0091 review 1, note 3"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "e2a7104"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

That a gathered note is live and gathered by no other draft or active initiative is checked only by `initiative new` (`gatherable`). `Initiative::validate` checks only the kinds and the repeats. A store caller that appends an initiative directly can gather a fixed note, or one already gathered. This is where the mission puts the check (DEC-0010 keeps initiative gates in the CLI), so it is recorded only.

If the store should hold the rule, a store-level check under the lock; medium.
