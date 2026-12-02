+++
id = "NB-0055"
status = "fixed"
source = "MIS-0011 review 1, note 1"
file = "crates/minifactory-cli/src/search.rs"
commit = "73f78ee"
kind = "trap"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`search` splits bodies with `str::lines`, which splits on `\n` and `\r\n` but not on a lone `\r`, while `checked` refuses a query holding `\r` as "a line break". A body given with a lone `\r` (`decision propose --body $'the ÉTAPE here\rhidden étape'`, through a script or a pasted text) gives one hit whose text holds the raw `\r`; in a terminal the second half overwrites the first (`body:2: the ÉTAPE -x here^Mhidden étape` under `cat -A`). The JSON keeps the text intact. It makes no checklist line false: the line is printed as written.

A later mission would decide whether a lone `\r` is a line break everywhere (store, `show`, `search`) or is escaped when printed: a few lines and a test.

Fixed by MIS-0046 (`511827a`, valid at review 1, 2026-11-27).
