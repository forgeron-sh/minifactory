+++
id = "NB-0312"
status = "open"
source = "MIS-0102 review 1, note 2"
file = "crates/minifactory-cli/src/overview/screen_tests.rs"
commit = "a18b38a"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

MIS-0102 removed the view's detail screen but its `touches` left out `overview/screen_tests.rs`, whose test `a_detail_opened_in_a_project_…` asserted that screen's text. The coder had to edit it to keep the workspace green. The new assertions keep the test's subject. Same pattern as NB-0300 for MIS-0100: a mission that removes a screen should list the tests of the screens that open it.

Nothing to fix in code; an author's check when writing `touches`.
