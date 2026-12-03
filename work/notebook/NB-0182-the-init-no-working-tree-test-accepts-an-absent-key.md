+++
id = "NB-0182"
status = "fixed"
source = "MIS-0056 review 1, note 5"
file = "crates/minifactory-cli/tests/cli/init.rs"
commit = "b69870c"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "fixed by MIS-0094"
+++

The `init` no-working-tree test checks `is_null()`, which an absent JSON key also passes. One line: assert the key is present and null.
