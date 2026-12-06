+++
id = "RSK-0316"
type = "RSK"
title = "Two short windows of lock_hook"
status = "triage"
priority = ""
source = "NB-0316, MIS-0095 review 1, note 2"
closed_by = ""
+++

## What

Two short windows of `lock_hook`. At release, a signal that lands after `watch.pending()` is read and before the hold's `Listener` is dropped sets a flag nobody reads, while `idle` is still false, so the conditional default does not fire either: the signal is lost and the command goes on. The report says such a signal "falls to the default action as before", which is not what the code does. At the take, a signal between `acquire_to_hold_resource` and `Watch::start` still ends the process with the lock file left, as the report says. Both windows are microseconds; neither was reproduced.

Set the hold's `Listener` idle before reading `pending`, or read the flags again after unregistering; start the `Watch` before taking the marker (the hook's contract would change). Small.

## Where

- Note: `work/archive/notebook/NB-0316-two-short-windows-of-the-lock-hook.md` (kind `risk`)
- File: crates/minifactory-cli/src/session.rs
- Commit: a554c8b
- Actor: normal use
- Evidence: read only
- Disposition: none
