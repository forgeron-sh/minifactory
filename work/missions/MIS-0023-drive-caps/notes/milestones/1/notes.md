status: closed
tests commit: cc50d09   code commit: 1c99ce8
counts: 6 new tests, 6 fail at cc50d09, 6 pass at 1c99ce8; model 217 pass
ruling: Drive.caps is Option<DriveCaps>, resolved by Drive::caps(); why: an old snapshot writes back without the field and equals its replay; if wrong: a migration the mission rules out
ruling: the notebook's name lives only in drive/caps.rs; why: DEC-0018 gives caps by name; if wrong: the human decides whether no_library_source_names_the_notebook should scan caps.rs
ruling: DriveLimits::default kept for the model's tests only (#[cfg(test)], gated in 5543c4d); why: no production path can use the fixed cap
surprise: a serde_json Value sorts keys, so the snapshot test compared strings wrongly; fixed in 1c99ce8 by comparing values
surprise: store tests a_save_at_the_size_cap_is_written_and_one_byte_over_is_refused and a_save_of_two_hundred_files_is_written_and_one_more_is_refused failed once content_issues used the drive's caps; their drive is now created with 2 MB and 200 files, assertions unchanged (1c99ce8)
next: none
