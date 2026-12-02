+++
id = "DEC-0066"
title = "A test has a time budget: a test never waits out a product delay, it shortens the delay"
status = "accepted"
kind = "process"
+++

## Context

`--report-time` on every test binary, 2026-12-02, 4-core container:

- 2 tests take 130 s each, alone or together: `run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code` and `run_push::a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end`. Their fake ssh authority sleeps 60 s per connection, and it is set before `init --authority`, which contacts the authority twice since MIS-0090 (measured: `init` with a 3-second transport takes 6 s). 120 s of each test is spent in `init`, before the behaviour under test starts. Six other tests pay the same, with 3, 6 and 8 s transports (the spike of MIS-0106 found two helpers, `with_ssh_authority` and `with_slow_authority`).
- 8 store tests take 10 s or more, most of them by waiting the store lock's fixed 10-second wait (`LOCK_WAIT`) to prove a refusal.
- In all, 33 tests take 10 s or more and account for 788 s of the 1 907 s of a full run.

## Choice

- A test finishes in under 10 s on the 4-core container with no other build running.
- A test that proves a behaviour bounded by a product delay (a lock wait, a push deadline, a timeout) sets that delay short through a value the test passes in (a store setting, a command-line option the product already has, a short fake transport). It does not wait out the product's default.
- Setup that contacts a fake authority uses a fast transport; the slow transport is set after the setup, just before the step under test.
- A test of a default value checks the value, not by waiting it out.
- A test over budget may stay when its mission or the review names why; it is listed in the review.
- The reviewer measures the tests a mission adds (`--report-time` on the binary with a filter, or the time the runner prints) and writes a finding for each one over budget with no reason given.

## Consequences

- MIS-0106 moves the slow transports after `init` in the CLI tests; MIS-0107 makes the store's lock wait a setting the store tests shorten.
- `review-mission` gains the budget check (MIS-0111).
- The 10-second product defaults do not change.
- Expected effect: about 280 s less CPU from MIS-0106 and about 70 s from MIS-0107 per full run, and the end-to-end binary's wall time no longer bounded by two 130-second tests.
