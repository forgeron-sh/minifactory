+++
id = "NB-0229"
status = "open"
source = "MIS-0074 review 1"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "8318ff7"
kind = "defect"
actor = "normal use"
evidence = "reviewer's reading at 8318ff7"
disposition = "later"
+++

Leftovers of initiatives. The plain mark ` also in INI-NNNN` comes after the title of a `member` line, while DEC-0043 keeps the title last: a field before the title would fix it, by a decision on the plain form. `ui::kind_word` keeps a `_ => "entity"` arm outside the compiler's check, wrapped by `shown::kind_word`. One message says "give a initiative identifier". Process: a mission adding a record kind should list the kind-match and help tests in its touches up front (the coder found five files and two tests outside them).
