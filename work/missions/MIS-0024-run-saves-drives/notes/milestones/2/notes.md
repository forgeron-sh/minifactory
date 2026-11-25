status: done
tests commit: 127f29d, order check reworked in 65b07d7; code commit: 4e42afb (9 of 11 new end-to-end tests fail on 8447080 for want of a save; the no-drive and dry-run tests pass there, guarding preserved behaviour)
tests: 24 of tests/cli/run_sessions.rs pass
ruling: the warning of a refused or failed save is keyed by drive and the failure's text, printed with run's other warnings when it ends
ruling: a push follows a scan's saves only when one wrote a commit; the end write's push carries whatever a failed push left
ruling: a folder that cannot be listed gives one warning per drive and cause, and is judged again at the next scan
ruling: the end save happens inside Recorder::end, which every ending path after the session's creation calls (deadline refusal, spawn or wait failure, exit, timeout, interrupt)
next: none, report written
