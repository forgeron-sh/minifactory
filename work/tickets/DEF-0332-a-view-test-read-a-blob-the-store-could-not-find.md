+++
id = "DEF-0332"
type = "DEF"
title = "view::selector_tests::without_a_projects_file_the_list_has_the_starting_repository_and_one_line_naming_the_fil…"
status = "triage"
priority = ""
source = "NB-0332, orchestrator, CI on 9d400e4"
closed_by = ""
+++

## What

`view::selector_tests::without_a_projects_file_the_list_has_the_starting_repository_and_one_line_naming_the_file` failed once in the CI job `core` on 9d400e4 (run 47084860710): the read of `goto` in `act_tests.rs:131`, after a first `play_live` on the same fixture, got `cannot orchestrate: cannot read the missions` / `cannot read a blob: An object with id 13ff84ac… could not be found`. It passed 30 times in a row locally (the whole `selector_tests` module). A store read that cannot find an object it just listed points at the object database seen while something else writes or packs the same repository, which would be a product defect, not a test one; a later mission runs it under load and finds what wrote.

## Where

- Note: `work/archive/notebook/NB-0332-a-view-test-read-a-blob-the-store-could-not-find.md` (kind `defect`)
- File: crates/minifactory-cli/src/view/selector_tests.rs
- Commit: 9d400e4
- Actor: normal use
- Evidence: seen once
- Disposition: none
