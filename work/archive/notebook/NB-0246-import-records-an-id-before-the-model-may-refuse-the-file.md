+++
id = "NB-0246"
status = "obsolete"
source = "MIS-0081 review 1"
file = "crates/minifactory-cli/src/note/import.rs"
commit = "3ecd238"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0093"
+++

`met` records an id before the model may refuse the file, so a file refused at write time still hides a later file with the same id. Not reproduced; rare.

A later mission records the id only once the file is written; small.
