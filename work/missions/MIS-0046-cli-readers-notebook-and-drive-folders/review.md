# Review of MIS-0046

- Reviewed head: `03a76d23fc7cf1b67ee12057d59260c721be1411` (coder branch `claude/mis-0046-coder`), base `dabddc99b426a042c8316b07af4ccb033b371578`. The branch was not moving.
- Verdict: **valid**.
- Blocking findings: none.
- Chores: none. The report maps every checklist line to a test or a command.
- The coder's two rulings are judged below: both accepted.

## Commands (at the reviewed head)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: cli unit 274, cli binary 389 (1 ignored, as before), other crates 270, 226, 1 and 2; 0 failed.
- Every file changed is in `touches`, plus the mission's own `report.md`. No `Cargo.toml` change, so no dependency added.
- Assertions removed from tests: two, both in the help test (`starts_with("Usage") || contains`, `contains("propose")`), replaced by `assert_eq!` on the whole text. Strengthened, not weakened.

## Checklist

| Line | Covering test | Fails before the code? |
| --- | --- | --- |
| One reader for `list`, `search`, `agents` | diff read: `read::listed` is the only `store.list` loop; `search.rs` and `agents.rs` call it; the stray tests of `tests/cli/read.rs`, `search.rs`, `agents.rs` pass with no assertion changed | n/a |
| Lone `\r` in `search` | unit `a_lone_carriage_return_is_a_line_break`, `crlf_and_lf_breaks_keep_their_line_numbers`; binary `a_lone_carriage_return_in_a_body_splits_the_hits_and_prints_none` | yes per report (tests commit `f4b9e2d` before `511827a`) |
| Notebook fences | unit `the_opening_fence_may_have_trailing_blanks_and_follow_a_byte_order_mark`, `any_other_first_line_keeps_its_reason`; binary `a_note_with_a_byte_order_mark_or_a_blank_after_its_fence_is_listed_open` | yes per report (`5ff35b8` before `6250756`) |
| Unreadable drive, no notebook | binary `an_unreadable_drive_and_no_notebook_fails_without_advising_a_second_one`; `an_unreadable_drive_beside_a_readable_notebook_leaves_the_notes_listed` | first yes; second guards kept behaviour (as the report says) |
| One `StoreError` match | diff read: `drive::read_failure` holds it, `diff::failure` and `notebook::failure` call it; existing failure tests pass unchanged | n/a |
| `drive status` on a cleaned drive | `clean.rs` `status_on_a_cleaned_drive_says_so_with_or_without_its_folder`, `status_on_a_drive_not_cleaned_keeps_its_line_and_adds_a_null_cleaned` | yes per report (`c6836cc` before `913ff2b`) |
| `worktree` marker-less folder | `worktree.rs` `a_drive_folder_with_no_marker_and_no_entry_is_restored`, `..._and_an_entry_is_kept_with_a_warning`; `a_second_add_leaves_a_file_written_in_a_drive_folder_in_place` unchanged | yes per report |
| Save over lowered caps, four readers | `caps.rs` `restore_and_diff_name_the_caps_command_for_a_save_over_lowered_caps`, `notebook_names_the_caps_command_for_a_save_over_lowered_caps`; `worktree.rs` `a_save_over_lowered_caps_names_the_caps_command_and_a_raise_lets_the_add_pass` | yes per report |
| One restore function | diff read: `drive::restore_folder` called by `drive::restore` and `worktree::addition`; existing tests of `drive.rs`, `worktree.rs`, `clean.rs` pass | n/a |
| Help test, `pipe.rs`, `merge.rs` | `pipe.rs` `help_with_both_streams_open_exits_0_and_prints_the_help` is `assert_eq!` on a constant of the whole text; `#![cfg(unix)]` first line; `merge.rs` has no `cfg(test)` import, `merge/tests.rs` imports `Path` | the coder's scratch run (`decisioN`) is in the report; I did not repeat it |
| fmt, clippy, tests | above | n/a |
| Report maps the lines | `report.md` | n/a |

"Yes per report" means I confirmed the tests commit precedes the code commit in `git log` (order below); I did not rebuild the old code.

## Rulings of the coder

- **A stray drive ref counts as an unreadable drive in `find`.** Accepted. The mission's own test (an unparseable drive ref, as `tests/cli/agents.rs` makes one) produces a stray, not a listed id, so the milestone's test cannot pass otherwise. The strays are looked at only after every listed id, and only when no readable notebook was found. Cost, named by the coder and by me: a stray the store skips only for its name stops `notebook` when no notebook exists. That is a note, below.
- **`read_failure` gives `NoSuchSave` the `--from`/`--to` fix.** Accepted. `notebook` reads the last save only, so it cannot meet that error; no text it prints changes. I read `notebook::run` for a path that reads by number: none.

## What I tried to break

- `search::hits` on `"a\r\n"`, `"a\rb"`, `"a\r\nb\nc"`: split on `\r\n` first, then on `\n` and `\r`, so `\r\n` is one break and a trailing break adds an empty last line that no non-empty query matches. Held.
- `find`: a readable notebook is returned at its turn in the loop, before the unreadable drive or the strays are considered, so a stray beside a notebook never fails. Held (the second binary test covers it).
- `worktree`: the keep condition is `folder.exists() && (marker || has_entry)`, so a folder with an entry and no marker is never restored over. Held. Not tried: a path that exists but is a file (see notes).
- `read_failure`: the `DriveContent` arm with a cap issue gives the new fix, one without keeps today's fix through the exhaustive list. Held by reading; `exceeded_caps` is reused, not rewritten.
- Concurrency and public API: the mission adds no new shared state. `restore_folder` is `pub(crate)`.

## Process checks

- Tests committed before code: milestone 1 `f4b9e2d` then `511827a`; 2 `5ff35b8` then `6250756`; 3 `c6836cc` then `913ff2b`; 4 one commit `e5d8cdb` (a test-side change). Then `7a18c50` (clippy) and `03a76d2` (report).
- Code rules: no unwrap, panic, `let _ =` or `#[allow]` in the diff I read. `read_failure` keeps the exhaustive `StoreError` match without `_`. `find` uses `Ok(Some(_) | None)`, which is exhaustive.
- The report states two method gaps (no `contract.md` or `notes.md`, guard tests not run on old code in a separate worktree). Neither is a line of the mission's checklist.

## Notebook candidates

```markdown
+++
id = "NB-NEW-1"
status = "open"
source = "MIS-0046 review 1, note 1"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "03a76d2"
kind = "risk"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`find` fails with "cannot tell whether a drive named notebook exists" on the first stray of the drive listing when no readable drive is named `notebook`. A stray the store skips only because of its ref name (not a drive that could be the notebook) stops `notebook` the same way, and the fix it gives is `minifactory list drives`. Produced by a hand-made ref under the drives namespace with a name the store does not accept. Read only: I did not make such a ref.

A later mission could tell a stray of the drives namespace that is an unparseable identifier from one that is misnamed, and fail only on the first. Small.
+++
```

```markdown
+++
id = "NB-NEW-2"
status = "open"
source = "MIS-0046 review 1, note 2"
file = "crates/minifactory-cli/src/worktree.rs"
commit = "03a76d2"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`has_entry` calls `read_dir` on a path that exists. If the drive's path in the worktree is a regular file, not a folder, `worktree` now fails with "cannot read <path>" where it printed "kept in" before. A human who left a file named like the drive folder is the only producer. Read only: not run.

A later mission could treat a non-directory as an entry (kept, with the warning). One line.
+++
```

## Notebook upkeep

Propose `fixed`, with the fixing commit:

- NB-0055 (lone `\r` in `search`), NB-0056 and NB-0067 (the one reader): `511827a`.
- NB-0070 (fences), NB-0071 (unreadable drive, no second notebook), NB-0072 (shared failure): `6250756`.
- NB-0075 (`drive status` on a cleaned drive), NB-0082 (caps fix), NB-0108 (marker-less folder), NB-0109 (one restore): `913ff2b`.
- NB-0063 (help test), NB-0064 (`pipe.rs` unix gate), NB-0115 (`merge.rs` import): `e5d8cdb`.

NB-0060 and NB-0077 stay open: they are MIS-0048's.
