+++
id = "TSK-0270"
type = "TSK"
title = "sync::flags_json returns [(&'static str, Value); 3], each value paired with its key name"
status = "triage"
priority = ""
source = "NB-0270, MIS-0090 review 2, note 1"
closed_by = ""
+++

## What

`sync::flags_json` returns `[(&'static str, Value); 3]`, each value paired with its key name. `init::run` ignores the names and reads the values by position: `"tampered": flags[0].1`, `"boards": flags[1].1`, `"contents": flags[2].1`. A later change to the order inside `flags_json` would put boards under `tampered` without any compile error. The tests would catch it only for the kinds they flag.

`init` could insert the pairs by their own names, or `flags_json` could return a struct or a `serde_json::Map`. A few lines.

## Where

- Note: `work/archive/notebook/NB-0270-syncflagsjson-returns-static-str-value-3-each-value.md` (kind `design`)
- File: crates/minifactory-cli/src/init.rs
- Commit: 0563883
- Actor: normal use
- Evidence: read only
- Disposition: none
