# MIS-0169 report

This slice adds the order in which a runner asks the projects of its machine for a job. It does not start `runner start`: the process that claims, runs and returns leases is MIS-0170, which calls this order.

`runner/order.rs` holds `Rotation`, a smooth weighted round robin over projects. Each call credits every project that has work with its priority, asks the richest, and charges it the total. A project of priority p is asked p times for each time one of priority 1 is asked, the highest priority is asked first, and a project without work is skipped. It is deterministic, so no seed is needed and the checklist's count is exact. `projects_of` lists the projects a pool may serve, every project unless one names its `pools`. The ceiling on leases per pool and account is the existing `Slots` of MIS-0243, whose tests still pass.

`runner.rs` existed but was never declared in `main.rs`, so its tests had never run. `mod runner;` is added; they pass. Its items are marked `expect(dead_code)` outside tests until MIS-0170 calls them.

The server already records the machine, its pools and their slots on every claim (`register_pools` in `writer/jobs.rs`, MIS-0244), so this slice adds nothing there. Heartbeat registration belongs with MIS-0170, which sends them.

Touches: Ely authorised widening touches (message of 2026-12-05 21:43 UTC). The slice stayed inside the listed ones, `main.rs` included.

## Checklist

- 110 claims, priorities 10 and 1: `runner::order::tests::two_projects_of_priority_10_and_1_are_asked_100_and_10_times_over_110_claims`, 100 and 10 exactly.
- Gates: `cargo fmt` and `cargo test -p minifactory-cli runner::` (9 passed) run locally. Clippy and the workspace suite are left to CI, per the project method.

## Tests removed

None.
