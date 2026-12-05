+++
id = "NB-0196"
status = "fixed"
source = "MIS-0062 review 1, note 1"
file = "crates/minifactory-cli/src/read.rs"
commit = "c03c4ee"
kind = "question"
actor = "agent"
evidence = "read the code"
disposition = "fixed by MIS-0065 at 9d74630"
+++

In the plain form, `list` rows keep only identifier, state and title: a drive's head and size, a session's host and times, a question's fields are gone (three `sessions.rs` host assertions were dropped with them). Adding them needs a field order, since free text must come last. A decision for the human.
