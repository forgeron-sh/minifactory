+++
id = "NB-0093"
status = "fixed"
source = "MIS-0024 review 1, note 3"
file = "crates/minifactory-cli/src/run.rs"
commit = "33273fd"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The end save saves every watched folder that exists, so edits a human left unsaved in a restored drive folder before `run` are committed by the session, with the message `<SES-ID> at its end` and as the agent's role. The watch takes the folder's state at the start as no change, but the end save reads the whole folder. This matches the mission's text, but who wrote what is lost.

A decision could say whether `run` refuses to start, or warns, when a watched folder differs from its head. Small.

Fixed by MIS-0047 (`eabc09f`, valid at review 1, 2026-11-27).
