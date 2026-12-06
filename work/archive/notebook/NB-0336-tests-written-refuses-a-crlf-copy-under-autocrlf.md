+++
id = "NB-0336"
status = "open"
source = "MIS-0114 review 1"
file = "crates/minifactory-store/src/hash.rs"
commit = "0b3822d"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

With `core.autocrlf=true`, a committed file whose working copy has CRLF line ends differs from its blob, so `tests-written` refuses it for good although it is committed and unchanged. A coder writing LF files never meets it; a checked-out CRLF file does.
