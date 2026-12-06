+++
id = "DEF-0319"
type = "DEF"
title = "World::saved_views defaults to the real environment, so any loop test that uses a world without an override…"
status = "triage"
priority = ""
source = "NB-0319, MIS-0103 review 1, note 1"
closed_by = ""
+++

## What

`World::saved_views` defaults to the real environment, so any loop test that uses a world without an override reads the developer's real `views.toml`. With an unparseable file in `XDG_CONFIG_HOME`, `overview::screen_tests::an_opened_project_draws_no_selector_and_its_key_line_says_q_back` fails, because the refusal line replaces the key line. CI has no such file. Cheap fix, outside MIS-0103's touches: `Opened` and the test worlds return `SavedViews::none()` or an in-memory value.

## Where

- Note: `work/archive/notebook/NB-0319-view-loop-tests-read-the-real-views-toml.md` (kind `defect`)
- File: crates/minifactory-cli/src/overview/screen.rs
- Commit: f4939e0
- Actor: developer
- Evidence: reproduced
- Disposition: none
