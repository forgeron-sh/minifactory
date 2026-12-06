# Report MIS-0279

The test `ask_refuses_a_session_that_is_not_live_or_not_its_role` now fixes one start second for the whole test. The lost session is recorded six intervals after it, well inside the lost interval, instead of exactly on the boundary measured from a second read of the clock. No non-test code changed.

## Checklist

- Passes 200 times in a row: running the built test binary 200 times printed `200/200 passed`.
- One second before the boundary is still live: in the same test, a `Lost` event at `started + 3 * 300 - 1` is refused by the store (`assert!(early.is_err())`).
- `cargo fmt -p minifactory-cli` and `cargo test -p minifactory-cli --test cli ask_refuses_a_session` pass: `1 passed; 0 failed`.

## Tests removed

None.
