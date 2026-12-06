+++
id = "NB-0264"
status = "open"
source = "MIS-0090 review 1, note 4 (coder's candidate)"
file = "crates/minifactory-store/src/config.rs"
commit = "661ff4d"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Two `init --authority` started at once on one clone race in `set_authority` on git's config lock (`could not lock config file`), before any drive code. This existed before this mission. The race test of MIS-0090 records the authority beforehand to stay off it. The coder saw the failure and reported it. I did not reproduce it.

A retry of `set_authority` on a config lock conflict, or taking the store lock around it. Small.
