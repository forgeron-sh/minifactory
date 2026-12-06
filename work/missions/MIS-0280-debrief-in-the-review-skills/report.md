# MIS-0280 report

`review-contract`, `review-defects` and `verify-finding` now end with a `## Debrief` section in the five-field shape of the other skills. Each one is worded for its role: the finders are told to report what slowed their reading and never a verdict, and the verifier is told to report what the finding or the pack lacked to settle it. No method text of the three skills changed.

| Checklist line | Proof |
| --- | --- |
| The debrief test fails before and passes after | Before: `each_ends_with_the_debrief_in_its_five_fields` failed with "has no Debrief section". After: `cargo test -p minifactory-cli --test debrief` gives `test result: ok. 2 passed; 0 failed`. |
| Each skill ends with a Debrief fitting its role | The diff of milestone 1. |
| `cargo fmt` and tests of the touched crate | `cargo fmt -p minifactory-cli --check` clean; the debrief test passes. Clippy and the full suite are left to CI. |
