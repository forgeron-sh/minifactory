status: closed
tests commit: 513eb3f   code commit: 0f1f780
counts: 11 new tests; 11 failed on 513eb3f (no question command), 11 pass on 0f1f780
ruling: field rules are checked before the lock and the counter; the session after the lock, before the allocation; why: a refusal must leave state_of unchanged, counter included
ruling: a stale session (no end) may ask; why: the mission requires only "has no end"; if wrong: a session silent for three intervals can still ask
ruling: SESSION_VAR is read from crate::run without editing run.rs
next: none
