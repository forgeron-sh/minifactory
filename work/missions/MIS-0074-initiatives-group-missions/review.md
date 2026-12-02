# MIS-0074 review

Reviewed head: `8318ff7` (base `1360b0b`, touches widened at `729720c`). Lane: full.

**Verdict: valid.** No blocking finding, no chore. Four notes for the human, below; none of them makes a line of the mission or of DEC-0047 false.

## The coder's four reports

1. **Two test files outside the touches** (`tests/store/group.rs`, `tests/cli/help.rs`): accepted. `group.rs` gains one `EntityId::Initiative(_)` arm in an `unreachable!()` list: the file does not compile without it, and the arm is on the safe side. `help.rs` gains `"initiative"` in the exact Work-circle list: the mission's own checklist line ("`--help` lists `initiative` with the human's commands") requires that change, and no other expectation in the file moved. No assertion weakened. The cost was a touches list one file short; note 1.
2. **An unreadable mission counts as active:** accepted. DEC-0047's table says `planned` for "no mission, or every mission `Draft` or `Ready`", `done` for "every mission `Done` or `Abandoned`", `active` for "every other case". A mission whose state is unknown is none of the first two, so `active` follows the table to the letter. It still counts in the total. Test: `a_mission_that_cannot_be_read_is_neither_unstarted_nor_finished` (model), `a_mission_that_cannot_be_read_is_shown_missing_and_keeps_the_initiative_active` (CLI). `add` checks the mission exists, so this needs a lost or corrupt mission ref: not normal use.
3. **The plain mark ` also in INI-NNNN` after the title:** accepted, with note 2. DEC-0047 says `show` marks the line and fixes no place.
4. **Log events `created`, `mission_added`, `mission_removed`:** accepted. DEC-0047 says "created, mission added, mission removed"; the names are the serde names of the model's variants, as the other kinds print theirs. Seen: `event INI-0001 mission_added <time> <hash> agent:coder`.

## Commands

At `8318ff7`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 320, store 312 (+ doc tests), cli unit 476, cli integration 688 passed and 1 ignored (as before); 0 failed.
- The cli test binary run as uid 65534 (`setpriv --reuid=65534 --regid=65534 --clear-groups`, from `/tmp`, `HOME` and `TMPDIR` in a directory that user owns): 688 passed, 1 ignored, exit 0. (A first attempt with a temp dir under the reviewer's own scratchpad failed with `PermissionDenied` on every test: my set-up, not the code.)
- Output of that run, with stdout and stderr to separate files: 53 KB of libtest lines for 688 tests, stderr empty, no `panicked`. No new test prints to the runner's streams (`rg` of the added test lines finds no `println!`/`eprintln!`).

## Checklist

| Line | Test | Result |
| --- | --- | --- |
| Derived state, every case | model `an_initiative_with_no_mission_is_planned`, `..._draft_and_ready_missions_only_is_planned`, `one_running_mission_makes_the_initiative_active`, `one_done_and_one_draft_is_active`, `done_and_abandoned_missions_only_make_it_done`, `every_other_state_of_a_mission_keeps_the_initiative_active` | pass; the last four fail on the stub (`planned`) per the report |
| Progress `2/4` | `the_progress_counts_abandoned_missions_in_the_total` | pass |
| `INI-0001`, `INI-0002`, one ref each | CLI `new_allocates_ini_0001_then_ini_0002_each_one_ref` | fails before the code, passes |
| `add` two missions, `show` lists them | `add_adds_every_mission_given_and_prints_one_line_each`, `show_prints_the_row_then_a_member_line_for_each_mission_then_the_body` | fail before, pass |
| Refusal naming INI-0001, INI-0002 unchanged | `add_refuses_a_mission_in_another_initiative_naming_it_and_writes_nothing` | fails before, passes |
| Unknown MIS-0099 adds neither | `add_with_one_unknown_mission_adds_none_of_them` | fails before, passes |
| Same initiative / `remove` of absent | `add_refuses_a_mission_already_in_the_same_initiative_and_writes_nothing`, `remove_refuses_a_mission_not_in_the_initiative_and_writes_nothing` | fail before, pass |
| `remove`, then added elsewhere | `remove_takes_a_mission_out_and_it_can_then_join_another_initiative` | fails before, passes |
| Four roles and no role succeed; `koder` refused before any write | `every_agent_role_and_the_human_run_the_three_commands`, `a_malformed_marker_is_refused_by_each_command_before_any_write` | fail before, pass |
| Two clones, `sync` | store `an_initiative_reaches_a_second_clone_through_sync`; CLI `an_initiative_created_in_one_clone_appears_in_the_other_after_sync` | pass (store test written with the code, per the report; CLI test fails at `d2ca1c8`) |
| `list` line, `show`, three forms | `list_prints_one_plain_row_for_an_initiative_with_one_done_and_one_draft` (and the json and human ones), `show_in_the_json_form_...`, `show_in_the_human_form_...` | fail at `d2ca1c8`, pass |
| `also in` on two clones, cleared by `remove` | `two_clones_that_add_one_mission_to_two_initiatives_see_it_marked_until_one_removes_it` | fails at `d2ca1c8`, passes |
| `log` and `search` | `log_lists_created_added_and_removed_in_order`, `search_finds_an_initiative_by_its_title_and_by_its_body` | `log` passes at `d2ca1c8` (the event machinery came with milestone 1; report says so); `search` fails before, passes |
| `--help` | `help_lists_initiative_with_the_humans_commands` | passes (written after the arm existed; guards it) |
| Other kinds unchanged | whole suite | pass; the only changed expectations are the two in note 1 |
| fmt, clippy, tests | above | pass |
| Report maps each line | `report.md` | present |

## Against DEC-0047

- **Open to every actor:** `Command::Initiative` arms in `cli.rs` return `true` for new, add and remove, as `mission new` does. Seen with the binary: `MINIFACTORY_ROLE=coder initiative add` succeeds; `MINIFACTORY_ROLE=koder` is refused with the DEC-0012 line and exit 3 before anything is written.
- **All-or-nothing `add`:** every mission is checked (exists, not twice in the request, not held elsewhere) before the first event is appended. Seen: `add INI-0001 MIS-0003 MIS-0099` refused, `show` unchanged; `add INI-0001 MIS-0001 MIS-0001` refused, nothing written; `add INI-0002 MIS-0003 MIS-0001` refused naming INI-0001 with the fix `initiative remove INI-0001 MIS-0001`.
- **Plain lines:** `initiative INI-0001 planned 0/2 G`, then `member MIS-0001 draft M1`, then `body ...`; writing commands print `initiative INI-0001 added MIS-0001` then `next minifactory show INI-0001`. As fixed.
- **`log`, `search`, `--help`:** seen, tests above. `list initiatives --state` filters on the derived state.
- **Two-clone `also in`:** covered by the test above; `members` reads the other initiatives of the clone and marks each.
- **Exhaustive matches:** every match on `EntityKind` / `EntityId` I found in the three crates has a real arm (`id.rs`, `flow.rs`, `layout.rs`, `transport.rs` tamper check and counters, `stored.rs`, `read.rs` x5, `search.rs`, `logs.rs`, `cli.rs`, `main.rs`, `shown.rs`). No `_` was added to cover the kind. The one `_` on identifiers, `ui::kind_word`, matches a string prefix, not the enum, predates the mission, and is outside the touches: the coder wraps it in `shown::kind_word` (note 3).

## Tried to break

- Marker: `koder` on `add` (above), and the five malformed values in the CLI test; refused before write.
- Blank title (`" "`), two-line title: refused before the counter moves (`list initiatives` shows no new row).
- `add` with an INI id in the mission slot and an unknown INI: one-line refusals, exit 1.
- Duplicate mission inside one request, and a mission in another initiative: nothing written.
- Tests commits: `f4423de`, `23bbb30`, `eca159f`, `d2ca1c8` each precede the code that makes them pass. Built in a worktree outside the repository with its own target directory: at `eca159f` 18 of the CLI initiative tests fail; at `d2ca1c8` 12 of 33 fail (the list, show, search and sync ones), the rest guard what milestones 1 and 2 had added. No dependency added; no existing assertion weakened.
- Concurrency: `add` reads, checks and appends inside `retried` under the store lock, so a second process cannot slip a holder in between; the only gap is the two-clone case DEC-0047 accepts.

## Notes (not blocking)

See "Notebook candidates".

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0074 review, note 1"
file = "work/missions/MIS-0074-initiatives-group-missions/mission.md"
commit = "729720c"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The touches of MIS-0074 missed files the kind forced: five found by the coder (widened at `729720c`) and two test files (`tests/store/group.rs`, `tests/cli/help.rs`) found at the end, both exhaustive or exact-list tests over the kinds. The mission told the coder to search "tests included", and the author's list still left them out.

A mission that adds a record kind should list `tests/**/group.rs`-style kind matches and `tests/cli/help.rs` from the start; about one line in the author's checklist for new kinds.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0074 review, note 2"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "8318ff7"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The plain `member` line puts ` also in INI-NNNN` after the title (`member MIS-0001 draft Some title also in INI-0002`). DEC-0043 keeps the title last so a reader can take the rest of the line as the title; with the mark, a script reading `member` lines gets the title and the mark together, and a title ending in "also in INI-0002" cannot be told from the mark. Read from `Member::plain_line`; the CLI test `two_clones_that_add_one_mission_to_two_initiatives_see_it_marked_until_one_removes_it` pins the current place. DEC-0047 fixes no place, so this is a choice, not a defect.

If the view or a script needs to parse it, the decision can fix a place (a field before the title); it is a few lines in `Member::plain_line` and its tests.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0074 review, note 3"
file = "crates/minifactory-cli/src/ui.rs"
commit = "8318ff7"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`ui::kind_word` names an identifier by its prefix with `_ => "entity"`, outside the compiler's exhaustiveness check. MIS-0074 could not edit it (outside its touches) and wraps it in `shown::kind_word`, so the plain row says `initiative` while `ui` still says `entity` for an INI id wherever `ui` calls it directly. A later kind will meet the same trap.

A mission that touches `ui.rs` would give `kind_word` an arm for `INI`, drop the wrapper, and ideally derive the word from `EntityKind` so the compiler checks it; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0074 review, note 4"
file = "crates/minifactory-cli/src/shown.rs"
commit = "8318ff7"
kind = "defect"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

A mission id given where an initiative is wanted prints "give a initiative identifier such as INI-0001": the article is fixed to "a". Reproduced: `minifactory initiative add MIS-0001 MIS-0003`. It is wording only, one line, exit code right; the other kinds read correctly because none starts with a vowel.

Choose the article from the kind's name in `shown::parse`; a few lines and one test.
```

The coder's two own candidates (`ui::kind_word`, the one-line-per-ref `sync` output that a test cannot `step`) are kept: the first is note 3; the second is outside this mission's code and I did not verify it.

## Notebook upkeep

No open note in `work/notebook/` names a file this mission touched that I could match by path (`work/notebook/` holds triage files, not per-note files). Nothing proposed as `fixed` or `obsolete`.
