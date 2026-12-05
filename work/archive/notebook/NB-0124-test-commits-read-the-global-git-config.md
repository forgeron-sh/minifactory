+++
id = "NB-0124"
status = "fixed"
source = "MIS-0032 review 4, note 1 (fixer's candidate)"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "4273801"
kind = "trap"
actor = "normal use"
evidence = "reproduced by the fixer, once in 180 calls"
disposition = "none"
+++

The test fixtures' `git commit` reads the machine's global git config, so a failing commit-signing setup fails a test before the code under test runs. Setting `commit.gpgsign=false` in the fixtures' git helper would make the suite independent of it. Cheap.

Fixed by MIS-0037 (valid at review 1, 2026-11-26).
