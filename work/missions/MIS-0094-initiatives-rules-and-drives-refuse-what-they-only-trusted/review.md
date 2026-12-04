# MIS-0094 review

Reviewed head `83184a8` on `mis-0094`, base `cd0b6a4`. Reviewer: fresh agent.

## Verdict

**valid.** No blocking finding, no chore. The notes below are for the notebook.

## Check case (DEC-0093)

`notes/checks.md` names code commit `764cd38`, not `1cc5c2d` (that hash does not exist in this repository). `git diff --stat 764cd38 83184a8` lists two files, `notes/checks.md` and `report.md`, 26 lines added, no code. So the record stands and I did not rerun the suite: the "head is the recorded commit" case applied. The record is complete (fmt, clippy, workspace tests with counts). Load on the machine during my runs: about 3 (uptime); no timing failure seen.

## Commands (run by me at the head)

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| the 19 new or changed tests, by name, `cargo test --workspace` | all pass |
| `cargo test --doc -p minifactory-model` | `Rule` compile_fail ok |
| `an_inbox_rule_does_not_select_the_questions_it_wrote` alone | 3.51 s (under 10 s) |

## Old-code run (worktree at `cd0b6a4`, own target dir, new test files copied in, removed after)

In the model unit tests the `NotAList` test cannot compile on old code, so I removed it and its `refusal` arm from the old copy; it fails there by construction.

Fail on old code (12): `a_secret_name_is_refused_at_every_depth`, `an_image_with_no_name_before_its_extension_is_not_an_image`, `a_note_a_rule_wrote_is_never_selected_by_a_rule`, `an_agent_role_cannot_append_a_gate_event_of_an_initiative`, `an_agent_role_cannot_activate_an_initiative_with_or_without_a_drive`, `a_reviewer_naming_another_roles_session_is_bound_to_nothing`, `a_save_of_a_folder_holding_an_id_ed25519_key_is_refused_naming_it`, `done_ignores_a_ref_under_missions_that_is_no_mission_identifier`, `done_names_the_status_of_an_initiative_that_cannot_be_finished_before_its_missions`, `an_agent_refused_an_initiative_is_told_it_is_missing_or_not_active` (notes), its question twin, `an_inbox_rule_does_not_select_the_questions_it_wrote`; plus `a_rule_that_is_no_list_says_what_it_is` (compile).

Pass on old code: `a_rule_table_that_is_no_list_is_refused_naming_the_list_form` (the end-to-end test; the old text held `[[rule]]`; the coder says so in the report, and the unit test is what shows the change), `the_human_still_moves_the_gates_and_every_role_still_creates_a_draft` (guard of what must stay open), the two `init` tests and `only_the_two_init_lines_about_the_rules_file_are_notes` (tightenings, checked by hand per the report). Each passing test is a guard the mission asks for, not the proof of a change.

## Checklist

| Line | Covering test |
| --- | --- |
| Secret names at depth, still-refused list, accepted names | `drive/content/tests.rs`: `a_secret_name_is_refused_at_every_depth`, `a_file_named_like_a_secret_is_refused_naming_it` (unchanged) |
| Image names | `an_image_with_no_name_before_its_extension_is_not_an_image` |
| `drive save` of `id_ed25519` | `tests/cli/drive.rs`: `a_save_of_a_folder_holding_an_id_ed25519_key_is_refused_naming_it` |
| Reviewer under a coder's session | `a_reviewer_naming_another_roles_session_is_bound_to_nothing` |
| Inbox rule, one question | `tests/cli/rules.rs`: `an_inbox_rule_does_not_select_the_questions_it_wrote` (3.5 s) |
| `evaluate` skips rule-written notes | `rule/tests.rs`: `a_note_a_rule_wrote_is_never_selected_by_a_rule` |
| `NotAList` | `rule/tests.rs`: `a_rule_that_is_no_list_says_what_it_is`; e2e `a_rule_table_that_is_no_list_is_refused_naming_the_list_form` |
| `Rule` literal does not compile | doctest on `Rule`; workspace builds with private fields |
| Store gate, five roles, both write paths | `tests/store/initiatives.rs`: the two `an_agent_role_cannot_...` tests and the human/create test |
| `initiative done` status first | `tests/cli/initiatives.rs`: `done_names_the_status_of_...` |
| Misnamed refs ignored, unreadable well-named still refused | `done_ignores_a_ref_under_missions_that_is_no_mission_identifier`; `done_is_refused_naming_a_mission_ref_that_cannot_be_read` unchanged |
| Agent refusals at missing or inactive initiative | `notes.rs` and `questions.rs`, the two `an_agent_refused_...` tests |
| `init` tests, `is_note` | `init.rs` two tests; `common.rs` `only_the_two_init_lines_...` |
| Fourteen notes | `grep` of status and disposition on the fourteen: thirteen `fixed` with `fixed by MIS-0094` (DEC-0053 on 0047, 0251, 0253, 0254, 0258), NB-0252 `obsolete` naming MIS-0111 and MIS-0094 |
| Touches | `git diff --name-only cd0b6a4 HEAD`: only `crates/` files in the list, the fourteen notes and the mission folder |
| Tests before code | per milestone, a tests commit precedes the code commit (`git log`) |

## Points asked

- **Store hook.** `Stored::refused_for` is called in `prepare_append`. Callers of `prepare_append`: `append_unchecked` (so `Store::append` and `Writer::append`), `activate_initiative_held` (drive.rs:563, the initiative step), the mission and session creation with a drive (their records are not initiatives), and the session log. `transact` is crate-private. So `append` and `activate_initiative`, with or without a drive, are both gated. A `Created` initiative is open to every role and is stored draft whatever its definition says (existing test `an_initiative_is_created_draft_whatever_its_definition_says`). Other paths: only git plumbing and sync of foreign refs, which are the accepted risk (DEC-0006).
- **`is_mission_ref` and `MISSIONS_FOLDER`.** Correct (the equality with `layout::ref_of` rejects `MIS-00001`-style spellings), but the constant repeats `layout::prefix(EntityKind::Mission)`; see note 1. Not a rule break.
- **Test that passed before.** `a_rule_table_that_is_no_list_is_refused_naming_the_list_form` is disclosed in the report and is a guard; the line it serves is also shown by the unit test, which fails before. Not a finding.

## What I tried to break

- Scratch crate outside the repository, path dependencies, real threads each with its own `Store::open`: 5 agent roles x 3 gate events, through `append` and `activate_initiative`, 30 attempts on one draft initiative. Result: 30 `WrongRecord`, 0 accepted, history stays one record; the human's `Activated` after them succeeds.
- Initiative created by an agent with a hand-built `Active` status: covered by the existing draft test; unchanged.
- `bound_to` with a session of another role, and the steward under its own session: covered by the drive tests; refused or bound as the mission says.
- `is_mission_ref` on `junk`, `MIS-1`, well-named unreadable ref: the three tests above.

No attempt succeeded.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0094 review 1, note 1"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "83184a8"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`MISSIONS_FOLDER = "refs/minifactory/missions/"` repeats the layout name that `minifactory_store::layout::prefix(EntityKind::Mission)` already gives, and `ref_of` is then called on the same name. A change of the folder would need two edits. Nothing fails today.

A later mission would build the prefix from `layout::prefix` and drop the constant: a few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0094 review 1, note 2"
file = "work/missions/MIS-0094-initiatives-rules-and-drives-refuse-what-they-only-trusted/notes/checks.md"
commit = "83184a8"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The launch message named code commit `1cc5c2d` as the recorded one, but no such commit exists in the repository and `notes/checks.md` names `764cd38`. Likely a hash from before a rebase. The check case was decided from `764cd38`.

No code change; the orchestrator may want to see how the hash was passed on.
```

## Notebook upkeep

The fourteen notes of this mission are already `fixed` or `obsolete` with the right disposition; the commits are `442db7d`..`764cd38`. No other open note is on a file this mission touched that I know of.
