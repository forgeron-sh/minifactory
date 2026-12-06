# Product

The current state of what the product is. It changes through a decision's delta or a question's answer, in the same pull request.

## Identity

Minifactory is a product factory run by agents and supervised by a human. It does not only run missions: it keeps what is true of the product and its architecture, finds and shapes the next work, delivers each mission through a pull request that CI checks, and measures itself to improve. The human stays the only gate for the choices that matter: accepting a decision, cutting a release, accepting a risk.

It is for a person who builds software with agents and wants to see at any moment who does what. Work is ordered as Initiative > Pitch > Delivery > Mission > Ticket; the factory's state lives on a self-hosted Rust server (`minifactory-server`) that serves the CLI, MCP and the runners, while the code stays on GitHub. Minifactory grows into the Factory over time.

It will not guard against cheating agents with tests frozen before the work and the mechanics that came with them, as the legacy attempt did (`forgeron-sh/minifactory-legacy`); and the reviewer runs nothing: CI checks are the only control by execution.

Sources: `README.md` and `docs/direction.fr.md` (summary, 2026-12-05); the accepted decisions are the authority where they differ.

## Glossary

| Id | Term | Meaning |
| --- | --- | --- |

## Features

| Id | Feature | Status | Since |
| --- | --- | --- | --- |

Status: `proposed`, `building`, `live`, `deprecated`, `removed`.
