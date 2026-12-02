# MIS-0090 review 1

Reviewed head: f9756e5. The coder's work is 32248ca..f9756e5, and the code is final at 661ff4d. 97077d3 and 32248ca add the MIS-0091 and MIS-0096 drafts and are not reviewed. Lane full, difficulty high.

**Verdict: not valid, needs a human.** There is one blocking finding. Its fix is a choice that the mission kept for a human, so this review has no fix brief. No chore.

**Blocking finding 1: `init`'s fetch takes the sync report away from a clone that joins later.** `init` now runs `Store::fetch`, which forwards every ref the authority holds, and then discards the `Fetched` report. `Store::report` (`transport.rs`) flags tampered refs, content that cannot be restored and boards that cannot be read, but only for refs forwarded by that same fetch. The refs are already forwarded by `init`, so the clone's first `sync` forwards nothing and reports nothing. No command ever tells that clone what was flagged.

- **Mission line.** The Notes say: "If `Store::fetch` in `init` changes what an existing `sync` test sees beyond kind (3), stop and say why." Three existing tests saw this change: `boundary::sync_carries_a_drive_to_a_second_clone_whose_restore_equals_it`, `boundary::sync_reports_content_that_cannot_be_restored` and `logs::a_clone_that_synced_reads_the_log_of_a_session_run_in_another_clone`. The coder did not stop. Instead, each test now runs the second clone's `init` earlier (report, ruling 5). The assertions are unchanged, so the checklist line "assertions unchanged" holds read literally. But the second test exists to show `sync` reporting unrestorable content to a joining clone. In the order a joining clone actually follows, that report is now gone.
- **Reproduction.** I followed the setup of `sync_reports_content_that_cannot_be_restored` in its original order. Clone a runs `init`, `drive create`, then `sync`. Someone else writes a commit holding a binary `image.png` on the authority's content ref. Then clone b runs `init`, then `sync`.
  - The 661ff4d binary. `init` prints `init origin …`, `drive DRV-0001 kept project project` and the checks note. `sync` prints only `pushed origin`, and `sync --json` gives `"contents": []`.
  - The f4a7f7b CLI (built in the scratchpad). `sync` prints `fetched …` lines and then `content refs/minifactory/drive-content/DRV-0001 cannot be restored: … "image.png" holds a NUL byte …`.
- **Actor.** Normal use: a second developer clones the repository and runs `minifactory init`, then `minifactory sync`, after another hand or a broken tool has pushed a bad content commit or a tampered entity ref to the authority.
- **In scope.** The mission added the fetch. Fixing it within `touches` takes one of three choices that the mission did not make:
  - (a) `init` prints what its fetch flagged (tampered, content, board, refused, diverged), as `sync` does.
  - (b) `init` looks for a project drive in the authority's refs without forwarding them, which needs a new store function in `transport.rs`.
  - (c) Accept the lost report as a risk of the mission.

  The stop condition puts this choice with a human.

**The other questions from the launch message.**
- **Changed tests (1).** The three moved `init` calls are setup changes. Every assertion in them is unchanged, and their purpose holds in the new order. They do not exceed the mission's limit on changed assertions. The problem is what they hide (finding 1), not the edits themselves.
- **One ref transaction (2).** The store creates the session and its drive with one `transact` over two `prepare_append`. Under concurrency, nothing broke (see "Attacks").
- **`Recorder::save` skip (3).** It skips a drive only when three things hold: the marker holds no head, the folder walk succeeds, and `drive_changes(folder, None)` reports nothing. That walk is the same `read_folder` the save uses, with no limits and no filter, so any file, link, `.git` directory or other entry counts as a change. A folder that cannot be walked is not skipped, and the save then reports why it fails. So the skip cannot drop a drive with real content. It does change one thing: mission and initiative drives no longer get an empty first save (note 2).
- **Shifted existing tests (4).** All of them are within the three allowed kinds, plus setup changes (see "Changed existing tests").

## Checks at f9756e5

- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 0 failed, matching the report.

  | Suite | Passed |
  | --- | --- |
  | CLI unit tests | 519 |
  | CLI end to end | 912, 1 ignored |
  | model | 676 |
  | store | 401 |
  | doc tests | 1 and 2 |

- Non-root: I copied the test binaries to `/tmp` and ran them under `setpriv --reuid=65534 --regid=65534 --clear-groups`.
  - Store: 401 passed.
  - CLI `init:: race:: worktree:: read:: run_sessions:: clean:: run_resume:: orchestrate:: drive:: boundary::`: 218 passed.
- `git diff --name-only 32248ca f9756e5`: every file is in `touches` or in this mission's folder. Against f4a7f7b, the diff also lists the two drafts' `work/` files. No `Cargo.toml` change.
- Commit order: tests come before code at every milestone. The tests commits are e1231c8 (with stubs), a1d23df, 9ac1f26, 9a2cd4b and dbab4d3. The code commits are f391af2, 111b875, 5153826 and 661ff4d. Each tests commit compiles alone (`cargo test --workspace --no-run` with its own target directory and fresh mtimes).
- f391af2 changes the setup of the new store test `project_drive_fails_on_a_drive_ref_it_cannot_read`, and says so in its message. Its assertion is unchanged.
- I found none of the following in the added source: `unwrap`, `panic!`, `#[allow]`, `let _ =` on a fallible result. Scope tests use `==` or `!=` on one variant, where every other answer is "skip". That is within the `matches!` exception.
- `grep -n "project drive\|session drive" docs/getting-started.md` returns lines 24, 145, 270 and 277. Line 24 is the `init` paragraph and line 145 the `run` description. Both say what milestones 2 and 4 describe.

## Checklist

| Line | Covering test (read) | Holds |
| --- | --- | --- |
| `create_session_with_drive`: both refs, the refusals leave neither | `sessions.rs`: `a_session_and_its_drive_are_created_in_one_transaction`, `a_creation_that_is_refused_leaves_neither_ref` (8 wrong drives), `an_identifier_never_allocated_is_refused_and_leaves_neither_ref`, `a_session_ref_that_exists_stops_the_creation_and_stays_unchanged` | yes |
| `project_drive`, `session_drives` | `drives.rs`: the five `project_drive_*` and `session_drives_*` tests | yes |
| `push_drive` | `sync.rs`: `push_drive_sends_the_drive_ref_and_the_counter_and_no_other`, `push_drive_with_the_counter_moved_by_another_clone_fails_and_changes_nothing` | yes |
| `init` without an authority | `init.rs`: `init_creates_the_project_drive_right_after_its_own_line`, `init_json_gives_the_drive_and_a_null_drive_error`, `init_run_again_keeps_the_drive_and_creates_no_other`, `init_keeps_a_drive_stored_as_shared_and_a_project_drive_of_another_name`, `a_bare_repository_gets_its_project_drive` | yes |
| `init` with an authority: A, B, unreachable, refused | `init.rs`: `init_sends_the_drive_and_a_second_clone_keeps_it`, `an_unreachable_authority_creates_no_drive_and_init_still_exits_0`, `a_refused_push_leaves_the_drive_here_and_names_the_sync_that_sends_it` | yes |
| two `init` at once | `race.rs`: `two_init_at_once_leave_exactly_one_project_drive_and_one_says_kept` | yes |
| a session that writes nothing, and one that writes a file | `run_sessions.rs`: `a_session_that_writes_nothing_leaves_one_drive_of_its_scope_never_saved`, `a_file_the_agent_writes_in_its_drive_is_the_drives_last_save_under_its_role` | yes |
| a reviewer after a coder | `run_sessions.rs`: `a_later_session_finds_the_earlier_ones_drive_read_only_unwatched_and_unchanged` | yes |
| refused run, dry run, resume, orchestrate | `run_sessions.rs`: `a_refused_run_and_a_dry_run_allocate_no_drive_and_write_nothing`; `run_resume.rs`: `a_failed_resume_and_the_fresh_launch_after_it_each_have_their_own_drive`; `orchestrate.rs`: `each_session_the_orchestrator_launches_has_exactly_one_drive_naming_it` | yes |
| `drive clean` | `clean.rs`: `clean_skips_the_project_drive_and_a_running_missions_session_drive_then_cleans_it` | yes |
| `worktree` | `worktree.rs`: `an_add_restores_the_session_drives_of_the_mission_after_its_own`, `a_cleaned_session_drive_is_skipped_with_its_line`, `remove_is_refused_while_a_session_drive_holds_an_unsaved_file` | yes |
| `show <SES-ID>` | `read.rs`: `show_of_a_session_run_recorded_lists_its_drive_after_its_mission_link`, `show_of_a_session_written_through_the_store_without_a_drive_lists_none` | yes |
| Preserved behaviour | the whole suite, and the changed tests below | literally yes; see finding 1 |
| docs grep | the command above | yes |
| fmt, clippy, tests | above | yes |
| the report maps each line | `report.md` | yes |

## Full-lane steps

**New tests against the old code.** The old code is f4a7f7b, run with the tests of 661ff4d. For the CLI run it also has the store `src` of 661ff4d, because `orchestrate.rs` calls `Store::session_drives`. Each tree has its own build directory in the scratchpad.
- The 16 new store tests do not compile against the old store: the four functions are missing.
- 23 of the 27 new CLI tests fail. The four that pass are the guards the report names: `a_refused_run_and_a_dry_run_allocate_no_drive_and_write_nothing`, `a_session_drive_the_mission_declares_is_restored_once`, `a_session_drive_of_another_mission_is_not_restored` and `show_of_a_session_written_through_the_store_without_a_drive_lists_none`.

**Changed existing tests.** I read the diffs of the existing tests.

| Files | Change | Kind |
| --- | --- | --- |
| `boundary.rs`, `diff.rs`, `drive.rs`, `note_import.rs`, `notebook.rs`, `rules.rs` | identifiers up by one | (1) |
| `initiatives.rs` | identifiers up, and one drive count up from 1 to 2 | (1), (3) |
| `forms_commands.rs` | one identifier up, and the `init` line index | (1), (2) |
| `init.rs` | line counts, `created` becomes `kept` | (2) |
| `common.rs` | `assert_one_line` no longer counts `init`'s `drive …` line | (2) |
| `run_push.rs` | two authority ref lists gain the drive counter and the project drive | (3) |
| `clean.rs` | `mission_with_drive` reads the mission's drive instead of assuming its number | setup |
| `run.rs` | the `AGENT_LOOK` probe added | setup |
| `boundary.rs` (2 tests), `logs.rs` (1 test) | `init` moved earlier | setup, see finding 1 |

No assertion was weakened.

**Attacks.** I ran them from a scratch crate that depends on the two store crates by path, using real threads.
- Eight threads call `create_session_with_drive` for the same allocated SES-0001, each with its own `for_session` drive, over five rounds. Every round, 1 thread wins, and there is 1 session ref and 1 drive ref. The losers leave no drive ref.
- Eight threads each allocate a session and a drive under one writer and create both, over five rounds. Every round gives 8 sessions and 8 drives, each naming its own session.
- Two `init` at once on one clone, with and without an authority: covered by the race test, which I ran five times.
- Offline `init` and a refused push: covered by `init.rs`, which passed, also as non-root.
- A clone whose local refs are ahead: `fetch_locked` only moves a local ref forward, and keeps or reports one that is ahead or has diverged. `push_drive` sends only the drive and the counter. Read only, nothing broke.
- A joining clone: finding 1.

**Five runs.**
- `race::` (6 passed each time): 11 s, 10 s, 11 s, 10 s, 11 s.
- `minifactory-store --test store` (401 passed each time): 57 s, 60 s, 51 s, 49 s, 44 s.

**Public API bypass.** `Writer::append::<Session>` without a drive, and `drive create --scope session`, still exist. The mission puts both out of scope.

## What the human decides

Decided on 2026-12-02 by the supervising agent under the human's delegation: option (a). The fix is in `fix-brief-1.md`.

Finding 1. Choose (a), (b) or (c) from the finding above. With (a) or (b), the brief for the fix is small. It touches `init.rs`, plus `transport.rs` for (b), and one end-to-end test: in the original order of `sync_reports_content_that_cannot_be_restored`, the joining clone is told about the bad content. The three moved `init` calls could then stay as they are or go back.

## Notebook candidates

The numbers are provisional. The last note in the notebook is NB-0260.

```markdown
+++
id = "NB-0261"
status = "open"
source = "MIS-0090 review 1, note 1"
file = "crates/minifactory-store/src/drive.rs"
commit = "f391af2"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`Store::project_drive` walks `list::<DriveId>()`, which leaves out a drive ref whose commit holds no readable state, because `list` treats that ref as a stray. The commit message of f391af2 says so. A damaged project drive is therefore skipped, not reported as an error, and `init` creates a second project drive beside it. Only a ref written by hand, or corrupted, produces this.

A later mission could make `project_drive` fail on any drive ref it cannot read, listed or not. A few lines and one test.
```

```markdown
+++
id = "NB-0262"
status = "open"
source = "MIS-0090 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "5153826"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Recorder::has_nothing_to_save` applies to every drive the session watches, not only the session's own. A mission or initiative drive restored empty no longer gets an empty first save at the end of a session. A drive whose marker holds no head, whose folder is empty and whose content ref another clone moved is now skipped without a word, where before the save warned `DriveMoved`. No content is lost in either case. The report states the first effect as its ruling 4.

Nothing to do unless an empty first save is wanted back for mission drives. Then the check would be restricted to the session's own drive, a one-line condition.
```

```markdown
+++
id = "NB-0263"
status = "open"
source = "MIS-0090 review 1, note 3"
file = "crates/minifactory-cli/src/init.rs"
commit = "111b875"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`init` with an authority now does network I/O: a fetch, and a push when it creates the drive. An unreachable path fails fast and is tested. `run_git` sets `GIT_TERMINAL_PROMPT=0`, so git does not stop at a credential prompt. It sets no timeout, though, so a host that never answers holds `init` for as long as git or ssh waits. Before this mission, `init` never touched the network.

If this matters, a later mission could add a connect timeout (`http.lowSpeedTime`, ssh `ConnectTimeout`) to `run_git`'s network calls. Small.
```

```markdown
+++
id = "NB-0264"
status = "open"
source = "MIS-0090 review 1, note 4 (coder's candidate)"
file = "crates/minifactory-store/src/config.rs"
commit = "661ff4d"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Two `init --authority` started at once on one clone race in `set_authority` on git's config lock (`could not lock config file`), before any drive code. This existed before this mission. The race test of MIS-0090 records the authority beforehand to stay off it. The coder saw the failure and reported it. I did not reproduce it.

A retry of `set_authority` on a config lock conflict, or taking the store lock around it. Small.
```

```markdown
+++
id = "NB-0265"
status = "open"
source = "MIS-0090 review 1, note 5 (coder's candidate)"
file = "crates/minifactory-store/src/transport.rs"
commit = "661ff4d"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Store::authority()` reads the configuration as it was when the `Store` opened. After `set_authority` in the same process, it still returns the old value. `init` works around this by passing the chosen name itself (`chosen.or_else(|| store.authority())`). The next caller that sets the authority and then reads it gets the stale value.

Either `authority()` rereads the config, or `set_authority` refreshes the snapshot. Small.
```

The coder's fourth candidate is about tests that passed by accident on `DRV-0001`. It is fixed by this mission's own test changes, which now name the drive they create, so it needs no note.

## Notebook upkeep

These open notes are on files this mission touched: NB-0025, NB-0095, NB-0146, NB-0152, NB-0153, NB-0158, NB-0165, NB-0169, NB-0182, NB-0183, NB-0187, NB-0188, NB-0193, NB-0195, NB-0197, NB-0207, NB-0213, NB-0222, NB-0231, NB-0232, NB-0233, NB-0237, NB-0252, NB-0259 and NB-0260. None of them is fixed or made obsolete by this mission, so all stay `open`. The mission leaves NB-0182 and NB-0259 to MIS-0094.
