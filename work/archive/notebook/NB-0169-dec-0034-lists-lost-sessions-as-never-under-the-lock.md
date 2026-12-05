+++
id = "NB-0169"
status = "obsolete"
source = "MIS-0052 review 1, finding 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "0cfdce9"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0095, DEC-0053"
+++

DEC-0034 lists the records of lost sessions among `run`'s records "never under the lock", but `Recorder::start` writes them through the `Writer` that allocates the new session, so a lost-session record waits for another process's lock. The mission names this gap and leaves it; no test pins either behaviour.

A later mission would either align the decision with the code or move the write out of the writer, with a test like the two added here; small.
