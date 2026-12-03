# Contract, MIS-0116

One row per checklist line; the variant list and the test that proves it.

| # | Requirement | Variants | Test (file) |
|---|---|---|---|
| M1a | `Failure` with `also`: human `→` line, plain `; also:`, both JSON forms `"also"` only when set | 3 forms x (with, without) | `failure.rs` unit tests |
| M1b | pure refusal fn in `init.rs`, exit 1 | no repository / no project drive x listed / not listed | `init.rs` unit tests |
| M2 | bare, stdout not a terminal: help == `--help`, exit 0, stderr empty, store unread | configured project, git repo without init, outside any repo, `MINIFACTORY_ROLE=coder` | `tests/cli/help.rs` |
| M2b | `--json` alone: help, exit 0 | pipe (terminal case: shares the same branch, `json` checked before the terminal) | `tests/cli/help.rs` |
| M2c | unknown command / option still exit 2, `invalid command line`, fix `minifactory --help` | command, option | `help.rs` + existing `errors.rs`, `exit_codes.rs` |
| M3 | on a terminal bare and `view` go through `init::open_project` | bare after init (q -> 0); bare and view without init; bare outside a repo; projects.toml one project / none / invalid TOML; plain form | `tests/cli/view.rs` pty module |
| M3b | `view` on a pipe still refuses for the terminal first | inside, outside a repo | existing `view.rs` tests |
| M4a | `view` help names the pages, says bare opens it, drops "what is queued and what was done" | Home..Questions, Project, Settings | `help.rs` |
| M4b | `instructions --help` has steward; `init --help` and `--help` init line name project drive and rules.toml | 3 places | `help.rs` |
| M4c | `notebook` without drive: one line, exit 0, no `drive create`; JSON unchanged | plain, human (non-JSON forms), JSON | `notebook.rs` |
| M4d | docs rows | `minifactory` row, two `notebook` rows | `git grep` |

Rulings:
- Bare with `--json` or a JSON form from the environment prints the help whatever the terminal (`json` is computed once in `run`).
- The help for bare is produced by parsing `--help` with the same command, so it is byte for byte what `--help` prints.
