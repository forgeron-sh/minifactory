-- The queue (DEC-0102): one job is one session the flow calls for, created in the same
-- transaction as the write that called for it.
CREATE TABLE jobs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    mission TEXT NOT NULL,
    role TEXT NOT NULL,
    -- The job's `Needs` as JSON, fixed when it is created: a later change of Settings does
    -- not move a job already queued or leased.
    needs TEXT NOT NULL,
    priority INTEGER NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('queued', 'leased', 'done', 'failed', 'cancelled')),
    created INTEGER NOT NULL,
    runner TEXT,
    session TEXT,
    claimed INTEGER,
    lease_expires INTEGER,
    input_tokens INTEGER NOT NULL DEFAULT 0,
    output_tokens INTEGER NOT NULL DEFAULT 0,
    minutes INTEGER NOT NULL DEFAULT 0,
    cost_micros INTEGER NOT NULL DEFAULT 0,
    -- What earlier claims of this job spent, kept when a lost lease puts it back.
    cost_before INTEGER NOT NULL DEFAULT 0
);

-- A mission has at most one open job per role: two writes in a row do not queue two.
CREATE UNIQUE INDEX jobs_one_open ON jobs (mission, role) WHERE state IN ('queued', 'leased');
CREATE INDEX jobs_queue ON jobs (state, priority DESC, id);

-- What the server itself tells the human, once per key.
CREATE TABLE inbox (
    key TEXT PRIMARY KEY,
    text TEXT NOT NULL,
    created INTEGER NOT NULL
);
