+++
id = "NB-0213"
status = "fixed"
source = "MIS-0066 review"
file = "crates/minifactory-cli/src/run.rs"
commit = "fbf927d"
kind = "risk"
actor = "normal use"
evidence = "a probe holding the store lock for the whole run recorded the end at 11.0 s, alone, without its log"
disposition = "MIS-0113"
+++

Since DEC-0044 the end of a session takes the lock, so it can wait up to 10 s behind an in-flight push or a stale lock before falling back to the end alone. The fallback has no committed test; the reviewer proved it with a probe only.
