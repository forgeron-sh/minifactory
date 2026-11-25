status: closed
tests commit: 99efd10   code commit: ede90ae   lint fix: 9437cf9 (test type alias, setup only)
counts: 9 new end-to-end tests; 8 fail before the command (unrecognized subcommand), 9 pass after
surprise: `search_writes_nothing` passes before the command exists; expected, it guards preserved behaviour (nothing written)
ruling: `kind` in JSON is `EntityKind::as_str()` ("fix item"), as `show` prints it
ruling: drive content refs (`verify_contents`) are not reported by search; Scope excludes drive contents
next: none; report written
