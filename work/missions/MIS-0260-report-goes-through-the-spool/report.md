# MIS-0260 report

## What was found

`report.rs` already sent its event through the spool when a server is named, since MIS-0225 (`Sink::append` on a `Spool`, then `close`), with the same envelope and scrub as the local path. The no-server branch still writes the local warehouse. Only the proof was missing, so this mission adds the test and changes no source.

## Differences from the mission text

- The mission says the event "reaches the server when it returns". The CLI does not send the spool (`events/send.rs`: the server's own runner does), so the test shows the event waiting in the spool, closed and whole, and the sending path stays covered by the MIS-0175 tests.
- The mission file moved from `draft` to `ready`, as asked.

## Checklist

- Server named and away: `a_report_with_a_server_named_and_away_waits_in_the_spool_and_exits_zero` (`cargo test -p minifactory-cli --test report`): exit 0, empty stderr, one closed file under `spool/<slug>`, nothing in the local warehouse.
- No server named, local write unchanged: `a_valid_report_writes_one_event_of_the_report_source`, passing.
- `cargo fmt` clean; the `report` tests of `minifactory-cli` pass (4 of 4). Clippy and the full suite are left to CI.
- Touches: none widened.

## Tests removed

None.
