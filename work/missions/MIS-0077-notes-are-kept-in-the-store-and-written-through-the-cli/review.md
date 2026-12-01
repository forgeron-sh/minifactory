# MIS-0077 review

Reviewed head: 9703963 (work 8a729f0..9703963). Lane `full`.

Verdict: **valid**.

Blocking findings: none. Chores: none.

## Commands (at 9703963)

- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 476, cli e2e 685 (1 ignored), model 494, store 349, doc tests 3; 0 failures. Same counts as the report.
- `race::` five times in a row: 5 passed each time, 10.29 s, 10.33 s, 10.38 s, 10.34 s, 10.29 s.
- `git diff --stat 8a729f0 9703963`: 15 files, all inside `touches`, plus the mission's `report.md`. No `Cargo.toml` changed, no dependency added. `note.rs` has no `unwrap`, `panic`, `let _ =` or `_ =>`; its matches on `Move`, `NoteType` and `EntityId` are exhaustive.

## Checklist and covering tests

| Line | Covering tests |
| --- | --- |
| Store: allocate, create, every event, read = replay, verify, history | `tests/store/notes.rs` `<type>::allocate_create_and_every_event`, `lives_at_its_ref_and_counter` |
| Store: first status on creation; refused event and stale head leave the head | `a_creation_is_in_its_first_status`, `a_refused_event_and_a_stale_head_change_nothing` (per type) |
| Store: push/fetch; tampered state flagged and stored | `a_note_reaches_a_second_clone`, `a_fetch_flags_a_state_changed_by_hand` (per type); fail at 6e61db7, see below |
| `note write` by the human, both scopes, three link forms, JSON, next id | `notes::the_human_writes_each_type_at_the_project_and_at_a_mission`, `json_holds_the_six_fields_and_the_next_write_gets_the_next_identifier` |
| `note write` by an agent: own mission, other mission, project, session refusals | `an_agent_writes_from_its_session_at_its_mission`, `an_agent_is_refused_another_mission_and_the_project_unless_a_reviewer`, `an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is` (see note 2) |
| Exit 2 cases | `a_command_line_that_makes_no_sense_is_a_usage_error` |
| Exit 1 cases, `state_of` equal, no counter moved | `a_write_the_model_or_the_clone_refuses_fails_and_moves_no_counter` |
| Move x type table; non-notes refused | `each_move_is_accepted_on_each_type_that_has_it_and_follows_the_roles`, `a_move_a_type_does_not_have_is_refused_naming_what_it_takes`, `a_move_refuses_what_is_not_a_note` |
| Roles per move over the five actors; claim links | the first of the three above, `claim_refuses_a_link_the_model_refuses` |
| Move on a note already past it | `a_move_on_a_note_already_past_it_is_refused` |
| Gates: agents refused before the store, human passes, authority lines, close on raised | `a_gate_is_refused_to_each_agent_role_before_the_store_is_read`, `the_human_passes_each_gate`, `a_gate_with_an_authority_ends_with_what_sends_it` (see note 3), `a_close_dated_before_the_acknowledgment_is_refused` |
| Marker and lock, ten subcommands | `marker.rs` rows 33 to 42, `race::every_write_command_waits_for_the_store_lock` |
| Help, Work circle | `help::the_help_lists_work_then_read_in_their_order`, unit `every_command_is_in_one_circle_or_in_the_repair_list_and_no_other_is` |
| Preserved behaviour | `tests/cli/questions.rs` unchanged and passing; diff of existing tests below |
| fmt, clippy, tests | Commands above |
| Report maps lines to tests | `report.md`, "Checklist, line by line" |

## Full-lane checks

**New tests against the code before the change.** In worktrees outside the repository with their own target directory:

- At 6e61db7 (store tests, stub `create`, dc70ebc's tampering arms): `cargo test -p minifactory-store --test store notes` gives 30 passed, 12 failed: `a_creation_is_in_its_first_status` and `a_fetch_flags_a_state_changed_by_hand` for each of the six types. As reported.
- At 400bb66 (CLI tests, every subcommand a stub exiting 1): `notes:: race:: marker:: help::` gives 19 passed, 20 failed: all 19 tests of `tests/cli/notes.rs` and `race::every_write_command_waits_for_the_store_lock`. As reported. The marker and help rows pass on the stub, as the report says, since they check what runs before the command.

Both tests commits compile alone (they ran).

**Changed existing tests.** `help.rs`: one name added to the Work list. `marker.rs`: count 32 to 42 and ten rows. `race.rs`: ten rows. Setup only; no assertion weakened. Between the tests commit and the code commit, `notes.rs` (new in this mission) lost one assertion: a reviewer with no `MINIFACTORY_SESSION` writing at the project was expected to exit 3; the code exits 1, which is what `question ask` does and what checklist line 5 asks. The removed expectation was wrong, not weakened (note 1).

**Attacks, real processes on the built binary** (script in a temporary repository):

- 8 parallel `note write note` by the human: 8 exit 0, 8 distinct identifiers NTE-0001..0008, 8 refs. Held.
- 6 parallel `note fix DBT-0001` by the reviewer: one exit 0, five exit 1 "DBT-0001 is fixed", history of 2 records. Held.
- `note fix` and `note obsolete` in parallel on one debt: obsolete exit 0, fix exit 1 "is obsolete", 2 records. Held.
- A refused write moves no counter: links `NTE-0002` (the next identifier, a link to itself), `@abc`, `src/a.rs@`, `DRV-0001:`, `../../etc/passwd@abc`, `/abs@abc`, a two-line title, a coder without a session: each exit 1, and the next write got NTE-0002. Held. The `..` and absolute paths are refused by the model.
- Tampered fetch, per type: covered by the store tests, which fail on the old arm.

**Bypass of the rules through the public API.** `Stored` stays sealed; `create` resets status, claims and status records for all six types, so a hand-made `Created` record cannot skip a move (store test per type). The gates call `require_human` before `note_of` and `init::open`; the test runs outside a repository. Moves read the note, apply through the model and append after the head they read under one `Writer`. I found no second path.

## Process checks

- Tests before code: 6e61db7 before 3a29c9a; 400bb66 before fd925ef.
- Every touched file is in `touches`. No dependency added.
- The report says which tests it did not see fail (a conflict under a running `note` command); my parallel runs above exercise that path through the lock.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0077 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/notes.rs"
commit = "fd925ef"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The code commit fd925ef removed an assertion from `a_move_on_a_note_already_past_it_is_refused` that the tests commit 400bb66 had written: a reviewer with no session writing at the project scope was expected to exit 3. The code exits 1 ("MINIFACTORY_SESSION is not set"), as `question ask` does and checklist line 5 asks, so the expectation was wrong. No existing test was weakened, but a test rewritten in the code commit is a pattern a reviewer must read for; the report did not mention it.

A coder's report could list any change to its own tests made in the code commit. Process only.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0077 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/notes.rs"
commit = "9703963"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Checklist line 5 reads "for each of the four agent roles ... with MINIFACTORY_SESSION unset, malformed, naming no session, an ended session, or a session of another role". `an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is` runs those cases with the coder only (and the reviewer for another role's session). The code path does not depend on the role, so the behaviour holds today; a later role-specific branch would not be caught.

Looping the test over `AGENTS` is cheap, a few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0077 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/notes.rs"
commit = "9703963"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_gate_with_an_authority_ends_with_what_sends_it` checks the `unsent origin` and `next minifactory sync` lines after `note accept` only; `acknowledge` is checked through its JSON `sent` field and `close` not at all. The three gates share one branch in `moved`, so all three print the lines today.

Adding `acknowledge` and `close` rows to the test is cheap.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0077 review 1, note 4"
file = "crates/minifactory-cli/src/note.rs"
commit = "9703963"
kind = "defect"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

A link to an entity that does not exist prints "NTE-0002 names NTE-0002, which does not exist in this repository; fix: minifactory list missions": the link and its target are the same text for an entity link, and the hint names missions whatever the kind of the link (a note, a drive, a session). Reproduced with `note write note --title X --scope project --link NTE-0002`, exit 1. Wording only; the refusal and the exit code are right.

`point_at` could say "<link> does not exist" for an entity link and pick the hint from the target's kind. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0077 review 1, note 5 (from the coder's report)"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "9703963"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`assert_one_line` skips lines starting with `note `, taken as hint lines; the output of `note write note` and of any move on a note of type `note` starts with `note NTE-...`, so `step_as` on those commands fails. The coder worked around it in three steps of `tests/cli/notes.rs`. MIS-0078, which reads notes, will meet it again.

Matching the hint prefix more strictly (for example `note: `) in `common.rs`, checking the other callers; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0077 review 1, note 6 (from the coder's report)"
file = "crates/minifactory-cli/src/note.rs"
commit = "9703963"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The six `Kind` impls in `note.rs` (and the six `view` bodies, identical), the six `Stored` impls in `stored.rs`, and the test `Kind` in `tests/store/notes.rs` repeat one shape per type. The mission puts factoring them out of scope.

The hardening mission the mission names; medium.
```

## Notebook upkeep

The open notes on files this mission touched are NB-0152, NB-0153 and NB-0207 (`crates/minifactory-store/src/transport.rs`, push and sync paths) and NB-0191 (`crates/minifactory-cli/src/cli.rs`, `run launch`). This mission changed only the tampering arms of `transport.rs` and added the `note` command to `cli.rs`; none of the four is fixed or made obsolete by it. They stay open.
