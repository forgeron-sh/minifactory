+++
id = "NB-0232"
status = "fixed"
source = "MIS-0077 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/notes.rs"
commit = "9703963"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0093"
+++

Checklist line 5 reads "for each of the four agent roles ... with MINIFACTORY_SESSION unset, malformed, naming no session, an ended session, or a session of another role". `an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is` runs those cases with the coder only (and the reviewer for another role's session). The code path does not depend on the role, so the behaviour holds today; a later role-specific branch would not be caught.

Looping the test over `AGENTS` is cheap, a few lines.
