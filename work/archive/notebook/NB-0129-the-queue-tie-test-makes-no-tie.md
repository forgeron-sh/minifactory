+++
id = "NB-0129"
status = "fixed"
source = "MIS-0035 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/orchestrate_queue.rs"
commit = "b29528a"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_tie_on_validation_time_merges_the_lower_number_first` does not make a tie: MIS-0001 is validated before MIS-0002 in any case, so the test passes whether or not the tie rule holds. The tie is shown by the unit test `a_tie_on_validation_time_goes_to_the_lower_number`.

Rename the test, or write both `Validated` events with one time through a store fixture. Small.

Fixed by MIS-0047 (`ef35433`, valid at review 1, 2026-11-27).
