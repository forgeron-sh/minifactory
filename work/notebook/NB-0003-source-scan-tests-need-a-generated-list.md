+++
id = "NB-0003"
status = "open"
source = "MIS-0001 review"
file = "crates/minifactory-model/src/drive/tests.rs"
commit = "f3c7251"
+++

A test that scans sources for a forbidden word needs its file list generated or checked against the directory, or it stops protecting new modules. (Review finding 4, not part of MIS-0002.)
