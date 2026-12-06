+++
id = "NB-0076"
status = "fixed"
source = "MIS-0018 review 1, note 4 (coder's report)"
file = "crates/minifactory-store/src/stored.rs"
commit = "3e3b621"
kind = "trap"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`Stored for Drive` takes the definition as the first snapshot, and `Drive` now carries `cleaned`. A `Record::Created` whose drive has `cleaned` set creates a drive that is cleaned already, without a `Cleaned` event in its history. Every creation path builds drives with `Drive::new`, so none does today.

A later mission could refuse a creation record with `cleaned` set; small.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
