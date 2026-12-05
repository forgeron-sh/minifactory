# MIS-0260 report

## What was found

`report.rs` already sent its event through the spool when a server is named, since MIS-0225 (`Sink::append` on a `Spool`, then `close`), with the same envelope and scrub as the local path. The no-server branch still writes the local warehouse. Only the proof was missing, so this mission adds the test and changes no source.

## Differences from the mission text

- The mission says the event "reaches the server when it returns". The CLI does not send the spool (`events/send.rs`: the server's own runner does), so the test shows the event waiting in the spool, closed and whole, and the sending path stays covered by the MIS-0175 tests.
- The mission file moved from `draft` to `ready`, as asked.

## Checklist

- Server named and away, half proven: the event waits in the spool and the command exits 0 (the CLI has no sender of its own, the server's runner sends). The half "then reaches the server" is covered only by the MIS-0175 tests (`events_wait_in_the_spool_while_the_server_is_away_and_arrive_when_it_returns`, `a_batch_sent_twice_is_stored_once_even_across_a_restart`), not by a `report` test. Test: `a_report_with_a_server_named_and_away_waits_in_the_spool_and_exits_zero` (`cargo test -p minifactory-cli --test report`): exit 0, empty stderr, one closed file under `spool/<slug>`, nothing in the local warehouse.
- No server named, local write unchanged: `a_valid_report_writes_one_event_of_the_report_source`, passing.
- `cargo fmt` clean; `cargo test -p minifactory-cli --test report` output: `running 4 tests ... test result: ok. 4 passed; 0 failed`. Clippy and the full suite are left to CI.
- Touches: none widened.

## Tests removed

None.
