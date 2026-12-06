+++
id = "NB-0179"
status = "fixed"
source = "MIS-0057 review 1, note 4; review 2, note"
file = "crates/minifactory-cli/instructions/coder.md"
commit = "3ef8dee"
kind = "question"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "MIS-0095, DEC-0053"
+++

The coder and fixer texts forbid `minifactory sync`, but the binary lets the coder run it (it pushed in the review scratch project): the rule is a text rule only. Also, the texts find the base as the branch of the first `git worktree list` line, which differs if `worktree` was run from a tree other than the main one.

Watch both in the demo; a later decision could restrict `sync` to the human if an agent misuses it.
