-- One project's state (DEC-0104, DEC-0108). Snapshots and records are the model's own
-- JSON; the shape of each entity lives in minifactory-model, not here.

-- The project's one order: the last syncId handed out (DEC-0105).
CREATE TABLE sync (
    one INTEGER PRIMARY KEY CHECK (one = 1),
    last INTEGER NOT NULL
);
INSERT INTO sync (one, last) VALUES (1, 0);

-- The last number handed out per kind, by its prefix (MIS, MIL, ...).
CREATE TABLE counters (
    kind TEXT PRIMARY KEY,
    last INTEGER NOT NULL
);

-- The latest snapshot of each entity and how many records it holds.
CREATE TABLE entities (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    number INTEGER NOT NULL,
    sequence INTEGER NOT NULL,
    -- The mission whose board holds a fix item: a board reads its items by it.
    mission TEXT,
    snapshot TEXT NOT NULL
);
CREATE INDEX entities_by_kind ON entities (kind, number);
CREATE INDEX entities_by_mission ON entities (mission) WHERE mission IS NOT NULL;

-- Every record of every entity, append-only (DEC-0009).
CREATE TABLE events (
    sync_id INTEGER NOT NULL,
    id TEXT NOT NULL,
    sequence INTEGER NOT NULL,
    record TEXT NOT NULL,
    actor TEXT NOT NULL,
    token TEXT NOT NULL,
    time INTEGER NOT NULL,
    PRIMARY KEY (id, sequence)
);
CREATE INDEX events_by_sync_id ON events (sync_id);

-- Every save of a drive; its files are under blobs/drives/<DRV-ID>/<save>/.
CREATE TABLE saves (
    drive TEXT NOT NULL,
    save INTEGER NOT NULL,
    files INTEGER NOT NULL,
    bytes INTEGER NOT NULL,
    actor TEXT NOT NULL,
    token TEXT NOT NULL,
    time INTEGER NOT NULL,
    sync_id INTEGER NOT NULL,
    PRIMARY KEY (drive, save)
);
