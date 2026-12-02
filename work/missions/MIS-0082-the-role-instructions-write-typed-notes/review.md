# MIS-0082 review 1

Reviewed head: 83db5cf (work 0b2dfcc..83db5cf, minus the merge 6e4244b). Lane light.

**Verdict: valid.** No blocking finding. No chore.

## Checks at 83db5cf

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean. `cargo test --workspace`: 2152 passed, 0 failed (the coder's count).
- Order: tests commits (b9bce7e, 0e32746, fe1a41a) precede their code commits (ca11846, 33e8a67, 6c7ad43). Files touched: the eight `touches` plus this mission's `report.md`. No Cargo.toml change. Assertions removed from `src/instructions.rs`: `"minifactory notebook"` leaves `COMMON`, and `FORBIDDEN` is widened (as the mission says); nothing else weakened.

## The commands and roles named by the texts (Review focus and request)

Read from `minifactory <cmd> --help` of the binary built at this head, and run in a scratch repository as the human:

- `note write` takes `--title --body --scope --link --priority --effort --severity --evidence --actor --level`; every template line in the three texts uses exactly the options of its type, with the spelling of the binary. Run: `note write defect ... --evidence "read only" --actor "plausible misuse" --link src/a.rs@abc1234` printed `defect DEF-0001 open project t`; a debt with `--severity` was refused ("a debt takes no --severity"), as the texts say.
- `question ask "<q>" --option ... --scope project --blocking false` exists and printed `question QST-0001 asked project - q?`. `notes --scope`, `notes --for`, `note claim <ID> --link`, `note fix`, `mitigate`, `obsolete <ID> <REASON>`, `archive`, `move-to-project` exist with these spellings. `minifactory decision propose` (named by the reviewer text) exists.
- Roles, read in the model (`debt.rs`, `defect.rs`, `risk.rs`, `trap.rs`, `plain_note.rs`, `note.rs::check_scope`): `fix`, `mitigate`, `obsolete`, `archive` and `move-to-project` are reviewer or human (`is_reviewer_or_human`); `claim` is accepted from a coder or fixer with a code link, a fix item or a milestone (`is_claim_link`); `accept` is human only; writing at `project` is reviewer or human; an agent writes at its own mission. The guide and the texts match. `obsolete` applies to debt, defect, risk, trap and `archive` to a note, as the texts say.
- Version: `instructions/VERSION` reads `2.0.0`; `CHANGELOG.md` opens with `## 2.0.0 (2026-12-02)` above 1.4.0; the test `the_author_reads_notes_and_the_changelog_opens_with_the_major_version` reads both files with `include_str!` and asserts `2.0.0` and the order. No other place in the code holds a version number.
- No `notebook` or `Notebook` remains in the four texts (grep); `findings/` appears only as linked detail.

## Checklist

| Line | Covered by |
| --- | --- |
| 1 templates | `the_writing_texts_give_one_template_per_type`, `..._non_blocking_question_line`, `..._say_where_long_detail_goes`, `..._are_the_same_apart_from_scope_and_detail` |
| 2 coder, fixer | `each_text_names_the_commands_of_its_role`, `the_coder_and_the_fixer_name_no_notebook_and_claim_with_their_item` |
| 3 reviewer | `each_text_names_the_commands_of_its_role`, `the_reviewer_rules_on_the_notes_of_the_mission_scope` |
| 4 four texts | `COMMON` and `FORBIDDEN` in `each_text_names_the_commands_of_its_role`, `no_text_names_a_file_of_this_repository_or_a_rust_tool` |
| 5 preserved | `the_embedded_texts_name_only_commands_of_the_binary`, merge round test, `tests/cli/instructions.rs`, all unchanged and passing |
| 6 version | the test above; `cat instructions/VERSION` is `2.0.0` |
| 7 doc comment | read in `src/instructions.rs`, matches the report |
| 8 guide | read: the rows and the output line match the binary; no test, as the mission accepts |
| 9 checks | commands above |

## What I tried to break

- A template option of another type, or a missing one: refused by the binary as above; the texts hold none.
- A role mismatch for a move in the reviewer text: none found in the model.
- The coder's note on an untouched file: the reviewer text reads `notes --scope <MIS-ID>` as well as `--for`, so it is found.

## Notebook candidates

None.

## Notebook upkeep

No open note on a file this mission touched was proposed for a change.
