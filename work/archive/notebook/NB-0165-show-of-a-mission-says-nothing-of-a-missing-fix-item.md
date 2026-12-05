+++
id = "NB-0165"
status = "fixed"
source = "MIS-0050 review 1, note 1"
file = "crates/minifactory-cli/src/read.rs"
commit = "422c241"
kind = "question"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "MIS-0095, human ruling: show draws the board, which refuses naming the missing item (exit 1)"
+++

With a listed fix item's ref deleted, `minifactory show MIS-0001` exits 0 and prints the mission at round 1 with no word of the missing item, while `board` and every advancing write refuse naming it (scratch test, clone with FIX-0002 deleted). The human sent to `show` by the `fix:` hint of the `board` error sees nothing wrong there. Out of this mission's scope (`show` is not touched).

A later mission could have `show` of a mission read the board, or print the listed items absent from the store; small.
