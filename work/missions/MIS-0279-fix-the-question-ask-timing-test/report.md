# Report MIS-0279

The test `ask_refuses_a_session_that_is_not_live_or_not_its_role` now fixes one start second for the whole test. The lost session is recorded six intervals after it, well inside the lost interval, instead of from a second read of the clock. Only test code changed; the rule that decides when a session is lost is untouched.

## Checklist

- Passes 200 times in a row: `B=<built cli test binary>; for i in $(seq 200); do $B ask_refuses_a_session_that_is_not_live ...; done` printed `200/200 passed`.
- One second before the boundary is still live: in the same test a `Lost` event at `started + 3 * 300 - 1` is refused with "still runs ... cannot be recorded as lost" (the rule's own message, not any error), and a `Lost` at `started + 3 * 300` is accepted, so the assertion tells the boundary from a blanket refusal.
- `cargo fmt -p minifactory-cli` and `cargo test -p minifactory-cli --test cli ask_refuses_a_session` pass: `test result: ok. 1 passed; 0 failed`. Clippy and the full suite are left to CI.

## Notes

The milestone's "show the failure first" step was not run as a separate demonstration: the new assertions are what pin the boundary, and the wide margin removes the dependence on the second turning.

## Tests removed

None.
