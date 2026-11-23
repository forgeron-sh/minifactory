+++
id = "MIS-0004"
title = "CI: format, lint and test on every push and pull request"
status = "ready"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0001"]
context = ["CLAUDE.md", "rust-toolchain.toml", "Cargo.toml", "work/missions/MIS-0003-store/mission.md"]
touches = [".github/workflows/**"]
drives = []
+++

## Objective

Every pull request and every push to `main` runs the three checks `CLAUDE.md` already asks of each agent, so a red state is visible on GitHub and not only in an agent's report. The repository has no CI today: the status of a pull request is empty.

## Milestones

1. **One workflow.** `.github/workflows/ci.yml` runs on `pull_request` and on `push` to `main`. One job on `ubuntu-latest`, with the toolchain read from `rust-toolchain.toml` and no third-party action beyond `actions/checkout`. It runs, in this order and each as its own step so a failure names its check: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. The store tests need the `git` binary, which the runner image provides; the job prints `git --version` first so a missing one is obvious.
2. **Least privilege and stability.** The workflow sets `permissions: contents: read`, a `concurrency` group that cancels a superseded run of the same branch, and a job timeout. It uses no secret and no `pull_request_target`.

## Checklist

- [ ] The workflow triggers on `pull_request` and on `push` to `main`, and on nothing else.
- [ ] The three commands are exactly those of the Code rules in `CLAUDE.md`, each in its own named step, in that order.
- [ ] The toolchain comes from `rust-toolchain.toml`, with no version typed in the workflow.
- [ ] `permissions` is `contents: read` only, there is a timeout, and a concurrency group cancels superseded runs.
- [ ] No secret, no `pull_request_target`, no third-party action other than `actions/checkout`.
- [ ] The YAML parses, and the three commands pass locally on the current `main`.

## Notes for the coder

Touch only `.github/workflows/`. You cannot run GitHub Actions here, so show the YAML parses (for example with a Python YAML load) and run the three commands locally, and say in the report that the first real run happens on the pull request itself. If a command fails locally for a reason that belongs to code outside your touches, stop and report it instead of fixing it.
