+++
id = "NB-0249"
status = "fixed"
source = "MIS-0083 review 1, note 3"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "94c4f88"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "fixed by MIS-0094"
+++

`initiative done` on a draft initiative that has a draft mission names the mission under way (`a mission of it is under way: MIS-0002 draft`), not the status `draft`, because the `make` closure checks missions before `apply` checks the life cycle. Exit 1 and nothing written, so only the message is off; the checklist line "`done` on a draft one … exit 1 naming its status" is tested without missions and holds there. Read literally over a draft initiative with missions, it is false.

Apply the event to a copy before checking missions in `done` (swap two lines in `gate`'s closure or check `initiative.status` first); cheap.
