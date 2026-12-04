+++
id = "NB-0332"
status = "open"
source = "orchestrator, CI on 9d400e4"
file = "crates/minifactory-cli/src/view/selector_tests.rs"
commit = "9d400e4"
kind = "defect"
actor = "normal use"
evidence = "seen once"
disposition = "none"
+++

`view::selector_tests::without_a_projects_file_the_list_has_the_starting_repository_and_one_line_naming_the_file` failed once in the CI job `core` on 9d400e4 (run 47084860710): the read of `goto` in `act_tests.rs:131`, after a first `play_live` on the same fixture, got `cannot orchestrate: cannot read the missions` / `cannot read a blob: An object with id 13ff84ac… could not be found`. It passed 30 times in a row locally (the whole `selector_tests` module). A store read that cannot find an object it just listed points at the object database seen while something else writes or packs the same repository, which would be a product defect, not a test one; a later mission runs it under load and finds what wrote.
