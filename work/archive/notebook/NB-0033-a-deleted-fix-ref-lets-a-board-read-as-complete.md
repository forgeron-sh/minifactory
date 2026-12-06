+++
id = "NB-0033"
status = "fixed"
source = "MIS-0007 review, finding 1"
file = "crates/minifactory-store/src/read.rs"
commit = "422c241"
+++

A fix ref that is deleted (git update-ref -d), rather than unreadable, lets the mission move to review with the item never done. The verdict event does not record the identifiers of the items its round opened. Recording them in the verdict would let the model refuse it: a model change that needs a decision.

Fixed by MIS-0050 (`422c241`, valid at review 1, 2026-11-28).
