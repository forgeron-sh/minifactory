+++
id = "NB-0212"
status = "open"
source = "MIS-0064 review"
file = "work/missions/MIS-0064-a-merge-conflict-goes-back-to-the-coder/mission.md"
commit = "b68fd26"
kind = "process"
actor = "author and coder"
evidence = "MIS-0064's touches omit store/group.rs and instructions/{VERSION,CHANGELOG.md}, which its milestones require; commit 45dfb32 likely does not build the workspace alone, and tests were committed with code"
disposition = "none; the write-mission skill already asks for complete touches (author: the supervisor)"
+++

Two process slips of one mission, no defect in the result: the author's touches missed files a milestone required, and the coder's milestone commits were neither buildable alone nor split tests first.
