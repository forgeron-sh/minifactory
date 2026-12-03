# Notes, MIS-0114
- M1: tests commit then code commit; 165 pass in exit_codes, read, diff, create, initiatives, questions modules.
- ruling: `list <kind> --mission MIS` checks the mission exists for every kind that links to one.
- ruling: `--state closed` on list questions stays exit 1 (it is a Failure today).
- `empty directory` is already refused by `content_hash` ("it holds no file"); M3 test guards preserved behaviour.
- next: M2.
- M2: done; 63 pass (run dry-run, merge, orchestrate modules). NB-0195 closed.
- next: M3.
