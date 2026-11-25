status: closed
tests commit: 9f85a87   code commit: 5543c4d
counts: 4 new tests; 3 fail at 9f85a87 ("big/0.txt was not read": save read the folder within the fixed 2 MB), 1 passes there; 4 pass at 5543c4d; store 144 pass
surprise: lowered_caps_refuse_the_next_save_naming_the_cap passes at its tests commit, because milestone 1 already moved content_issues onto the drive's caps; it guards that behaviour
ruling: drive_changes keeps its lifted limits; verify_contents judges by each drive's caps through checked_files; why: the mission names verify_contents as lifting limits, the code that lifts them is drive_changes
next: none
