+++
id = "MIS-0020"
title = "Model and store: the session entity, its heartbeat and its states"
status = "ready"
lane = "full"
difficulty = "high"
model = "opus"
decided = ["DEC-0003", "DEC-0009", "DEC-0016"]
context = ["CLAUDE.md", "work/decisions/DEC-0009-one-ref-per-entity.md", "work/decisions/DEC-0016-sessions-are-recorded-in-refs.md", "crates/minifactory-model/src/id.rs", "crates/minifactory-model/src/drive.rs", "crates/minifactory-store/src/layout.rs", "crates/minifactory-cli/src/read.rs"]
touches = ["crates/minifactory-model/src/**", "crates/minifactory-store/src/**", "crates/minifactory-store/tests/store/sessions.rs", "crates/minifactory-store/tests/store/group.rs", "crates/minifactory-store/tests/store/main.rs", "crates/minifactory-cli/src/**", "crates/minifactory-cli/tests/cli/sessions.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

DEC-0016 makes each agent session an entity in the refs. This mission builds the entity and its reading, not its writing by `run` (MIS-0021). After it, the model has a `Session` entity with identifiers `SES-NNNN`, its events (started, heartbeat, ended, lost) and its states (`running`, `stale`, `ended`, `lost`), the store keeps one ref per session with a counter like the other kinds, and `list sessions`, `show SES-…`, `log SES-…` and `board <MIS-ID>` show sessions, in text and `--json`.

## Scope

**Out of scope.**
- `run` creating sessions, writing heartbeats and refusing a second session: MIS-0021.
- A dashboard, the phone, questions and answers: later missions.
- Cleaning old sessions: they are history.

**Accepted risks.**
- Clocks of different machines disagree: `stale` compares the last heartbeat's recorded time with the reader's clock; a skew under one interval does not change the state, a larger one can. Accepted for machines kept on network time.

**Review focus.**
- An existing kind's behaviour changing because `EntityKind` gained a variant (listing, parsing, refs, counters): every milestone, through the existing tests.
- The `stale` boundary: exactly three intervals, one second under and over: milestone 1.
- Events applied in an order the model must refuse (a heartbeat after an end, two ends, an end before a start): milestone 1.

## Milestones

1. **The session in the model, tests first.** In `crates/minifactory-model/src/` (exists), `EntityKind` gains `Session` with the prefix `SES` and the name `session`, `SessionId` follows the other numbered identifiers, and a `Session` snapshot holds `id`, `mission`, `role` (an agent role), `host` (text), `started_at`, `interval_seconds`, `last_heartbeat`, and `end` (none, or exited with a code, timed out, interrupted, lost). Events: `Heartbeat { at }`, `Ended { at, how }`, `Lost { at }`; a heartbeat or an end after an end is refused, and so is a heartbeat earlier than the last. A pure function gives the state from a snapshot and a time: `ended` or `lost` when it has an end; `running` while `now - last_heartbeat` is under three intervals; `stale` otherwise. Unit tests written first: each event accepted and each refused order; the state at three intervals minus one second, exactly three, and plus one second; an agent role required and `human` refused. Leaves the store to milestone 2.

2. **The store keeps sessions, tests first.** The store (exists) lays sessions out like the other kinds (`refs/minifactory/sessions/SES-NNNN`, a counter), and its `list`, `read`, `history`, `log`, `allocate` and `append` work for sessions as for any kind, including strays and the snapshot equal to the replay; `sync` carries session refs like any other. Every exhaustive match on `EntityKind` in the three crates gets its `Session` arm, never a catch-all. Store tests in `tests/store/sessions.rs`, written first: allocate, create, heartbeat, end; the snapshot equals the replay; a refused event writes nothing; a session ref reaches a second clone through `sync`.

3. **Reading sessions through the CLI, tests first.** `list sessions` (with `--where state=<state>`, where the state is computed at the time of the call), `show SES-…`, `log SES-…`, and in `board <MIS-ID>` a `sessions` section listing the mission's sessions with role, host, state and times. No CLI command writes a session in this mission. End-to-end tests in `tests/cli/sessions.rs`, written first, with sessions written through the store in the test: a running, a stale, an ended and a lost session, each shown with its state in text and JSON; `--where state=running` keeps only the running one; `board` shows them; nothing written by any command.

## Checklist

- [ ] The model accepts started, heartbeat, ended and lost in order and refuses a heartbeat or an end after an end, a heartbeat earlier than the last, and a non-agent role, shown by unit tests that fail before the code.
- [ ] The state is `running` at three intervals minus one second, `stale` at three intervals and after, and `ended` or `lost` once the session has an end, shown by unit tests.
- [ ] The store creates, reads, replays, lists and syncs sessions like the other kinds, the snapshot equal to the replay, a refused event writing nothing, shown by store tests.
- [ ] `list sessions`, `--where state=…`, `show`, `log` and `board` show sessions with their computed state in text and JSON, and write nothing, shown by end-to-end tests.
- [ ] Preserved behaviour: every existing test of the five other kinds passes with its assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the sync and race tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

DEC-0016 is the rule; DEC-0009 is how every entity is stored. The drive kind (MIS-0008) is the most recent kind added: follow how it was added across the model, the store and the CLI. Adding a variant to `EntityKind` breaks every exhaustive match on it: that is the point, give each its arm (NB-0046), and `touches` covers the three crates' sources for that reason only.

Choices made by the author:
- `stale` computed, not written: a dead process cannot write that it died.
- Three intervals before `stale`: one missed heartbeat is noise, three are a dead session.
- `host` is free text written by `run` (MIS-0021), not a machine identity.

Widened on 2026-11-25 after the coder stopped: `tests/store/group.rs`, only to add `EntityId::Session(_)` to its existing `unreachable!()` arm, with no assertion changed. If a change is needed outside `touches`, stop and say so in the report.
