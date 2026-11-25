# Milestone 1 contract: the files of one save

Blocked before any code: the milestone requires a new `StoreError` variant, and three exhaustive matches on `StoreError` outside `touches` stop compiling when one is added (`crates/minifactory-cli/src/init.rs:61`, `crates/minifactory-cli/src/drive.rs:190`, `crates/minifactory-cli/src/read.rs:481`, the matches rustc reports). The mission's notes (NB-0046) say to stop in that case.

| Requirement | Variants | Test (planned, `crates/minifactory-store/tests/store/diffs.rs`) |
| --- | --- | --- |
| returns every file of save `save` with its bytes, sorted by path | save 0, save 1, last save; added, modified, removed between saves | `two_saves_return_their_files_and_bytes` |
| save 0 is the empty content | saved drive; never-saved drive | `save_zero_returns_nothing` |
| a role `may_restore` refuses gets `DriveRefused` with `action: "read"` | readers only `reviewer`: `coder` refused, `reviewer` accepted; readers everyone: human, author, coder, reviewer, fixer accepted | `readers_rule_applies` |
| a save number past the last gets a new variant naming the drive and the number of saves | one past the last; save 1 of a never-saved drive | `one_past_the_last_is_refused` (blocked) |
| a drive that does not exist gets the error `restore_drive` gives | `Missing` | `an_unknown_drive_is_missing` |
| the content check is `checked_files` | reuse, no new check | by construction |
| nothing is written by any call | refs and objects compared before and after | `nothing_is_written` |
