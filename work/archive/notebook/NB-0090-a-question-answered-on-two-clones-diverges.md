+++
id = "NB-0090"
status = "fixed"
source = "MIS-0022 review 1, note 3"
file = "crates/minifactory-cli/src/question.rs"
commit = "346325e"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A question answered on two clones before either syncs gives a diverged ref: the second `sync` refuses the push of that ref and its fix is `git update-ref …`, which drops the local answer. "Answered once" holds at the authority, but the human who answered second learns it only from the sync line, and the dropped answer is visible only in `log` before the update. This is NB-0027's rule for every kind; a question is the first entity two humans or two machines are likely to write at the same time from the inbox.

A later mission could make `sync` name a diverged question's two answers, or `question answer` warn when the clone is behind: a small change in `sync`'s output.

Fixed by MIS-0045 (`65aa101`, valid at review 1, 2026-11-27).
