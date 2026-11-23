+++
id = "NB-0012"
status = "open"
source = "MIS-0003 review"
file = "crates/minifactory-store/src/transport.rs"
commit = "e25f871"
+++

Never put a caller-supplied string where `git` parses options: a remote named `--upload-pack=<cmd>` runs `<cmd>`. Use `--end-of-options`. (Addressed by the first round of fix of MIS-0003.)
