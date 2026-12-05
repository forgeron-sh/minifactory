+++
id = "NB-0256"
status = "fixed"
source = "MIS-0087 review 1, note 2"
file = "crates/minifactory-model/src/rule.rs"
commit = "6d8e614"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "fixed by MIS-0094"
+++

`Rule` and `Action` have public fields, so a caller that builds a `Rule` by hand with `Action::Propose` over other types than debts and defects bypasses the check of `parse`. Only code written to defeat the parser can do it; `parse` is the one path from a file.

A later mission could make the fields private or re-check in `evaluate`, small.
