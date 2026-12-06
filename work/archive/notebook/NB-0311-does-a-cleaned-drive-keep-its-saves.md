+++
id = "NB-0311"
status = "open"
source = "MIS-0102 review 1, note 1"
file = "crates/minifactory-cli/src/view/ticket.rs"
commit = "a18b38a"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

MIS-0102's checklist line "A cleaned drive's ticket says it is cleaned, and its History still lists its saves" holds only while a clone still holds the content ref of a drive cleaned elsewhere. After `drive clean`, DEC-0014 deletes the content ref, and saves are recorded nowhere else, so the History tab says "No save is kept" (`a_drive_cleaned_with_drive_clean_says_so_and_has_no_save_left_to_list`). The human decides whether the line meant the case that is tested, or whether saves must outlive a clean.

If saves must outlive a clean: a decision that keeps a save list (commit, role, moment, message) in the drive entity before the content ref is deleted, then a small change to `drive_history`'s callers. Medium.
