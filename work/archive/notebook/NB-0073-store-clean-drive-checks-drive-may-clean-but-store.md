+++
id = "NB-0073"
status = "fixed"
source = "MIS-0018 review 1, note 1"
file = "crates/minifactory-store/src/drive.rs"
commit = "3e3b621"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`Store::clean_drive` checks `Drive::may_clean`, but `Store::append::<Drive>` is public and appends `Record::Event(DriveEvent::Cleaned { .. })` to any drive, a permanent one or one whose mission is running, without that check. Only a library caller written to bypass `clean_drive` does it; the CLI never appends a drive event. The drive's content stays, but save, restore and read then refuse it. Not blocking: a crafted caller the mission does not name.

A later mission could refuse drive events in the generic `append` and keep `Cleaned` to `clean_drive`; small.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
