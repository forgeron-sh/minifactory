+++
id = "NB-0267"
status = "open"
source = "MIS-0093 review 1, note 2"
file = "crates/minifactory-cli/src/main.rs"
commit = "bd8c654"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`note_word_refusal` takes the first argument that does not start with a dash as the command. That holds while `--json` is the only global option and takes no value; a global option with a value would make it read the value as the command.
