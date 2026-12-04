+++
id = "NB-0323"
status = "open"
source = "MIS-0104 review 1"
file = "crates/minifactory-cli/src/view/look.rs"
commit = "e71f66f"
kind = "risk"
actor = "normal use"
evidence = "read"
disposition = "none"
+++

The view reads the colour depth from `COLORTERM` and `TERM`, not from terminfo. A terminal with 256 colours, an unusual `TERM` and no `COLORTERM` gets the 16-colour steps. The same review confirmed NB-0319 for `World::settings` as well as `World::saved_views`.
