-- Under `dispatch = manual` a runner takes only the jobs the human released with
-- `minifactory run`; under `auto` it takes any. The flag is a column and not a state, so
-- the one-open-job index keeps counting a waiting job as open, and a flip of the setting
-- needs no rewrite of the queue.
ALTER TABLE jobs ADD COLUMN released INTEGER NOT NULL DEFAULT 0;
