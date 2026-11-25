+++
id = "NB-0097"
status = "open"
source = "MIS-0025 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "b521833"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`answers` tests the previous session's end with `matches!(previous.end, Some(SessionEnd::Ended { how: Ending::Waiting, .. }))`, which is a match with an implicit `_` on project enums, against the `CLAUDE.md` rule "Exhaustive match, without `_`, on the enums of this project". A new `Ending` or `SessionEnd` variant would compile and give no answers, which is the safe default. The base already uses `matches!` this way (`sync.rs` on `Named`), so the rule's reach over `matches!` is unsettled.

A human could say whether `matches!` counts under the rule; if it does, an exhaustive match here is a few lines.
