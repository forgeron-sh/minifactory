+++
id = "NB-0212"
status = "obsolete"
source = "MIS-0064 review"
file = "work/missions/MIS-0064-a-merge-conflict-goes-back-to-the-coder/mission.md"
commit = "b68fd26"
kind = "process"
actor = "author and coder"
evidence = "MIS-0064's touches omit store/group.rs and instructions/{VERSION,CHANGELOG.md}, which its milestones require; commit 45dfb32 likely does not build the workspace alone, and tests were committed with code"
disposition = "obsolete: no code defect (MIS-0115)"
+++

Two process slips of one mission, no defect in the result: the author's touches missed files a milestone required, and the coder's milestone commits were neither buildable alone nor split tests first.

Obsolete: the write-mission skill asks for complete touches and the implement-mission skill for buildable tests-first commits; no code defect (MIS-0115).
