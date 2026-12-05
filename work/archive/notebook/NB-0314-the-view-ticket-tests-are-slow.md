+++
id = "NB-0314"
status = "open"
source = "MIS-0102 review 1, note 4 (reported by the coder)"
file = "crates/minifactory-cli/src/view/ticket_tests.rs"
commit = "a18b38a"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The cli unit tests took 346 s in my workspace run; the view's ticket tests are a large part of it, and `acts_from_a_ticket_write_what_the_pages_write` builds 16 stores. Slow suites push agents to filter tests and miss failures.

A later mission shares one store per act between page and ticket runs, or snapshots a seeded store once and copies it. Small.
