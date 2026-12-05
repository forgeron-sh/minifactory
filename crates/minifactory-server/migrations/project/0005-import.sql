-- A project being imported (DEC-0109): the row exists from the import's start to its
-- final check, and holds the export's manifest. While it exists the project accepts only
-- the import's own writes.
CREATE TABLE import (
    one INTEGER PRIMARY KEY CHECK (one = 1),
    manifest TEXT NOT NULL
);
