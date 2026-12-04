+++
id = "NB-0260"
status = "fixed"
source = "MIS-0088 review 1, note 4"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "6ddc5b6"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "fixed by MIS-0094"
+++

`is_note` now skips every line that starts with `rules `, so `assert_one_line` ignores such a line from any command. The checklist allows assertion changes in `init.rs` and `help.rs` only. This is a shared helper, named in the report. Today only `init` and `rules check` print a line that starts with `rules ` (grep of `src/`), and the lines a rule's write adds start with `rule ` or `note `, so no command's assertion is loosened in practice. A later command that prints `rules …` after a write would pass `assert_one_line` unseen.

A later mission could narrow the skip to the two exact `init` lines: one line.
