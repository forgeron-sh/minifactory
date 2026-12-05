+++
id = "NB-0089"
status = "fixed"
source = "MIS-0022 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "346325e"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`minifactory()` removes `MINIFACTORY_ROLE` from the binary's environment but not `MINIFACTORY_SESSION`. A test suite run inside a `run` session inherits that variable, so a future test of a command that reads it could pass or fail by where it runs. `questions.rs` removes it itself. Raised by the coder.

Remove `MINIFACTORY_SESSION` in `minifactory()` as well: one line.

Fixed by MIS-0027 (valid at review 3, 2026-11-26).
