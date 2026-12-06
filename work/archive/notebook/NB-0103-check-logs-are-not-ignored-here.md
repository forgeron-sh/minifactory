+++
id = "NB-0103"
status = "fixed"
source = "MIS-0029 review 1, note 4"
file = ".gitignore"
commit = "120175d"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

In a repository where `minifactory init` was not run, `.minifactory/checks/` is not excluded. After `minifactory checks` in this repository, `git status` shows it as untracked, and a `git add -f .minifactory` would add the logs. The coder reported it. `.gitignore` is outside this mission's `touches`.

Add `/.minifactory/checks/` to this repository's `.gitignore` (one line, in a mission that touches it).

Fixed on 2026-11-26 by the supervisor's bookkeeping: `/.minifactory/checks/` is in `.gitignore`.
