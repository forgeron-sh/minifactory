-- The writes a client sent over the sync WebSocket, by the client's own id for each, so
-- one sent again is answered with what it wrote and writes nothing (DEC-0105).
-- `written` is the `Written` answer as JSON.
CREATE TABLE mutations (
    token TEXT NOT NULL,
    mutation TEXT NOT NULL,
    written TEXT NOT NULL,
    PRIMARY KEY (token, mutation)
);
