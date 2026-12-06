+++
id = "NB-0268"
status = "open"
source = "MIS-0093 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/run.rs"
commit = "bd8c654"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run::a_run_stopped_right_after_its_end_has_already_kept_the_log` failed once in a full root run at bd8c654 and passed alone three times and in every later full run, root and non-root. Not reproduced on demand; likely timing under load, as NB-0146 and NB-0183.
