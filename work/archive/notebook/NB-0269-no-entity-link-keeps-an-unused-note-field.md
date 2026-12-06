+++
id = "NB-0269"
status = "open"
source = "MIS-0093 review 1, note 4"
file = "crates/minifactory-model/src/note.rs"
commit = "bd8c654"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`NoteError::NoEntityLink` keeps a `note` field its message no longer prints; the coder kept it so the tests commit compiled alone. It can go in a later mission.
