# Checks on the final code commit d0801d9

- `cargo fmt --check -p minifactory-store`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed (about 29 s with the build).
- `cargo test --workspace --no-fail-fast`: exit 0, wall time 608 s (one run; an earlier run of the same command was cut short because another coder's run wrote the same scratch file, so it was discarded and not counted).

| Binary | Passed | Failed | Ignored | Time |
|---|---|---|---|---|
| minifactory (cli unit) | 623 | 0 | 0 | 218.67 s |
| cli (tests/cli) | 985 | 0 | 1 | 300.98 s |
| minifactory_model | 702 | 0 | 0 | 0.27 s |
| minifactory_store (lib) | 0 | 0 | 0 | 0.00 s |
| store (tests/store) | 422 | 0 | 0 | 87.45 s |
| doc-tests model / store | 0 / 1 | 0 | 0 | 0.00 s |
| (last binary) | 2 | 0 | 0 | 0.14 s |

No test named in NB-0304 failed, so none was rerun. After the run, `pkill -9 -f "target-0107/debug/minifactory view"` ran.
