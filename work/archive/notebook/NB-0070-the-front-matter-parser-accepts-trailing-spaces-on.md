+++
id = "NB-0070"
status = "fixed"
source = "MIS-0019 review 1, note 1"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "28cee2f"
kind = "trap"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

The front matter parser accepts trailing spaces on the closing `+++` (it trims the line) but not on the opening one, and a UTF-8 byte order mark before the opening fence makes the note "no front matter". A reviewer whose editor adds either gets the note listed as unreadable, never dropped, so the accepted risk of the mission covers it; the reason given ("no front matter between +++ lines") does not point at the cause. Reproduced on a scratch repository with `printf '+++  \n...'` and `printf '\xef\xbb\xbf+++\n...'`, then `minifactory notebook`.

A later mission could trim the opening fence and strip a BOM, a few lines.

Fixed by MIS-0046 (`6250756`, valid at review 1, 2026-11-27).
