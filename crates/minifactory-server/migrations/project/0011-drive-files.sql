-- The files of a drive as versions (DEC-0117). A version is the `syncId` of the write that
-- made it, so versions of one file only grow; a deletion is a version with no content.
-- Content is under blobs/files/<DRV-ID>/<version>/<path>, the newest versions only.
CREATE TABLE drive_file_versions (
    drive TEXT NOT NULL,
    path TEXT NOT NULL,
    version INTEGER NOT NULL,
    deleted INTEGER NOT NULL,
    size INTEGER NOT NULL,
    PRIMARY KEY (drive, path, version)
);

-- The sessions that hold a drive: the ones a conflict is recorded for.
CREATE TABLE drive_holds (
    drive TEXT NOT NULL,
    session TEXT NOT NULL,
    PRIMARY KEY (drive, session)
);

-- A change the server could not merge: `path` kept its `version`, and the change is at
-- `copy` (none for a deletion that lost).
CREATE TABLE drive_conflicts (
    drive TEXT NOT NULL,
    sync_id INTEGER NOT NULL,
    path TEXT NOT NULL,
    copy TEXT,
    session TEXT NOT NULL,
    version INTEGER NOT NULL
);
CREATE INDEX drive_conflicts_by_drive ON drive_conflicts (drive, sync_id);

-- The answer to each batch of file changes by the batch's id, so one sent again writes
-- nothing and gets the first answer.
CREATE TABLE drive_batches (
    batch TEXT PRIMARY KEY,
    drive TEXT NOT NULL,
    session TEXT NOT NULL,
    answer TEXT NOT NULL
);
