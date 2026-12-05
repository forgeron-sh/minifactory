+++
id = "NB-0270"
status = "open"
source = "MIS-0090 review 2, note 1"
file = "crates/minifactory-cli/src/init.rs"
commit = "0563883"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`sync::flags_json` returns `[(&'static str, Value); 3]`, each value paired with its key name. `init::run` ignores the names and reads the values by position: `"tampered": flags[0].1`, `"boards": flags[1].1`, `"contents": flags[2].1`. A later change to the order inside `flags_json` would put boards under `tampered` without any compile error. The tests would catch it only for the kinds they flag.

`init` could insert the pairs by their own names, or `flags_json` could return a struct or a `serde_json::Map`. A few lines.
