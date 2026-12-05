-- Job tokens (DEC-0102): minted by a claim for one job of one project, scoped to its
-- mission and session. SQLite cannot widen a CHECK, so the two tables are made again.
CREATE TABLE tokens_v2 (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('owner', 'human', 'runner', 'job')),
    name TEXT NOT NULL,
    hash TEXT NOT NULL UNIQUE,
    created_by TEXT,
    created INTEGER NOT NULL,
    revoked INTEGER
);
INSERT INTO tokens_v2 SELECT id, kind, name, hash, created_by, created, revoked FROM tokens;

CREATE TABLE token_projects_v2 (
    token TEXT NOT NULL REFERENCES tokens_v2 (id),
    slug TEXT NOT NULL REFERENCES projects (slug),
    PRIMARY KEY (token, slug)
);
INSERT INTO token_projects_v2 SELECT token, slug FROM token_projects;

DROP TABLE token_projects;
DROP TABLE tokens;
ALTER TABLE tokens_v2 RENAME TO tokens;
ALTER TABLE token_projects_v2 RENAME TO token_projects;

CREATE TABLE token_jobs (
    token TEXT PRIMARY KEY REFERENCES tokens (id),
    slug TEXT NOT NULL REFERENCES projects (slug),
    job INTEGER NOT NULL,
    mission TEXT NOT NULL,
    session TEXT NOT NULL
);
