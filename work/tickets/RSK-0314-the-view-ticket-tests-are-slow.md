+++
id = "RSK-0314"
type = "RSK"
title = "The cli unit tests took 346 s in my workspace run; the view's ticket tests are a large part of it, and…"
status = "triage"
priority = ""
source = "NB-0314, MIS-0102 review 1, note 4 (reported by the coder)"
closed_by = ""
+++

## What

The cli unit tests took 346 s in my workspace run; the view's ticket tests are a large part of it, and `acts_from_a_ticket_write_what_the_pages_write` builds 16 stores. Slow suites push agents to filter tests and miss failures.

A later mission shares one store per act between page and ticket runs, or snapshots a seeded store once and copies it. Small.

## Where

- Note: `work/archive/notebook/NB-0314-the-view-ticket-tests-are-slow.md` (kind `risk`)
- File: crates/minifactory-cli/src/view/ticket_tests.rs
- Commit: a18b38a
- Actor: normal use
- Evidence: reproduced
- Disposition: none
