-- What the saver said about a save (DEC-0004: a drive's history reads as messages).
ALTER TABLE saves ADD COLUMN message TEXT NOT NULL DEFAULT '';
