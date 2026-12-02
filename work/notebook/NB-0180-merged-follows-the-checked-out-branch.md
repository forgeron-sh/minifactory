+++
id = "NB-0180"
status = "obsolete"
source = "MIS-0056 review 1, note 1"
file = "crates/minifactory-store/src/merge.rs"
commit = "b69870c"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0095"
+++

"Merged" (NB-0172's fix) is judged against the checked-out branch: missions merged into `dev` are queued again when `main` is checked out, and `orchestrate` would merge them there. Not a regression; a mission records no base of its own. Revisit if a project works on more than one base.
