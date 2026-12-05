-- The factory's Settings (DEC-0074): one record per project whose changes are events,
-- append-only. The record is the fold of these rows in the model; a project with no
-- rows has the defaults.
CREATE TABLE settings_events (
    sequence INTEGER PRIMARY KEY,
    sync_id INTEGER NOT NULL,
    event TEXT NOT NULL,
    actor TEXT NOT NULL,
    token TEXT NOT NULL,
    time INTEGER NOT NULL
);
