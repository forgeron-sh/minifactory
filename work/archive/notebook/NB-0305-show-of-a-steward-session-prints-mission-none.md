+++
id = "NB-0305"
status = "open"
source = "MIS-0091 review 1, note 1"
file = "crates/minifactory-cli/src/read.rs"
commit = "e2a7104"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The plain `show <SES-ID>` of a steward session prints the field line `mission none`. Its title says `steward on project`, and `list sessions` prints `project` in the same field. Reproduced: `minifactory show SES-0001` after `run --steward` prints `title steward on project` and then `mission none`. It passes no blocking test: the checklist asks only for no `link mission` line and JSON null.

Print `project` there through `shown::mission_word`; a few lines.
