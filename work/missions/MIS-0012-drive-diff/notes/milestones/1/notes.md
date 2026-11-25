status: blocked before tests
surprise: adding any StoreError variant breaks three exhaustive matches outside touches; evidence: probe on f96ad52's successor dd5564e, rustc E0004 at cli/src/drive.rs:190, cli/src/init.rs:61, cli/src/read.rs:481
next: on the human's answer, write tests/store/diffs.rs (contract rows), then drive_save_files and the variant
