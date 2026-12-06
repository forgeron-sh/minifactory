+++
id = "NB-0056"
status = "fixed"
source = "MIS-0011 review 1, note 2"
file = "crates/minifactory-cli/src/search.rs"
commit = "ede90ae"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`search.rs` `searched` repeats the stray-collecting loop of `read.rs` `listed` (listing strays, `is_about_content` errors pushed as strays, `Ok(None)` skipped). `read.rs` was outside `touches`, so the coder copied it, as the mission asked. The two can drift: a new stray kind handled in one only. Reported by the coder.

A later mission touching both files would move the loop to `shown.rs` and call it from both: one function, no behaviour change.


MIS-0026 review 1, note 1 (commit 3604b09): Since questions joined the default kinds, a stray ref under `refs/minifactory/questions/` (for example one made by hand with `git update-ref`) is now reported by every `search <TEXT>` without `--type`, as `stray refs/minifactory/questions/junk: its name is not one the store writes`, where before it showed only with `--type questions`. Reproduced with a temporary test; matches still print and the exit code is 0. This is consistent with how the other default kinds behave, so no line is false.

Nothing to do unless a human finds the extra line noisy; if so, it belongs with NB-0056 (the stray loop in search).

Fixed by MIS-0046 (`511827a`, valid at review 1, 2026-11-27).
