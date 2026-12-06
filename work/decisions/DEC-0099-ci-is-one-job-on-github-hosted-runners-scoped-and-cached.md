+++
id = "DEC-0099"
title = "CI is one job on GitHub-hosted runners, scoped to the crates a change touches, with a full Rust cache"
status = "accepted"
amended_by = ["DEC-0118"]
kind = "architecture"
+++

## Context

DEC-0095 put CI on a 4-vCPU Blacksmith runner and split the tests into four parallel jobs. On 2026-12-04 the Blacksmith runners stopped taking jobs: from 10:46 UTC every run stayed queued with no runner until the next push cancelled it, main included. The repository is public, so GitHub-hosted runners cost nothing. Ely asked on 2026-12-04 for one well-cached job over many (PR #106), and for DEC-0095 to be superseded.

## Decision

- CI is one job, `check`, on `ubuntu-latest`.
- A first step reads the files the change touches. The crates depend on one another as model, store, cli: a change to a crate tests it and the crates above it. A change to the workspace files, the toolchain or the workflow tests everything. A change outside the code (`work/`, `docs/`) runs nothing.
- `Swatinem/rust-cache` keeps the registry, the dependencies and the workspace crates, also after a failure. CI builds without incremental artifacts and without debug info.
- Dependencies stay at `opt-level = 2` in the dev and test profiles, as DEC-0095 measured.

## Consequences

- We gain a CI that does not depend on one vendor, a run that costs nothing for a change to the plans, and one log to read.
- We risk a slower run for a change to the model, which tests everything in one job; the measure is the run time on main, to be read again if it passes 15 minutes.
- The view tests need `TERM` set: the workflow sets it, since GitHub-hosted runners give no terminal.
