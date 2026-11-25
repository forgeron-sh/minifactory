status: tests committed
surprise: adding a StoreError variant broke three exhaustive matches outside touches; evidence: rustc E0004 at cli/src/drive.rs:190, init.rs:61, read.rs:481 (probe on dd5564e); resolved by df79703 widening touches
counts: 7 new tests, 7 fail on the stub (each at its first refusal or file list)
next: write drive_save_files, run diffs:: then the store's tests, commit
