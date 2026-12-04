+++
id = "NB-0166"
status = "obsolete"
source = "MIS-0053 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "0dbbb1f"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0095, DEC-0053"
+++

The subreaper is process-wide while a timed session runs, so any orphan of any child of `run` becomes `run`'s child during that time, not only the session's descendants. An example is a helper the push thread's `git` leaves behind: an ssh `ControlPersist` master, or `git-credential-cache--daemon`. If such a helper left `run`'s group, the sweep stops it at a timeout. If it stayed in the group, it becomes a zombie of `run` when it dies, and nobody reaps it. The mission accepts telling children apart by group alone, and DEC-0036 sets the subreaper "before it spawns a session". This note only says which other children the group test also takes.

A later mission could check whether `run`'s push path can leave a detached helper behind (ssh config, credential helper), and, if so, exclude descendants of the push thread's children. Small to investigate.
