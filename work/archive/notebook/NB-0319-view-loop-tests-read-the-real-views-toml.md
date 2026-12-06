+++
id = "NB-0319"
status = "open"
source = "MIS-0103 review 1, note 1"
file = "crates/minifactory-cli/src/overview/screen.rs"
commit = "f4939e0"
kind = "defect"
actor = "developer"
evidence = "reproduced"
disposition = "none"
+++

`World::saved_views` defaults to the real environment, so any loop test that uses a world without an override reads the developer's real `views.toml`. With an unparseable file in `XDG_CONFIG_HOME`, `overview::screen_tests::an_opened_project_draws_no_selector_and_its_key_line_says_q_back` fails, because the refusal line replaces the key line. CI has no such file. Cheap fix, outside MIS-0103's touches: `Opened` and the test worlds return `SavedViews::none()` or an in-memory value.
