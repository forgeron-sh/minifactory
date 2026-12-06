# Report MIS-0282

`minifactory doctor` is in. It prints one line per check (ok, warn or fail, with the fix under a fail or warn) and exits 1 when any check fails. In JSON it prints `checks` and `failed`. It is classed as a read-only command, so the steward may run it.

The checks run in this order: the repository is a project, the server answers `/health` and `sync_id` with the token, `git ls-remote origin` works with no prompt, the server answers a warehouse query (which fails when `duckdb` is not on the server's `PATH`), `machine.toml` parses against `agent.toml`, one line per pool (the agent's program is found on `PATH`), and a runner has registered the pools. Every check observes a fact: a request answered, a command run, a file found on `PATH`.

Limits worth knowing. Only the `local` pool kind exists since DEC-0113 refused `cloud`, so there is no pool kind that needs a sign-in and no sign-in check yet; add one with the `cloud` kind (MIS-0248). The code backend's credentials are checked as git sees them on this machine, not the `[github]` table of the server. A registered pool proves a runner offered it, not that the runner is alive now; the server's lease expiry is not read. A declared pool missing from the server's registered pools is a warn, no registered pool at all is a fail.

## Checklist

- Each check reports fail with its fix and ok when it holds: unit tests in `crates/minifactory-cli/src/doctor/tests.rs` (`cargo test -p minifactory-cli --bin minifactory doctor`, 11 passed).
- Exit 1 on any fail, 0 otherwise, against an in-process server: `tests/cli/doctor.rs`. The tests for exit 1 and the project failure pass. The exit 0 test needs the `duckdb` command line, which this session could not install (running a downloaded binary was refused), so it ran here and failed only on the `duckdb` line, which is the check doing its job. It runs where CI installs duckdb.
- It writes nothing: `doctor_writes_nothing` compares the `.git` directory and the configuration directory before and after, and the server's `sync_id`.
- `cargo fmt` done, `--test cli help` passes (12 passed). Clippy is left to CI.
