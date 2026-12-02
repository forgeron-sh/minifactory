+++
id = "NB-0069"
status = "obsolete"
source = "MIS-0017 review 1, note 3"
file = "crates/minifactory-cli/src/agents.rs"
commit = "e8df201"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Milestone 1 says each section is the heading, a blank line, the body as written, and a blank line, and that the text ends with exactly one line break. `digest` trims every trailing line break of the last body to honour the second rule, and gives an empty body a single blank line after its heading rather than two. Both are documented in the report as choices; the milestone does not settle them. A human may want to say which reading is meant.

Nothing to do unless a human picks the other reading; one line of `digest`.

Obsolete by the human's ruling of 2026-11-27: `digest` keeps its current blank lines (the last body without a final newline, one blank line after an empty body heading).
