+++
id = "NB-0064"
status = "fixed"
source = "MIS-0015 review 1, note 2 (coder's report)"
file = "crates/minifactory-cli/tests/cli/pipe.rs"
commit = "0a3089a"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`tests/cli/pipe.rs` spawns `sh -c 'read _; exec "$0" "$@"'` and relies on POSIX pipe semantics, but is not gated on `cfg(unix)` as `tests/cli/run.rs` is. On a platform without `sh` the five tests would fail at spawn. The repository runs on Linux today, so nothing fails now.

Add `#[cfg(unix)]` on the module line in `tests/cli/main.rs` if the suite is ever run on Windows: one line.

Fixed by MIS-0046 (`e5d8cdb`, valid at review 1, 2026-11-27).
