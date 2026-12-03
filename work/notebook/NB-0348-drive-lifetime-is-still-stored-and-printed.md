+++
id = "NB-0348"
status = "open"
source = "MIS-0121 coder"
file = "crates/minifactory-model/src/drive.rs"
commit = "f506262"
kind = "debt"
priority = "low"
effort = "S"
+++

DEC-0068 took `lifetime` off the drive ticket, but `Drive.lifetime` is still stored and the CLI still prints it. Either the field has a reader that needs it, or it goes from the model and the CLI output.
