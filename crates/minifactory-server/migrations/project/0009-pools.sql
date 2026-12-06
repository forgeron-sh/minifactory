-- The account a leased job draws on (DEC-0111), so the sessions of one account are
-- counted across every runner and machine that names it.
ALTER TABLE jobs ADD COLUMN account TEXT;
CREATE INDEX jobs_account ON jobs (account) WHERE state = 'leased';

-- The pools runners have offered, kept to tell a job nobody could ever run from one that
-- only waits. A pool is known by the runner token that offered it and its name.
CREATE TABLE pools (
    key TEXT PRIMARY KEY,
    pool TEXT NOT NULL,
    seen INTEGER NOT NULL
);
