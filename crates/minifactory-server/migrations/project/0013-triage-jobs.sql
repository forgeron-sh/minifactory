-- The triage agent's job (DEC-0114) belongs to the project, not to a mission. It keeps an
-- empty `mission`, so the one-open-job index lets the project hold one open triage job
-- and the NOT NULL of 0008 stays; the check ties the two columns together, so a flow job
-- never lacks its mission.
ALTER TABLE jobs ADD COLUMN kind TEXT NOT NULL DEFAULT 'flow'
    CHECK (kind IN ('flow', 'triage') AND ((kind = 'triage') = (mission = '')));
-- The tickets a triage job treats, as a JSON list of identifiers, oldest first.
ALTER TABLE jobs ADD COLUMN batch TEXT NOT NULL DEFAULT '[]';
-- The tickets a triage job was offered, with the job: a ticket stays in `triage` while the
-- agent only asks a question about it, and must not make the next job. A job that fails
-- gives its tickets back; `run --triage` offers every ticket that waits, seen or not.
CREATE TABLE triage_seen (
    ticket TEXT PRIMARY KEY,
    job INTEGER NOT NULL
);
CREATE INDEX triage_seen_by_job ON triage_seen (job);
