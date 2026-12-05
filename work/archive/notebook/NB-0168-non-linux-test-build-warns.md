+++
id = "NB-0168"
status = "fixed"
source = "MIS-0053 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/run_detached.rs"
commit = "54d167c"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

On a unix target other than Linux, the test build warns three times. `run_detached.rs` imports `Duration`, `Instant`, `CODER` and `PROMPT`, used only by the Linux test. `session.rs:253` `fail_next_subreaper` is used only by Linux tests. So `cargo clippy --all-targets -- -D warnings` fails on macOS. Shown with `--target x86_64-unknown-freebsd` as a stand-in, clean at `c92ea7d`. This does not block, because macOS compilation is an accepted risk of the mission and CI runs clippy on Linux only.

Cheap: put the imports inside the Linux test or under `cfg(target_os = "linux")`, and put `fail_next_subreaper` and its thread-local under `cfg(all(test, target_os = "linux"))`. A few lines.

Fixed in MIS-0053 after review 1 (`54d167c`, 2026-11-28): the Linux-only imports and `fail_next_subreaper` are gated; clippy is clean for `x86_64-unknown-freebsd`.
