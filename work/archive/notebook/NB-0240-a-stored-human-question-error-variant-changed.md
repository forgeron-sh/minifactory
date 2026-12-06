+++
id = "NB-0240"
status = "obsolete"
source = "MIS-0080 review 1, note 1"
file = "crates/minifactory-model/src/question/tests.rs"
commit = "3483f63"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0093, DEC-0053"
+++

Checklist line 13, read literally, lists the store's human-role snapshot test as the only issue variant that may change. The model test `a_stored_question_that_no_ask_makes_is_invalid` also changes, from `NotAnAgent` to `Note(HumanWithSession { session })`, for the same stored question: a human with a session. The change is forced by the author check of DEC-0046 running first, the report names it, and the new assertion is as precise as the old one.

Nothing to do unless the human wants `NotAnAgent` kept for that case; one line in `check_stored`.
