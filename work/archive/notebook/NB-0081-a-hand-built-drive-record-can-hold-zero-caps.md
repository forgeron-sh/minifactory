+++
id = "NB-0081"
status = "fixed"
source = "MIS-0023 review 1, note 1"
file = "crates/minifactory-model/src/drive.rs"
commit = "d15444e"
kind = "risk"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

`Drive::validate` checks nothing about `caps`, so a `Created` record built by hand with `caps: Some({bytes: 0, files: 0})` is stored, although `CapsChanged` refuses a zero. Every save of that drive is then refused, and `minifactory drive caps <id> --bytes 100` is also refused, because it keeps the zero file cap, with `minifactory show` as its fix. Giving both options recovers the drive. Reproduced from a scratch crate through `Store::append` at `d15444e`. The same path lets any writer of the store API create a drive with caps of its choosing, while the CLI always uses `Drive::new`. Not blocking: no command produces such a record, and the mission names no such input.

A later mission would refuse zero caps in `Drive::validate`; a few lines and one test.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
