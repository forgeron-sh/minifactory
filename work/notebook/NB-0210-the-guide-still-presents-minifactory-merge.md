+++
id = "NB-0210"
status = "fixed"
source = "MIS-0064 review"
file = "docs/getting-started.md"
commit = "b68fd26"
kind = "wording"
actor = "normal use"
evidence = "read the guide: step 6 (line 157) and line 276 present `minifactory merge MIS-0001`"
disposition = "fixed by MIS-0065 at 9d74630"
+++

DEC-0040 hides `merge` and DEC-0042 says no message names it; the guide still teaches it as a step. It should say that `run` merges, and that a conflict opens a merge round.
