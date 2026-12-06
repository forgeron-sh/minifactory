+++
id = "NB-0265"
status = "open"
source = "MIS-0090 review 1, note 5 (coder's candidate)"
file = "crates/minifactory-store/src/transport.rs"
commit = "661ff4d"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Store::authority()` reads the configuration as it was when the `Store` opened. After `set_authority` in the same process, it still returns the old value. `init` works around this by passing the chosen name itself (`chosen.or_else(|| store.authority())`). The next caller that sets the authority and then reads it gets the stale value.

Either `authority()` rereads the config, or `set_authority` refreshes the snapshot. Small.
