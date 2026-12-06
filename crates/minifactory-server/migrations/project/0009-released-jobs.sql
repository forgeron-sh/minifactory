-- Under `dispatch = manual` a job is made held: no runner takes it until the human
-- releases it with `minifactory run`. A column and not a state, so that the one-open-job
-- index keeps counting a held job as open.
ALTER TABLE jobs ADD COLUMN held INTEGER NOT NULL DEFAULT 0;
