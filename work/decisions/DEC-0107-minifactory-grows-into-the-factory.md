+++
id = "DEC-0107"
title = "Minifactory grows into the Factory: one product, whose server is the Factory's; how a project keeps its code (GitHub today, another way later) is a property of the project behind one interface, and nothing in the model or the protocol names git where it means a change to the code"
status = "accepted"
kind = "architecture"
+++

## Context

`forgeron-sh/minifactory-legacy` and Factory were a larger system; `docs/legacy.md` says what to keep from them. Minifactory restarted small, on git refs, beside that idea.

On 2026-12-05 the human said there will not be a Factory and a Minifactory: Minifactory, with its server (DEC-0104), is what grows into the Factory over time. They named an option for later: a project in git mode, as today, or git-less, with a code system of Factory's own. They also said that option is not to be built now, only not closed.

## Choice

**One product.** Minifactory is the Factory in the making. Its server (DEC-0104) is the Factory's server; its protocol (DEC-0105) is the Factory's protocol. No decision plans a second product beside it.

**The code backend is a property of the project.**

- A project records how it keeps its code. Today there is one backend, `github`: a repository, branches, pull requests, Actions checks, merges through a GitHub App (DEC-0064, DEC-0102).
- The server and the CLI reach the code backend through one interface: open a change for a mission, read its checks, merge it, read the base. The GitHub backend is its first implementation.
- A git-less backend, or another forge, is a later decision and a new implementation of that interface. It does not change the model.

**What the model and the protocol name.**

- Where they mean "the change a mission makes to the code", they name a change, its checks and its merge, and the GitHub backend maps them to a branch, a pull request and check runs.
- Where git is really meant (a worktree a local runner prepares, a commit subject read by `check mission`), it stays named, inside the git or GitHub code paths.
- A new decision or mission that adds a git notion to the model or the protocol says why it cannot be a property of the code backend.

**Scope of the server's growth.** What Factory had that Minifactory lacks is added as decisions of this repository, one at a time, against the server and protocol of DEC-0104 and DEC-0105, never as a separate service.

## Consequences

- The work of DEC-0104 to DEC-0106 is the Factory's foundation, not a detour: the server, its tokens, its queue and its clients are what Factory needs.
- The first missions put the GitHub-specific calls of the server (webhooks, merge) behind the code backend interface from the start; it costs one trait and keeps the option open.
- Existing names (`branch` in a mission, `pr` in a session) stay until a mission touches them; renaming the whole model is not a goal.
- `docs/legacy.md` stays the guide to what to take from the old Factory and what not to copy.
