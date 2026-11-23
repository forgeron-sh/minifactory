+++
id = "MIS-0009"
title = "Find why the store lock test fails in CI, and make it reliable"
status = "ready"
lane = "light"
difficulty = "medium"
model = "opus"
decided = ["DEC-0006", "DEC-0009"]
context = ["CLAUDE.md", "work/notebook/NB-0032-the-store-lock-test-is-flaky-in-ci.md", "work/missions/MIS-0005-store-hardening/mission.md", "work/missions/MIS-0005-store-hardening/review-2.md"]
touches = ["crates/minifactory-store/**", "Cargo.lock"]
drives = []
+++

## Objective

`lock::a_push_during_group_writes_never_sends_part_of_a_group` in `crates/minifactory-store/tests/store/lock.rs` fails in CI in about two runs out of three, with `Rejected { command: "push", reason: "fatal: the remote end hung up unexpectedly; error: failed to push some refs" }` at the `store.push("origin").unwrap()` of the pusher thread, and passes on a re-run. It never failed in five local runs of MIS-0005 and MIS-0007. Find the cause, then make the test reliable without weakening what it guards: that a push never sends part of a group.

The cause may be the test (the pusher unwrapping a push that the authority rightly refuses while the writer moves refs, or the authority being read while it receives), or the store (a push that fails on a transient lock of the authority, or a window between the group write and the push). Decide which by reproducing it: run the test in a loop on the machine, with the CPU loaded and with `GIT_TRACE=1`, and read the authority's side. If the store is at fault, fix the store with a test that fails before the fix. If the test is at fault, the pusher treats only a refusal that git documents as transient (a stale compare-and-swap) as a retry, and every other error still fails the test.

## Milestones

1. **Reproduce and name the cause.** A written account of what happens, with the git trace of one failing run, in the report. No code change before the cause is known.
2. **The fix, tests first.** A test that fails for the named cause before the fix, then the fix inside the touches. The existing test keeps every assertion.
3. **Prove it.** The store tests pass thirty runs in a row on the machine under load, and the report gives the count.

## Checklist

- [ ] The report names the cause with evidence from a failing run.
- [ ] A new or changed test fails before the fix and passes after, or the report says why the cause cannot be tested apart.
- [ ] Every assertion of `a_push_during_group_writes_never_sends_part_of_a_group` is kept, and the `half_group` check still runs against every state the authority was left in.
- [ ] Thirty runs of `cargo test -p minifactory-store` in a row pass.
- [ ] `fmt`, `clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.

## Notes for the coder

Stay inside `crates/minifactory-store/**`. Do not skip, ignore or retry-until-green the test: the goal is to understand it. If the cause is in git itself, say so in the report and do not work around it silently.
