+++
id = "RSK-0261"
type = "RSK"
title = "Store::project_drive walks list::<DriveId>(), which leaves out a drive ref whose commit holds no readable…"
status = "triage"
priority = ""
source = "NB-0261, MIS-0090 review 1, note 1"
closed_by = ""
+++

## What

`Store::project_drive` walks `list::<DriveId>()`, which leaves out a drive ref whose commit holds no readable state, because `list` treats that ref as a stray. The commit message of f391af2 says so. A damaged project drive is therefore skipped, not reported as an error, and `init` creates a second project drive beside it. Only a ref written by hand, or corrupted, produces this.

A later mission could make `project_drive` fail on any drive ref it cannot read, listed or not. A few lines and one test.

## Where

- Note: `work/archive/notebook/NB-0261-storeprojectdrive-walks-listdriveid-which-leaves-out-a-drive.md` (kind `risk`)
- File: crates/minifactory-store/src/drive.rs
- Commit: f391af2
- Actor: crafted
- Evidence: read only
- Disposition: none
