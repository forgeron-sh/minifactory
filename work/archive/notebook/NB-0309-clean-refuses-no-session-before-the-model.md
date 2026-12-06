+++
id = "NB-0309"
status = "open"
source = "MIS-0091 review 2, note 1"
file = "crates/minifactory-store/src/drive.rs"
commit = "f6959ba"
kind = "defect"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`clean_locked` now refuses a session-scope drive whose session ref is missing with `NoSession` before `may_clean` runs. For such a drive that is also permanent or already cleaned, the refusal names the missing session instead of `Permanent` or `Cleaned`. Before 2af85f5 the model's order held, and those checks came first. The outcome is still a refusal, and nothing is written; only the stated cause changes, and only for a drive whose session ref is gone.

Move the existence check after the permanent and cleaned checks, or into the model as an input to `may_clean`; small.
