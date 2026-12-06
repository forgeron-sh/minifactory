+++
id = "NB-0253"
status = "fixed"
source = "MIS-0085 review 1, note 2"
file = "crates/minifactory-cli/src/drive.rs"
commit = "b8738ab"
kind = "question"
actor = "crafted"
evidence = "read only"
disposition = "fixed by MIS-0094 (DEC-0053)"
+++

`bound_to` takes the session from `MINIFACTORY_SESSION` and the initiative from that session's mission. It does not check that the session's role is the actor's (`MINIFACTORY_ROLE`), or that the session is still live (the report states this second point as a choice). So a reviewer whose environment names a coder's session of a mission of the initiative may save the initiative drive. `run` sets both variables consistently, so only a hand-set environment does this, and the mission accepts that the CLI trusts the variable.

If wanted, a later mission makes `bound_to` require `session.role == role`; a few lines and one test.
