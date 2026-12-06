+++
id = "NB-0080"
status = "fixed"
source = "MIS-0020 review 1, note 3"
file = "crates/minifactory-model/src/session.rs"
commit = "ce20524"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The model accepts `Lost` at any time, even while the session is `running` by the recorder's clock, and puts no upper bound on `interval_seconds` (with interval `u64::MAX`, a session is `running` at any time). Both are for `run` to set in MIS-0021: the coder's report raises the first; the second only matters if the interval comes from a configuration a person edits.

MIS-0021 decides whether `Lost` requires a stale session at its time, and whether the interval has a ceiling; each is a refusal and a test in `session.rs`.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
