+++
id = "NB-0082"
status = "fixed"
source = "MIS-0023 review 1, note 2"
file = "crates/minifactory-store/src/drive.rs"
commit = "d15444e"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Lowering a drive's caps below its last save does more than refuse the next save, which is the accepted risk. It also refuses the drive's restore, its `diff`, the `notebook` command when the drive is the notebook, and it makes `verify_contents` flag the content ref. Each failure names the cap, but the fix it gives is `minifactory show`, not `minifactory drive caps`. Reproduced: a drive holding 5 MB, with its cap lowered to 1,000,000 bytes, gives `cannot restore DRV-0001: … the folder holds 5000000 bytes, over the cap of 1000000; fix: minifactory show DRV-0001`. Raising the cap back restores it, so no data is lost. Not blocking: the Objective asks restore and `diff` to check each drive against its own caps, so this is the mission as written. The mission text also says `verify_contents` lifts the limits, while in the code `drive_changes` does (the report flags this).

The human decides whether reading an existing save should be judged by the caps at save time. If not, a small mission would give restore and `diff` the `drive caps` hint.

Fixed by MIS-0046 (`913ff2b`, valid at review 1, 2026-11-27).
