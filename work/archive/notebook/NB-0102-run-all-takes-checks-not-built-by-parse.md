+++
id = "NB-0102"
status = "fixed"
source = "MIS-0029 review 1, note 3"
file = "crates/minifactory-cli/src/checks.rs"
commit = "120175d"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`run_all` is public and takes `Check` values with public fields, so a caller that builds a check without `parse` can use a name such as `../x` and write its log outside `.minifactory/checks/`. The mission's orchestrator is expected to go through `parse`. Not exercised.

When the orchestrator mission uses `run_all`, it could make `Check` constructible only through `parse` (small).

Fixed by MIS-0047 (`83aa2a6`, valid at review 1, 2026-11-27).
