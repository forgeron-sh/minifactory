+++
id = "TSK-0262"
type = "TSK"
title = "Recorder::has_nothing_to_save applies to every drive the session watches, not only the session's own"
status = "triage"
priority = ""
source = "NB-0262, MIS-0090 review 1, note 2"
closed_by = ""
+++

## What

`Recorder::has_nothing_to_save` applies to every drive the session watches, not only the session's own. A mission or initiative drive restored empty no longer gets an empty first save at the end of a session. A drive whose marker holds no head, whose folder is empty and whose content ref another clone moved is now skipped without a word, where before the save warned `DriveMoved`. No content is lost in either case. The report states the first effect as its ruling 4.

Nothing to do unless an empty first save is wanted back for mission drives. Then the check would be restricted to the session's own drive, a one-line condition.

## Where

- Note: `work/archive/notebook/NB-0262-recorderhasnothingtosave-applies-to-every-drive-the-session-watches.md` (kind `design`)
- File: crates/minifactory-cli/src/run.rs
- Commit: 5153826
- Actor: normal use
- Evidence: read only
- Disposition: none
