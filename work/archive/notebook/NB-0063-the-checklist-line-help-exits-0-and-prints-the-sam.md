+++
id = "NB-0063"
status = "fixed"
source = "MIS-0015 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/pipe.rs"
commit = "0a3089a"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The checklist line "help exits 0 and prints the same text" is covered by `help_with_both_streams_open_exits_0_and_prints_the_help`, which checks `Usage`, `propose` and an empty stderr, not the whole text. A change that altered the help text while keeping those fragments would pass. At `0a3089a` the text is identical to the old binary's (compared byte for byte by the reviewer), so the line holds; only the test is weaker than the line. It does not block: no wrong result exists to reproduce.

A later mission could snapshot the help text, or compare it with clap's `render_help`: a few lines.

Fixed by MIS-0046 (`e5d8cdb`, valid at review 1, 2026-11-27).
