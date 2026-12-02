# Contract, milestone 1

| requirement | variants | test or proof |
|---|---|---|
| SIGINT sent with `rustix::process::kill_process` | one call site | `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130` |
| a round whose second-check marker existed before the signal is skipped and counted apart | marker read before the signal; summary says second interrupted while the marker exists (ruling, see report) | same test; forced-marker scratch run |
| other rounds assert 130, `interrupted`, no second start, no later check | each of the four | same test; guards-removed scratch run |
| fewer than five counted rounds fails with the count | forced marker | scratch run |
| checklist: loaded series, guards removed, under 10 s, final checks | n/a | report |
