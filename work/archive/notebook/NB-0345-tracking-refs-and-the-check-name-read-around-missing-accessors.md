+++
id = "NB-0345"
status = "open"
source = "MIS-0122 review 1"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "a60e4c8"
kind = "debt"
priority = "low"
effort = "S"
+++

The Project page reads a check's name again from `checks.toml` (`Check.name` is private) and a failure's reason and fix through `Failure::json_value` (no accessor), which drops its `also` line. Accessors on `Check` and `Failure` would remove both workarounds.
