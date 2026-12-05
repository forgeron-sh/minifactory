+++
id = "NB-0239"
status = "fixed"
source = "MIS-0078 review 1"
file = "crates/minifactory-cli/src/cli.rs"
commit = "27f7f01"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0093, DEC-0053"
+++

`list` and `search --type` do not take the note types (`list debts` is exit 2); `notes` lists them. For the human: should `list` and `search --type` take the note types and defer to `notes`?

Out of scope of DEC-0046 as written; a decision first.
