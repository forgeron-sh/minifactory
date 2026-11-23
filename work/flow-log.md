# Flow log

One row per mission. Minutes are from the coder's launch to the merge. "Blocking" counts the blocking findings that the reviews found.

| Mission | Lane | Sessions | Minutes | Blocking found | Rounds | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| MIS-0001 | full (before lanes) | 2 | about 25 | 0 | 1 | model, 9 non-blocking findings |
| MIS-0002 | full (before lanes) | 2 | about 55 | 0 | 1 | model, 10 non-blocking findings |
| MIS-0003 | full (before lanes) | 6 | about 145 | 2 | 3 | store, 4 distinct defects found across the reviews |
| MIS-0004 | none | 1 | about 20 | 0 | 0 | CI, no review; the one failure was the runner label, found by the CI itself |
| MIS-0005 | full | 7 | about 270 | 2 + 1 in round 4 accepted | 4 reviews, 3 fix rounds | store hardening; the resumed coder fixed in about 8 minutes per round against 13 for a new fixer; round 4 left two crafted-ref cases, accepted on a human's decision (NB-0021) |
