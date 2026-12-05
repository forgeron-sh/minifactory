+++
id = "DEC-0111"
title = "A machine declares accounts (how it is allowed to use a provider) and the capabilities of its pools, a job states what it needs, and the server matches the two; providers and models are data, not code"
status = "accepted"
amended_by = ["DEC-0113"]
kind = "architecture"
+++

## Context

DEC-0103 describes a pool by its kind, tool, models and slots. On 2026-12-05 the human asked for more:

- Machines declare capabilities such as a Claude subscription, the Claude API, Claude in the cloud, or an isolated environment, with the models each offers and how many sessions at once.
- A job states what it needs in some detail, so that pooling and queuing match job and machine well.
- Adding a provider or a model must not need code where it can be avoided.

What limits concurrency is often not the machine: two pools can draw on one subscription, which has one limit. And what a session costs depends on how it is paid for (DEC-0112), so the account must be a thing the factory knows.

## Choice

**Account.** An account is one way of being allowed to use a provider. `machine.toml` declares it, with no secret (DEC-0103: secrets stay in the system's credential store):

```toml
[[account]]
name = "claude-max"
provider = "anthropic"
billing = "subscription"   # subscription | metered
slots = 4                  # sessions at once the account tolerates, across all pools

[[account]]
name = "claude-api"
provider = "anthropic"
billing = "metered"

[[pool]]
name = "claude-local"
kind = "local"
agent = "claude-code"
account = "claude-max"
models = ["opus", "sonnet"]
slots = 3
isolation = "worktree"     # worktree | container
builds = true
tags = ["gpu"]
```

- `billing` is the account's default way of paying. DEC-0112 lets a single usage differ from it.
- A pool names one account. The sessions of all pools of an account together never pass the account's `slots`. This is the bound that matters for a subscription, and it is checked by the runner and by the server.
- A pool's `slots` is further bounded by what the machine can hold (DEC-0097 for `local`).
- `kind` is where the session runs (DEC-0103). `isolation` is what it runs in: a `worktree` of the machine, or a `container`. A `cloud` pool is isolated by nature and takes none.
- `tags` are free words a job may require, such as `gpu` or `arm64`. The factory does not interpret them.
- A machine without `[[account]]` keeps working: each pool gets an account of its own with `billing = "metered"`, since a subscription is never guessed, and `machine show` says so.

**Models and providers are data.**

- `catalog/models.toml` ships with the server and lists each model: id, provider, aliases (`opus` and its dated id), its class (`small`, `medium`, `large`) and what it can do (`tools`, `vision`, `long_context`). `catalog/prices.toml` holds the prices (DEC-0112). A project overrides or extends them with files of the same names in its server's data directory, read at start. A new model or provider is a new row.
- A pool's `models` are ids or aliases. A name the catalog does not know is accepted with a warning, so a machine can use a model before the catalog does; its usage is recorded unpriced and valued once the price is added (DEC-0112).
- An agent tool is still a named agent of `agent.toml` (MIS-0168). A new tool needs its launcher and, if it reports usage, its adapter (DEC-0103). Nothing else.

**What a job needs.** DEC-0102's job states, besides the role and the priority:

| Need | Meaning |
| --- | --- |
| `model` | an id, or a class (`large`) any model of which is acceptable; from Settings (DEC-0074) or the mission |
| `agent` | the named agent tool |
| `builds` | the session builds and tests the code |
| `isolation` | `any` (default), `worktree` or `container` |
| `billing` | `any` (default), `subscription` or `metered`: Settings can pin a role to one, for example reviewers on a subscription and a fixer on metered use when the subscription is spent |
| `tags` | every tag must be offered |
| `fallback` | an ordered list of alternatives for the model, tried when no runner offers the first |

**Matching.** DEC-0102's table gains rows: the runner's pool must offer the model (by id, alias or class), the isolation, the billing of its account, and every tag, and its account must have a free slot. The server picks the oldest job of the highest priority that some free pool meets, and among the pools that meet it, the one whose account has the most free slots, so one account is not drained first. A job that no registered pool could ever meet is not left to wait without a word: the inbox says what is missing (a model, a tag), once.

**Claude in the cloud.** The spike MIS-0172 found Claude Code cloud sessions cannot be driven by a program. The candidate it names, Claude Managed Agents, can (Claude API, beta, billed at tokens plus $0.08 per running session-hour). This decision picks it: the `cloud` kind of DEC-0103 means Managed Agents on a `metered` account of provider `anthropic`, and is not Claude Code on the web. It stays refused by name in `machine.toml` until its launcher is built and run end to end (MIS-0248); declaring the account and the need already works, so nothing else changes when the launcher lands. The hourly charge is part of that session's cost (DEC-0112).

**Seen by the human.** `machine show` and the view's Settings list each account with its slots used and free, and each pool with its models, tags and state.

## Consequences

- DEC-0103's `pool` table gains `account`, `isolation` and `tags`; its `machine.toml` example stays valid, each pool getting its own `metered` account.
- DEC-0102's job needs and matching grow as above. A job with no new need behaves as before.
- A subscription's concurrency limit is respected whatever the number of pools or machines on it, which a per-pool count could not do. Across machines sharing one account the server counts the slots, since it hands out the leases.
- Models and providers are rows, so a new model costs a data change. A new agent tool costs its launcher.
- Amends DEC-0102 (needs, matching) and DEC-0103 (accounts, pools). Builds on DEC-0110: the server dispatches against these offers.
