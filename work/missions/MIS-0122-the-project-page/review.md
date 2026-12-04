# MIS-0122 review

Reviewer: fresh agent, branch `mis-0122`, head `a60e4c8` (base `7150e63`), lane `full`.

## Verdict

Amended after `a2a1fcd`: the human widened `touches` to `overview/screen.rs`, so the verdict is **not valid**, with `fix-brief-1.md` (items 1.1, this finding, and 1.2, the swallowed tracking-ref writes of note 1, promoted at the human's request).

Original verdict: **not valid, needs a human.** One blocking finding. Fixing it cleanly needs `crates/minifactory-cli/src/overview/screen.rs`, which is outside `touches`. A fix inside `touches` exists but has costs the human should weigh (see finding 1). No fix brief.

### Blocking finding 1: a project opened from `view --all` shows an empty Project page

Mission line (Scope): "A project opened from the selector or from `view --all` without a project drive opens as before, and its Project page shows the drive missing."

`Snapshot.project` is filled only by `Live` (`view.rs`). `view --all` opens a project through `Opened` (`overview/screen.rs`), which reads `view::model::read`, and that function leaves `project: None`. So pressing `0` there draws `Nothing here yet.`, and the warning line never appears. The coder's report says this.

Reproduction: I drove the head binary in a pty (`scratchpad/pty/drive.py`) with `projects.toml` naming one repository. Run 1 used a repository without `init`. Run 2 used the same repository after `minifactory init`. In each run I opened it from `view --all` with Enter and pressed `0`:

```
all 'Nothing here yet' True
all 'Project drive' False
all 'Configuration' False
```

Positive control: the same repository under `minifactory view` and `0` gives `'Project drive' True`, `'Configuration' True`, `'minifactory init' True`.

- Actor: normal use (`minifactory view --all`, Enter, `0`).
- In scope: the mission introduced the page and the sentence.
- Fix: in `Opened::read`, set `snapshot.project = Some(view::project::read(&store, agent))`, with `agent` resolved as `Live` resolves it. That is about five lines in `overview/screen.rs`, outside `touches`. The in-`touches` route would fill `project` inside `view::model::read`. But `status` and the overview's list call `model::read` for every project at every refresh, so they would all evaluate rules and list refs for nothing. The human should choose: widen `touches` to `overview/screen.rs`, take the `model::read` route, or accept the gap.

### Chores

None.

## Checks (DEC-0093)

Case applied: the head `a60e4c8` differs from the recorded `d9bedb4` only by the mission folder (`git diff d9bedb4 a60e4c8 --stat`: four files under `work/missions/MIS-0122-the-project-page/`). `notes/checks.md` is complete: a full workspace run with 0 failures, plus fmt and clippy. The recorded run stands. Every cargo command below used at most 2 test threads.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test -p minifactory-store --test store -- sync::` | 59 passed, 22.78s |
| new store tests alone, 1 thread (`unsent`, `a_push_re`, `a_push_that`, `excludes_local_dir_is`, `the_content_of_a_cleaned_drive_is_never`) | 16 passed, 3.78s in total |
| `cargo test -p minifactory-cli --bin minifactory -- project` | 76 passed, 8.46s |
| `... -- readiness` | 10 passed, 0.15s |
| `... -- ledger` / `shell_tests` / `icons` / `theme` / `pacing` / `pages_tests` | 31 / 23 / 13 / 14 / 6 / 9 passed (20.3s, 21.3s, 3.1s, 6.0s, 4.4s, 0.9s for each group) |

No group of new tests takes over 10s, so no single new test can either. `--report-time` needs nightly.

Every touched file is inside `touches`. The mission folder is the only other change. `crates/minifactory-cli/tests` is unchanged. No dependency was added. Each milestone has a tests commit before its code commit.

## Checklist

| Line | Covering test |
| --- | --- |
| `Store::unsent` (no fetch, after sync, one write, four pushes, cleaned content, refused push) | `tests/store/sync.rs`: `unsent_lists_every_ref_of_a_clone_that_never_fetched`, `unsent_is_empty_after_a_sync_and_names_only_a_write_after_it`, `unsent_leaves_out_what_push_one_sent`, `..._push_session_sent_the_log_included`, `..._push_drive_sent`, `unsent_is_empty_after_a_push_and_names_a_write_after_it`, `the_content_of_a_cleaned_drive_is_never_unsent`, `a_push_refused_by_the_authority_leaves_the_tracking_refs_as_they_were`, `a_push_that_the_authority_refuses_as_stale_...` |
| `excludes_local_dir` | `excludes_local_dir_is_false_in_a_new_repository_and_true_after_the_exclusion` |
| Launch judgement | `run/tests.rs` `mod readiness` (10 tests) |
| `run --dry-run`, `rules check`, `init`, `sync` unchanged | `tests/cli/{run,rules,init,sync}.rs` unmodified, passing in the recorded run |
| Page after `init` vs without | `project_tests.rs` and `project_draw_tests.rs` (set-up, without-init and bare tests) |
| `checks.toml` cases | `project_tests.rs` `checks_*` |
| Rules and steward | `project_tests.rs` (two debts, `due after 2 more done`, `due now`, `running`, `no rules`, no schedule) |
| Warning line | `project_draw_tests.rs` (`one_unsent_write_names_the_page_on_row_4_on_every_page_and_over_a_ticket`, `no_authority_and_a_missing_steward_entry_read_so_and_count_two`, `with_no_fault_row_4_is_blank_and_the_entry_has_no_count`) |
| Keys | `project_draw_tests.rs` (`zero_shows_the_page_...`, `the_act_keys_and_enter_change_nothing_on_the_page`, `down_scrolls_...`, `the_key_line_and_the_help_name_zero_for_the_project`) |
| Selector | `a_project_opened_from_the_selector_shows_its_own_project_page` |
| fmt, clippy, workspace tests | `notes/checks.md` and the table above |
| Report maps lines | `report.md` |

## Full lane

**New tests on old code.** I used a worktree outside the repository with its own target directory, at each tests commit:

| Tests commit | Tests run | Result |
| --- | --- | --- |
| `76d5b87` | new store tests | 12 of 16 failed; the 4 that passed are the sync-only guards the coder names |
| `cffc86e` | `readiness` | 10 of 10 failed |
| `2c8cdca` | `project_tests` | 22 of 23 failed |
| `63b7cca` | `project_draw` | 11 of 14 failed |

Each tests commit compiles alone.

**Mutants of the store change (at `d9bedb4`).**
- With `record_sent` and `record_deleted` turned into no-ops, 9 new store tests fail. Among them: after `sync`, after each of the four pushes, and the deletion of cleaned content.
- With `landed` returning nothing, so that `sync` records nothing, 3 tests fail, including `unsent_is_empty_after_a_sync_and_names_only_a_write_after_it`.

So the tests do pin the recording, including the porcelain parsing of `sync`'s pattern push.

**Porcelain.** On git 2.43, `git push --atomic --porcelain` of a pattern prints refs that are already up to date as `=` lines. `landed` counts them as sent, which is correct.

**Concurrency attack.** A scratch crate (`scratchpad/attack-0122`) depends on the store by path and uses a real bare authority and two clones. In clone A, one thread loops on `allocate` and `push` while another thread loops on `sync`. In clone C, a thread loops on `allocate` of another counter and `sync`. This runs for 10s. Every 250ms the crate checks that each tracking ref of A holds an object the authority's ref contains (`merge-base --is-ancestor`): a recorded ref must never claim what the authority does not hold.

I ran the attack five times: 14 to 33s each, 278 to 594 calls, 10 to 132 refused. Results in every run:
- 0 violations.
- After a final quiet sync, `unsent` is `[]` and A's tracking refs equal the authority's refs.
- One write then shows only `refs/minifactory/counters/missions`, and a push brings it back to `[]`.

Misuse: `unsent("nosuch")` and `unsent("../x")` list every ref and do not fail.

**Changed existing tests.** The changes to `ledger_tests.rs`, `ledger_draw_tests.rs`, `shell_tests.rs`, `icons_tests.rs`, `theme_tests.rs`, `pacing_tests.rs` and `pages_tests.rs` add `Project` and `0` as the mission's "Tests this mission makes false" asks. `zero_over_a_ticket_does_nothing_and_the_tickets_stay` was removed because the checklist now asks that `0` close the ticket. No assertion was weakened beyond that.

**Bypass.** `unsent` and the recording are reached only through the five pushes. `record_*` are private. I found no second path that writes tracking refs apart from the fetch.

**The coder's workarounds outside `touches`.**
- Check names re-read from the file: `checks::parse` uses `deny_unknown_fields` on `[[check]]` and keeps `name` unchanged, so re-reading `check[].name` after a successful parse gives the same names. This is faithful. It is a note for an accessor.
- `Failure` fields read through `json_value`: `why` is always a string and `fix` is null or a string, so the values are exact. The `also` field is dropped, which is a note.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0122 review 1, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "d9bedb4"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`record_sent` and `record_deleted` discard the result of `transact` and `delete_refs` with `match ... { Ok(()) | Err(_) => {} }`. This is the `let _ =` on a fallible result that CLAUDE.md forbids, written another way, and it appears twice. The doc comment gives the reason: the push is done, and an unrecorded ref only reads as unsent. That is acceptable as the rule's one-time exception, but the reviewer of the rule should know.

A later mission could log the failure or return it as a warning. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0122 review 1, note 2"
file = "crates/minifactory-cli/src/view/project.rs"
commit = "d9bedb4"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The Project page re-reads check names from `checks.toml` with its own TOML walk, because `Check.name` is private to `checks.rs`. It also reads a `Failure`'s why and fix through `json_value()`, dropping `also`. Both agree with the parser today. A change to the format of `checks.toml` or of `Failure` would silently diverge from the page.

Add `Check::name()` and `Failure::why()`/`fix()` accessors and use them. Small.
```

## Notebook upkeep

No open note on the files this mission touched came to my attention.
