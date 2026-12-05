+++
id = "NB-0233"
status = "fixed"
source = "MIS-0077 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/notes.rs"
commit = "9703963"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0093"
+++

`a_gate_with_an_authority_ends_with_what_sends_it` checks the `unsent origin` and `next minifactory sync` lines after `note accept` only; `acknowledge` is checked through its JSON `sent` field and `close` not at all. The three gates share one branch in `moved`, so all three print the lines today.

Adding `acknowledge` and `close` rows to the test is cheap.
