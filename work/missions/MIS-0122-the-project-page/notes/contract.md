# MIS-0122 contract

One row per checklist line; variants listed where the text ranges over several.

| Requirement | Variants | Test (file) | Guards a change |
| --- | --- | --- | --- |
| `Store::unsent`: every ref with no fetch; none after `sync`; only the written ref after one write; none after `push_one`, `push_session`, `push_drive`, `push`; never a cleaned drive's content; a refused push leaves tracking refs | never fetched, after sync, nothing new to send, after a fetch, four pushes, a refusal by hook and as stale, cleaned drive, deletion of cleaned content | `store/tests/store/sync.rs`: the `unsent_*`, `a_push_*`, `the_content_of_a_cleaned_drive_is_never_unsent` tests | no |
| `Store::excludes_local_dir` false, true after `exclude_local_dir`, writes nothing | new repo, after | `sync.rs`: `excludes_local_dir_is_false_in_a_new_repository_and_true_after_the_exclusion` | no |
| Launch judgement per role | no file, unparsable, in tree, unplaceable, no `[models]`, each entry, each missing entry alone, by-difficulty reviewer, steward as a table | `run/tests.rs` `mod readiness` (10 tests) | no |
| `run --dry-run`, `rules check`, `init`, `sync` unchanged | | `tests/cli/{run,rules,init,sync}.rs` unmodified | yes |
| Page after init vs without init | drive, rules, exclusion, authority, unsent; bare repository | `view/project_tests.rs`, `view/project_draw_tests.rs` | no |
| checks.toml | missing, untracked, tracked, two checks, refused | `project_tests.rs`: `checks_*` | no |
| Rules and steward lines | two debts, nothing now, alert, question, due after 2, due now, running, no rules, no schedule | `project_tests.rs`: rules and steward tests | no |
| Warning line | one unsent on Home, Inbox, Missions, Settings, ticket; no authority +1; blank | `project_draw_tests.rs` | no |
| Keys | `0` from Home, Missions, ticket; act keys inert; scroll at 80x20; key line; help | `project_draw_tests.rs` | no |
| Selector project | own page | `project_draw_tests.rs`: `a_project_opened_from_the_selector_shows_its_own_project_page` | no |
| Existing tests that `0` makes false | `from_key('0')`, `0` over a ticket, sidebar order, PAGES lists | `ledger_tests.rs`, `shell_tests.rs`, `ledger_draw_tests.rs`, `icons_tests.rs`, `theme_tests.rs`, `pacing_tests.rs`, `pages_tests.rs` | yes |
