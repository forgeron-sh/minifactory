# MIS-0091 review 2

Reviewed head: f6959ba. The fix diff is b6e0a4e..f6959ba. Standard: `fix-brief-1.md`, under the human's ruling cd6e4ea, which added `crates/minifactory-model/src/drive.rs` to `touches`. Lane full.

**Verdict: valid.** No blocking finding. No chore.

| Item | Verdict |
| --- | --- |
| 1.1 `drive clean` cleans a steward session's drive, as DEC-0052 says | fixed |

## Commits since b6e0a4e

- `db8c5cb`: tests only. It changes `tests/store/sessions.rs` and `tests/cli/steward.rs`.
- `2af85f5`: the fix, in `crates/minifactory-model/src/drive.rs` (`may_clean`) and `crates/minifactory-store/src/drive.rs` (`clean_locked`).
- `f6959ba`: adds `fix-round-1.md` and `notes/fixes/round-1/commands.md`, both in the mission folder.

Every changed file is in `touches` or the mission folder. The store's `clean_locked` lives in `crates/minifactory-store/src/drive.rs`, which is listed. The brief's Scope names that file for this item. No dependency was added.

## Item 1.1: proof of done

- **Review 1's reproduction, at f6959ba.** In the same scratch repository, `minifactory drive clean DRV-0002`, the drive of the ended steward session SES-0001, printed `cleaned DRV-0002 never-saved none …` and exited 0. `show DRV-0002 --json` then has `snapshot.cleaned` set. At e2a7104 the same command exited 1 with "belongs to a session that does not exist".
- **No identifier (i).** `minifactory drive clean` with no identifier cleaned the five other steward drives, DRV-0003 to DRV-0007. It skipped the permanent project drive and the already cleaned DRV-0002, each with its reason. Exit 0.
- **Agent marker (j).** `MINIFACTORY_ROLE=steward minifactory drive clean DRV-0003` exits 3 on one line.
- **The new tests at the tests commit.** I ran them at `db8c5cb`, which has the tests on top of the e2a7104 code, in its own build directory. These fail there:
  - store (a), (b), (c), (g): `a_running_…`, `an_ended_…`, `a_lost_steward_sessions_drive_is_cleaned_by_the_human` and `a_steward_sessions_drive_is_cleaned_once_and_the_second_clean_is_refused`;
  - CLI (h), (i): `steward::drive_clean_of_an_ended_steward_sessions_drive_cleans_it` and `drive_clean_with_no_identifier_cleans_a_steward_sessions_drive`.

  The guards (e) and (j) pass before and after, as the brief expects. At f6959ba, `store sessions::` gives 23 passed and `cli steward::` gives 31 passed.
- **The class.** The tests cover running, ended and lost. Stale is not tested on its own, but the fix does not read the session's state at all, so stale takes the same path as running. The rest of the class is unchanged:
  - A missing session is still refused with `NoSession` (e).
  - A mission session's drive whose mission is under way is still refused. This is the existing store clean tests, which pass.
  - An already cleaned drive is still refused (g).
  - `bound_of` still gives `BoundState::None` for a steward drive, and `session_drives` is unchanged, so checklist line 3 still holds.
  - No `BoundState` variant was added, and `drive/tests.rs` is untouched.
- **Assertions.** The one assertion replaced is the refusal at the end of `a_steward_sessions_drive_is_bound_to_nothing_and_belongs_to_no_mission`, which the brief allows. The diff removes no other assertion.

## Checks at f6959ba

- `cargo fmt --all --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast`:

  | Suite | Result |
  | --- | --- |
  | CLI unit | 521 passed |
  | CLI end to end | 970 passed, 1 failed, 1 ignored |
  | model | 702 passed |
  | store | 412 passed |
  | doc tests | 1 and 2 passed |

  The one failure is `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130`. Run alone three times, it passed 2 of 3. It is a signal-timing test in `tests/cli/checks.rs`. Neither the fix diff nor the mission touches that file, and the fixer saw it fail at b6e0a4e too, so it does not block. The coordinator says NB-0304 records it; that note is not in this worktree's `work/notebook/`.

## Fix diff inspected

I read `may_clean` and `clean_locked`, then tried to break them:
- **The steward drive is recognised by `writers == [Role::Steward]`.** Two drives pass that test, and neither is a problem:
  - A human `drive create --scope session --writer steward --session <SES>` on a mission's session. The store reads that drive as `Session(mission, state)`, so the old rule applies.
  - Such a drive on a session whose mission ref is gone. It becomes cleanable, which is harmless content deletion by the human.

  Neither is normal use.
- **The store's existence check runs before `may_clean`.** For a session drive whose session is missing, that changes which refusal wins: a permanent or already cleaned drive now gets `NoSession` instead of `Permanent` or `Cleaned`. The result is a refusal either way, nothing is written, and the input only arises when a session ref is missing (note 1).

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0091 review 2, note 1"
file = "crates/minifactory-store/src/drive.rs"
commit = "f6959ba"
kind = "defect"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`clean_locked` now refuses a session-scope drive whose session ref is missing with `NoSession` before `may_clean` runs. For such a drive that is also permanent or already cleaned, the refusal names the missing session instead of `Permanent` or `Cleaned`. Before 2af85f5 the model's order held, and those checks came first. The outcome is still a refusal, and nothing is written; only the stated cause changes, and only for a drive whose session ref is gone.

Move the existence check after the permanent and cleaned checks, or into the model as an input to `may_clean`; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0091 review 2, note 2 (fixer's report)"
file = "crates/minifactory-model/src/drive.rs"
commit = "f6959ba"
kind = "design"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`may_clean` tells a steward's drive by its data, `writers == [Role::Steward]`, and not by a typed bound. A session drive created by hand with that writer list, on a session whose mission ref is missing, becomes cleanable at any time. A future change to the steward drive's writers would silently make it uncleanable again.

Give `BoundState` a variant for a session bound to the project when `drive/tests.rs` can be touched; small.
```

## Notebook upkeep

None of the open notes on files this round touched is fixed or made obsolete by it. The review 1 candidates stand.
