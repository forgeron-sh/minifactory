+++
id = "NB-0241"
status = "obsolete"
source = "MIS-0080 review 1, note 2"
file = "crates/minifactory-cli/src/notes.rs"
commit = "3483f63"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0093, DEC-0053"
+++

Milestone 5 and checklist line 11 ask for "a `path` line for each other" link "as `show` of a note does". Plain `show` of a note prints `paths <link>` (one line per link, key `paths`), and `show QST-0004` prints the same. Only the human form prints `path`. The two halves of the sentence disagree; the coder followed the existing note output (ruling in the report). Reproduced: `minifactory show QST-0004` printing `paths a.rs at <sha>` and `paths DRV-0001:a.rs`.

A human picks one word for notes and questions together; trivial either way.
