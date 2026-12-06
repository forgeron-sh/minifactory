+++
id = "NB-0257"
status = "obsolete"
source = "MIS-0088 review 1, note 1"
file = "crates/minifactory-cli/src/review.rs"
commit = "cc16c7d"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0093, DEC-0053"
+++

`review valid` on a rule's mission sets its open debts and defects `fixed` with the actor of the command (`fix_linked(&writer, actor, …)`). When the human records the verdict, which `require_role` allows, the `fixed` events are by `human`. Milestone 3, read literally, says "the `fixed` event by the reviewer role". Reproduced in a scratch repository: two debts proposed MIS-0001, the mission was run to review, and `review valid MIS-0001` with no marker printed `fixed DBT-0001` and `fixed DBT-0002`, but `log DBT-0001` ends `fixed … human`. The checklist line and its test cover the reviewer only, and naming the actor who ran the command is consistent with how the rules' own writes are attributed. So this is not a block. The human decides which attribution is meant.

If the reviewer role is meant, pass `Actor::Agent(Role::Reviewer)` to `fix_in` and add one test: a few lines.
