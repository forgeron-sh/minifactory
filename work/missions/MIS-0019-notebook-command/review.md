# MIS-0019 review

Reviewed head: `28cee2f` on `claude/mis-0019-notebook` (pull request #36, base `claude/charming-keller-nq6s5p`). The standard is `mission.md` at that head. Lane `light`.

Review started 2026-11-25 17:00 UTC, finished 17:04 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands.

## Commands

At `28cee2f`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 72, 180, 184, 0, 121, 0, 1 and 2 tests, 560 in all, 0 failed |

## Checklist

M is `crates/minifactory-model/src/entity/tests.rs`, G is `crates/minifactory-model/src/glob/tests.rs`, C is `crates/minifactory-cli/tests/cli/create.rs`, E is `crates/minifactory-cli/tests/cli/notebook.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Touches kept and shown; older snapshot reads back with none and equals its replay; fail before | M `a_mission_records_its_touches_and_an_older_one_reads_without` (older JSON written back byte for byte), `an_older_mission_snapshot_reads_back_unchanged_and_equals_its_replay` (snapshot after `Validated`, `Started` equal to `replay`, written back identical); C `a_plan_with_touches_shows_them_and_one_without_shows_none` (text and JSON). Tests commit `a5187b9` declares `touches` without serde defaults and the plan refuses the key, so all three fail there | yes |
| Glob matches and refuses each listed case; fail before | G: eight tests, one per case of milestone 1 (exact, `*` in a segment, `*` not crossing `/`, `**` start, middle, end, `**/` zero segments, no match). The stub at `a5187b9` returns `false`, and each test asserts at least one match | yes |
| Default lists every open note only; `--all` adds fixed and obsolete | E `open_notes_by_default_and_all_adds_fixed_and_obsolete` (exact lines, and a note only in an earlier save absent) | yes |
| `--for` keeps matching notes; without touches says so and lists every open note | E `for_a_mission_keeps_the_notes_its_touches_match` (one match, with `--all`, a glob matching nothing), `for_a_mission_without_touches_says_so_and_lists_every_open_note` | yes |
| Unreadable: no front matter, no `file`, unknown status, in every mode | E `unreadable_notes_are_listed_in_every_mode` (five modes), and `assert_unreadable` in every listing test | yes |
| No notebook: one line, exit 0; refused role: exit 1, one line | E `no_notebook_drive_says_how_to_create_it` (text and JSON), `a_reader_restricted_notebook_refuses_a_role_outside_its_readers` (coder, author, fixer refused; reviewer allowed) | yes |
| Text and `--json` same notes; writes nothing | E helper `listed` rebuilds the lines from JSON and compares; helper `notebook_as` compares `state_of` before and after every run, refusals included | yes |
| Preserved behaviour | `git diff` of the base: `create.rs` and `main.rs` only gain lines, no assertion removed or changed; whole suite passes. `read.rs` moved the drive's `content:` label into its closure: drive output unchanged, its tests pass | yes |
| fmt, clippy, tests, code rules | commands above; no unwrap, panic, `let _ =` or unchecked index in new non-test code (`glob.rs` indexes through `get`); the `StoreError` match in `notebook.rs` lists every variant; errors go through `Failure`/anyhow; no dependency added | yes |
| Report maps each line | `report.md`, checklist table and commands | yes |

## What I tried to break

- **Glob edges** (Review focus, milestone 1), with the function compiled alone: `a/**` against `a` (no match, as the report says) and `a/` (match); `**` and `*` against the empty path (match); `a*b*c` against `a/b/c` (no); `a/***/b` against `a/b` (match, `***` read as `**`); `**/**/x` against `x`; `a/**/b` against `a/xb` (no); non-ASCII segments; 50 `**/` against a 4001-character path, 0.2 ms. Every result agrees with Scope. Nothing broken.
- **Older snapshot** (Review focus): the model tests above read the pre-field JSON and write it back unchanged; `skip_serializing_if = "Vec::is_empty"` mirrors `drive`. Nothing broken.
- **A note silently missing** (Review focus), through the binary on a scratch repository: notes with a UTF-8 byte order mark, an opening fence with trailing spaces, an empty file, `status = ["open"]`, `status = "Open"`, and a note in a subfolder with no text. Each of the first five is listed as `unreadable` with a reason; the subfolder note is listed with an empty text column. A binary file cannot reach the command: `drive save` refuses it. No note dropped.
- **Writes nothing**: refs and `git status` hashed before and after runs as the human and as `coder`: identical. `--for` an unknown mission and a malformed identifier: exit 1, one line.

## Process checks

- Tests before code: `a5187b9` (tests, stub `glob`, field without defaults) before `202a9e7`; `50a893b` (end-to-end tests) before `27b1c4f`.
- Touches: every changed file is in `touches`, besides the mission's own `report.md` and `notes/`.
- No dependency added; no existing assertion weakened.
- Branch not moving: `origin/claude/mis-0019-notebook` is `28cee2f`.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0019 review 1, note 1"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "28cee2f"
kind = "trap"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

The front matter parser accepts trailing spaces on the closing `+++` (it trims the line) but not on the opening one, and a UTF-8 byte order mark before the opening fence makes the note "no front matter". A reviewer whose editor adds either gets the note listed as unreadable, never dropped, so the accepted risk of the mission covers it; the reason given ("no front matter between +++ lines") does not point at the cause. Reproduced on a scratch repository with `printf '+++  \n...'` and `printf '\xef\xbb\xbf+++\n...'`, then `minifactory notebook`.

A later mission could trim the opening fence and strip a BOM, a few lines.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0019 review 1, note 2"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "28cee2f"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`find` skips every drive whose snapshot cannot be read (`matches!(store.read::<Drive>(..), Ok(Some(..)))`), so a notebook drive whose ref is corrupt or unreadable makes `notebook` print "no drive named notebook; a human creates it" and exit 0, and following that advice creates a second notebook. Not reproduced; the comment says `list drives` reports the bad drive.

A later mission could fail with one line when a drive cannot be read, or say that one could not; small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0019 review 1, note 3"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "28cee2f"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`notebook.rs` copies `diff.rs`'s `failure`, with the full `StoreError` match, because `diff.rs` was outside the mission's touches (the coder says so in the report). Two copies must be kept in step when a variant is added; the exhaustive match makes the compiler flag both, so nothing is lost silently.

A later mission could share one "a drive read under its readers rule" helper; small.
```

## Notebook upkeep

Open notes on files this mission touched: NB-0005 (`entity.rs`, duplicate identifiers in the consistency check) and NB-0066 (`main.rs`, warning about a planted agent). This mission changes neither behaviour: both stay `open`.
