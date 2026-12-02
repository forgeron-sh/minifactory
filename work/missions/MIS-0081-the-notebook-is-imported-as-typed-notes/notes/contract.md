# MIS-0081 contract

Variants: the 13 kind values x 3 old statuses; the 25 fixtures; each of the ten skip reasons; the four agent roles x inside and outside a repository; plain, human and JSON forms; first run, second run, crash state, dry run before and after.

## Milestone 1 (`src/note/import/tests.rs`, fails on the stub)
- Mapping: kind table x status table (`each_kind_maps_*`), each fixture in full (`each_fixture_plans_*`, with `every_fixture_that_is_a_note_is_covered_*`). README and TRIAGE: "no front matter".
- Title: slug, no slug, 119/120/121 characters, slug over 120, blank slug. Body: trimmed outer lines, line order, `none` disposition, over 2048 bytes both edges, control character.
- Links: code link needs file without whitespace and a commit `check_link` accepts (NB-0017, NB-0018 fixtures; synthetic commits: 6 digits, upper case, word, sentence; file: tab, `..`, empty; one of the two only).
- Properties: Defect keeps both, Risk the actor, others none; values that are not exactly the model's stay lines.
- Skips: one synthetic file per reason (ten), id of three and five digits, each known key not a string.
- Ruling: id or status that is not a string is reported by `field` ("its id is not a string"); why: reuses the reader of `notebook`; if wrong: only the wording.
- Ruling: unknown key and non-string key are checked after id, status and kind.

## Milestone 2 (`tests/cli/note_import.rs`)
- Human gate: four roles x inside/outside a repository, exit 3, one line naming `note import` and DEC-0010, store not opened.
- No notebook drive: exit 1, nothing written. Import of the fixtures: each type/status/title/links, risk mitigated, trap obsolete with reason, note archived, question answered, all questions non-blocking, scope project, author human.
- Output: plain one line per file in path order and the count line; JSON; human form with count line, skipped lines and the next step. Skipped-only drive: `state_of` equal. Duplicate id: second skipped naming the first path.
- `marker.rs` and `race.rs`: one row each.

## Milestone 3 (same file)
- Second run: `already` for each, `imported 0`, `state_of` equal. Hand-made first-status note linking a fixture whose plan is fixed: `completed`, reads back fixed, no second note. Dry run before (would-import, dry-run, `state_of` equal) and after (already).
- Ruling: a found note of another type than the plan is `already` (the plan's move may not exist for it).
- Ruling: dry-run counts count what would be done.
