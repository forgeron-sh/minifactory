# MIS-0043 contract

Rulings: unreadable JSON entries have null counts; a top-level key other than `projects` is refused like an unknown entry key; `Path::is_absolute` judges a project path (a host path); a root path with no last component is named by its whole text; Ctrl-C is caught in `view::event_loop` before `App::press` so `app.rs` press is untouched; the detail re-opens the store from the directory the Snapshot keeps (`Store` is not Clone).

## M1 projects file (overview/projects.rs tests)
- location Unix XDG / HOME-only / Windows APPDATA, exact paths (also Windows form on any host, `\`).
- valid two projects, one named one default, file order.
- refusals, each one Failure line naming the file: missing (names path + example), no project, relative path, unknown key (entry and top level), duplicate name (given/default, names both paths), invalid TOML.
## M2 model + printed overview (overview/model tests, tests/cli/overview.rs)
- one line per project, text format with/without strays; unreadable text; JSON fields; missing path / outside repo / store that fails to read each unreadable and others kept; no store from cwd (run outside a repo); refusals through the binary; refs + files identical before/after (projects and config dir).
## M3 detail in own store (view/tests.rs)
- detail of mission and question read while cwd is another repo equals board_in/show_in; existing tests keep assertions (call signature only).
## M4 screen (overview/screen tests)
- drawn lines w/ unreadable; Enter/header/q back/q out; Ctrl-C+Ctrl-C, Ctrl-C+y, Ctrl-C+Esc at overview and in project; Enter on unreadable; all act keys with refs identical; error while open; signal exit code + terminal restored; detail in non-cwd project shows its board; `view` alone quits on one Ctrl-C (existing tests).
