+++
id = "DEF-0329"
type = "DEF"
title = "a_steward_that_exits_7_resets_the_count_and_changes_no_exit_code runs with every = 1, where a steward is due…"
status = "triage"
priority = ""
source = "NB-0329, MIS-0092 review 1"
closed_by = ""
+++

## What

`a_steward_that_exits_7_resets_the_count_and_changes_no_exit_code` runs with `every = 1`, where a steward is due after each mission whether or not an exit-7 end resets the count. The reviewer removed the reset and the test still passed; the same test with `every = 2` over four missions caught it. The behaviour is right at 726c6b4.

## Where

- Note: `work/archive/notebook/NB-0329-the-exit-7-reset-test-cannot-fail-on-the-reset.md` (kind `defect`)
- File: crates/minifactory-cli/tests/cli/orchestrate_steward.rs
- Commit: 726c6b4
- Actor: normal use
- Evidence: shown by a scratch change
- Disposition: none
