+++
id = "MIS-0243"
title = "Runners: accounts, isolation and tags in `machine.toml`, the model catalog, and the account slot limit"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0111", "DEC-0103", "DEC-0013"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0111-a-machine-declares-accounts-and-capabilities-and-a-job-names-what-it-needs.md",
  "work/decisions/DEC-0103-a-machine-declares-its-projects-their-priority-and-its-runners.md",
  "crates/minifactory-cli/src/machine.rs"
]
touches = [
  "crates/minifactory-cli/src/machine.rs",
  "crates/minifactory-cli/src/machine/**",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/tests/**",
  "catalog/**",
  "crates/minifactory-model/src/catalog.rs",
  "crates/minifactory-model/src/catalog/**",
  "crates/minifactory-model/src/lib.rs",
  "docs/getting-started.md"
]
drives = []
+++

## Objective

After MIS-0168 a pool has a kind, an agent, models and slots. This mission adds what DEC-0111 asks of a machine: `[[account]]` (name, provider, billing, slots), `account`, `isolation` and `tags` on a pool, validation, `machine setup` asking for them, and `machine show` printing each account with its slots used and free. It adds the shipped model catalog `catalog/models.toml` (id, provider, aliases, class, abilities) and its loader in the model crate, a pure function resolving an id, alias or class. It needs MIS-0168 merged first.

## Scope

**Out of scope.**
- The server side of matching: MIS-0244.
- Prices: MIS-0245.
- Building the `cloud` launcher: MIS-0248. `kind = "cloud"` stays refused by name.

## Milestones

Each milestone is a commit, tests first.

1. **Accounts, pools and the catalog, tests first.** The keys of DEC-0111 with their validation, the catalog and its resolver, `machine setup` and `machine show`.
2. **The account limit.** A runner never starts more sessions on an account than its `slots`, across its pools.

## Checklist

- [ ] A pool naming an account absent from the file, a `billing` other than `subscription` or `metered`, an `isolation` other than `worktree` or `container`, and an `account.slots` of 0 are each refused with the key, value and expected form on one line, shown by unit tests.
- [ ] A machine file with no `[[account]]` loads, each pool getting a `metered` account of its own, and `machine show` says so, shown by a test.
- [ ] The resolver maps the alias `opus`, its dated id and the class `large` to the same model, and an unknown name resolves to a warning, not a refusal, shown by unit tests.
- [ ] Two pools on one account with `slots = 4` and 3 slots each never run more than 4 sessions together, shown by a runner test with a fake agent.
- [ ] A model added as one row in `catalog/models.toml` resolves with no code change, shown by a test that loads a fixture catalog.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0168 merged. Read its report first.
- Why a catalog in the model crate: the server resolves needs and prices from the same file (MIS-0244, MIS-0245), and the model does no I/O, so the loader takes text.
- A project overrides the shipped catalog with a file of the same name in its server data directory; reading that file is the server slices' work, not this one.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
