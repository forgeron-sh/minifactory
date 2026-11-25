# Contract, milestone 2

| Requirement | Variants | Test (tests/cli/notebook.rs) |
| --- | --- | --- |
| Reads the last save of the drive named `notebook`, as the caller's role | human, reader role | `open_notes_by_default_and_all_adds_fixed_and_obsolete` (human), `a_reader_restricted_notebook_refuses_a_role_outside_its_readers` (reader allowed) |
| One line per note in path order: id, status, file, first line of text; `--json` the same fields | text and JSON | default/all test compares both |
| Default: only `open` | open listed; fixed, obsolete absent | default/all test |
| `--all` adds fixed and obsolete | | default/all test |
| Unreadable: another status, no status, no front matter, no `file`, unparseable TOML | each, in default, `--all` and `--for` | `unreadable_notes_are_listed_in_every_mode` |
| `--for` keeps notes whose `file` matches a touch | one match among several | `for_a_mission_keeps_the_notes_its_touches_match` |
| `--for` keeps unreadable notes | | same, and unreadable test |
| `--for` on a mission without touches: one line, every note | | `for_a_mission_without_touches_says_so_and_lists_every_open_note` |
| No drive named `notebook`: one line, exit 0 | | `no_notebook_drive_says_how_to_create_it` |
| Role outside readers: one line, exit 1 | refused role; allowed role | `a_reader_restricted_notebook_refuses_a_role_outside_its_readers` |
| Writes nothing | every run in this file | `state_of` compared around each run by the helper |

Rulings
- The last save is the one `diff` reads by default: save N of `drive_history`. A notebook never saved lists no note, one line says so.
- Several drives named `notebook`: the one with the lowest identifier is used, silently; the mission does not say, and DEC-0005 names one notebook.
- `--for` with an unknown mission fails with one line, as `show` does.
- First line of text: the first non-empty line after the closing `+++`.
- An `open` note without `file` is unreadable (`file` is required by DEC-0005).
