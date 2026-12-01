# Fix brief 1 for MIS-0065

Mission MIS-0065, reviewed commit `ba0bfa4`, round 1 of 3. Items in working order: one.

Everything not listed here is a note in the notebook and is not to be touched in this round. Keep every existing assertion.

### Item 1.1: Make the `view` header count missions like `status`

- **Blocks because:** milestone 1: "counted as running in `status` and `view --all`... One function decides it, used by all three."
- **Evidence:** at `ba0bfa4`, one store with MIS-0004 running with two live sessions plus MIS-0001 (review, live session) and MIS-0003 (review, no session): `minifactory status` prints `running 3`; `view --all` header `● 3 running`; `view` header (pty, 80x24) `● 4 running` (`view/draw.rs:77`, `count(Section::Running)` counts rows).
- **Actor:** anyone running `view` where one mission has two live or stale sessions (concurrent `run`, crash and relaunch).
- **Expected:** on any store, the running count in the header of `view`, in the header of `view --all` and in `status` is the same number, `Snapshot::running_count`; a mission with several live sessions counts once, whether the sessions are live or stale.
- **Scope:** `crates/minifactory-cli/src/view/draw.rs`, `view/model.rs`, `view/*_tests.rs`, `view/tests.rs`, `tests/cli/view.rs`, `tests/cli/status.rs`.
- **Proof of done:** tests first, failing at `ba0bfa4`: (a) a snapshot with one mission and two live sessions: header says `1 running`; (b) same with one live and one stale session; (c) a store with a mix (live session, review without session, two sessions on one mission): the number in the `view` header equals `running` of `status --json`. Commands: `cargo test -p minifactory-cli view`, `cargo test -p minifactory-cli --test cli status`, clippy and fmt.
- **Non-goals:** the section title `RUNNING · N` may keep counting rows (N5); a running orphan under NEEDS YOU (N2); a done mission in QUEUED and DONE (N4).
- **Depends on:** none.
