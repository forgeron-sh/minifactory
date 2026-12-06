-- The pool a leased job runs on, so the busy slots of each pool of each runner can be told
-- apart from its account's (DEC-0111).
ALTER TABLE jobs ADD COLUMN pool TEXT;
