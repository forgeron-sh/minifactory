+++
id = "TSK-0265"
type = "TSK"
title = "Store::authority() reads the configuration as it was when the Store opened"
status = "triage"
priority = ""
source = "NB-0265, MIS-0090 review 1, note 5 (coder's candidate)"
closed_by = ""
+++

## What

`Store::authority()` reads the configuration as it was when the `Store` opened. After `set_authority` in the same process, it still returns the old value. `init` works around this by passing the chosen name itself (`chosen.or_else(|| store.authority())`). The next caller that sets the authority and then reads it gets the stale value.

Either `authority()` rereads the config, or `set_authority` refreshes the snapshot. Small.

## Where

- Note: `work/archive/notebook/NB-0265-storeauthority-reads-the-configuration-as-it-was-when.md` (kind `trap`)
- File: crates/minifactory-store/src/transport.rs
- Commit: 661ff4d
- Actor: normal use
- Evidence: read only
- Disposition: none
