+++
id = "NB-0245"
status = "obsolete"
source = "MIS-0081 review 1"
file = "crates/minifactory-cli/src/note/import.rs"
commit = "3ecd238"
kind = "defect"
actor = "plausible misuse"
evidence = "read only"
disposition = "MIS-0093"
+++

A file whose plan passes `check_body` but whose question text (title, blank line, body) exceeds the question limit is refused by `Question::write` at run time, so a dry run prints `would-import` and the run prints `skipped`. No real file does this (244 of 244 import).

A later mission could check the question text in `plan`; cheap.
