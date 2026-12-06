+++
id = "NB-0302"
status = "fixed"
source = "MIS-0101 review 1, tmux runs"
file = "crates/minifactory-cli/src/view.rs"
commit = "933e05e"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0109, 98c423b"
+++

When the terminal of `minifactory view` goes away without the process receiving SIGHUP (here `tmux kill-session`), the view stays alive, reads `read(0, "", 1024) = 0` in a loop and takes 30 to 60 % of a CPU. Ten such processes loaded the machine to a load average of 14 and slowed the test run to a crawl until I killed them. The input path is not in this mission's diff.

A later mission makes `Keys` treat a zero-byte read of the terminal as a hang-up and end the view with the code of SIGHUP; small. Pre-existing.
