# MIS-0004 report

## What I built

`.github/workflows/ci.yml`, the only file touched besides this report. It runs on `pull_request` and on `push` to `main`, and on nothing else. One job, `check`, on `ubuntu-latest` with a 20 minute timeout. The steps are `actions/checkout@v4`, an explicit install of the pinned toolchain, a step printing `git --version` and `cargo --version`, then `Format` (`cargo fmt --all -- --check`), `Clippy` (`cargo clippy --workspace --all-targets -- -D warnings`) and `Test` (`cargo test --workspace`), each its own step in that order.

The workflow sets `permissions: contents: read`, and a concurrency group per workflow and ref with `cancel-in-progress: true`.

The toolchain step is `rustup toolchain install` with no argument, which reads `rust-toolchain.toml`. I added it because recent rustup versions no longer install the pinned toolchain on first use. No version is typed in the workflow.

## Checklist

- Triggers: loaded the YAML with Python and read the `on` mapping: `pull_request` and `push` with `branches: [main]`.
- Commands: the three commands are copied from the Code rules in `CLAUDE.md` (with `--workspace` as the mission states), in separate named steps in that order.
- Toolchain: no version string in the workflow. The pin stays in `rust-toolchain.toml`.
- Permissions, timeout, concurrency: read back from the loaded YAML: `{'contents': 'read'}`, `timeout-minutes: 20`, and the concurrency group above.
- No secret, no `pull_request_target`, no action other than `actions/checkout`: checked by reading the file, which is short.
- Local run on the current tree: `cargo fmt --all -- --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` passes (112 tests in the model crate, none failing).

## What I could not check

I cannot run GitHub Actions here. The first real run happens on the pull request itself. Two things only that run can confirm: that `rustup toolchain install` without arguments behaves as expected on the runner's rustup (here an older rustup installed the toolchain by itself on first use), and that the `git` binary on the runner satisfies the store tests, which the printed `git --version` will show.

`actions/checkout@v4` is pinned to a major tag, not a commit SHA. Pinning to a SHA would be stricter, and is a decision for a human.

## Follow-up: runner

The first run on the pull request failed in three seconds with no runner assigned (`runner_id` 0, no steps, no logs). The human confirmed that the organization's CI runs on Blacksmith, so `runs-on` is now `blacksmith-2vcpu-ubuntu-2404` instead of `ubuntu-latest`. Whether this label gets a runner is shown by the next run on the pull request. The size (2 vCPU) is a guess and can change if the store tests are slow.
