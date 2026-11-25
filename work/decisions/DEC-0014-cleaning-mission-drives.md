+++
id = "DEC-0014"
title = "The human cleans the content of a mission drive once its mission is done or abandoned; permanent drives are never cleaned"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0004 gives drives a lifetime, `mission` or `permanent`, and says a CLI command cleans a drive according to it. The direction leaves open who cleans, and when, in particular for a mission that is abandoned. The human accepted on 2026-11-25 the proposal below.

## Choice

- A command, `minifactory drive clean`, is a human gate (DEC-0010): an agent session with a role never runs it.
- It cleans only drives whose lifetime is `mission` and whose mission is `done` or `abandoned`. A drive of a mission in any other state, a drive with no mission, and every `permanent` drive (the notebook included) are refused, each with its reason.
- Cleaning records a `cleaned` event on the drive entity, then deletes the drive's content ref, in the clone and on the authority. The drive entity and its history stay: the log still shows the drive existed, what it was for, and when it was cleaned. Its content is gone for good.
- A cleaned drive can no longer be saved, restored or diffed; each is refused with one line saying it was cleaned and when.
- On `sync`, a clone that still holds the content ref of a cleaned drive deletes it locally and never pushes it back.

## Consequences

- Cleaning is irreversible for the content, and only the human does it, mission by mission or for every eligible drive at once.
- A mission in `problem` keeps its drive until the human resolves it `done` or `abandoned`.
- The notebook and every other permanent drive keep everything they ever saved.
