+++
id = "NB-0229"
status = "fixed"
source = "MIS-0074 review 1, note 1"
file = "crates/minifactory-model/src/note.rs"
commit = "b8033a8"
kind = "defect"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "MIS-0093"
+++

`check_line` uses `char::is_control`, so a title or reason holding U+2028 or U+2029 (a pasted line separator) is accepted although the field is one line. Reproduced with `Debt::write(..., "t\u{2028}x", ...)`, which returned Ok.

A later mission would also refuse Unicode line and paragraph separators in `check_line`; small.
