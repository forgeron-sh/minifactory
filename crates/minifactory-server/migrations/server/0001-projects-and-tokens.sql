-- The server's own state: its projects and the tokens that reach them (DEC-0104).

CREATE TABLE projects (
    slug TEXT PRIMARY KEY,
    repository TEXT,
    created INTEGER NOT NULL
);

-- Only the SHA-256 of a token is kept.
CREATE TABLE tokens (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('owner', 'human', 'runner')),
    name TEXT NOT NULL,
    hash TEXT NOT NULL UNIQUE,
    created_by TEXT,
    created INTEGER NOT NULL,
    revoked INTEGER
);

CREATE TABLE token_projects (
    token TEXT NOT NULL REFERENCES tokens (id),
    slug TEXT NOT NULL REFERENCES projects (slug),
    PRIMARY KEY (token, slug)
);
