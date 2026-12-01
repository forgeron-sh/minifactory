# Review of MIS-0074

Reviewed head: b8033a8 (coder work a83cf36..b8033a8, lane `full`).

**Verdict: valid.** No blocking finding. No chore pending: the report maps every checklist line.

## Commands at b8033a8

| Command | Result |
| --- | --- |
| `cargo fmt --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | passes |
| `cargo test --workspace` | 0 failed: model 359, store 476, CLI 659 (1 ignored), others 307, 1, 2, 0, 0 |
| `grep -in debt crates/minifactory-model/src/note.rs` | prints nothing |
| `git diff a83cf36..HEAD` for added `_ =>` | none |

## Checklist

All 15 lines are covered by the tests the report names, which I read: `id/tests.rs`, `flow/tests.rs`, `tests/store/objects.rs` (`ref_names_are_exactly_those_of_dec_0009`), `tests/cli/read.rs` (`show_of_a_debt_*`, `log_of_a_debt_*`, `logs_of_a_debt_*`), `note/tests.rs` (title, body, links, priority and effort, author, scope), `debt/tests.rs` (claims, moves, statuses, time, `validate`, JSON, `replay`). Each role x event and role x scope cell is a distinct case, and the boundary values (120/121, 2048/2049, 6/7/40/64/65) are tested.

## What I tried to break

- Scratch crate outside the repository, depending on the model by path: JSON round trip of a debt (equal); a reviewer's `Obsoleted` with a line break in the reason (refused); `Fixed` then `MovedToProject` (accepted, result `Project`, still passes `validate`). Held.
- A title holding U+2028 (line separator) is accepted: `char::is_control` does not cover it. Note below, not a block: the checklist names line break, escape, blank only.
- Reading the public API: `Debt` fields are public, so a caller can build a debt that skips `write`; `validate` is the gate for those, and it re-checks content, links, claims, record, times. No bypass inside the mission's rules.

## Full lane

- New tests against code before the change: at a83cf36 the new tests do not exist and the items they name do not exist, so they fail by not compiling. The only new test that passes by design on old behaviour is `a_debt_ref_does_not_change_*` (preserved behaviour), as the report says.
- Existing tests: no assertion removed or weakened. Removed lines are two import lines and one `unreachable!()` arm that gained `Debt` (`group.rs`, `objects.rs`), all allowed by the checklist.
- Tests commits compile alone: no (milestone 2's tests commit c282833 fails with `cannot find type Role`; the others name new items). The report states this; the mission asks tests first, each failing before code. Note only.
- Touches: every changed file is inside `touches` (plus the mission's own `notes/` and `report.md`). No dependency added.
- Concurrency tests: nothing new concurrent; not rerun five times.

## Notebook candidates

```markdown
+++
id = "NB-NEXT"
status = "open"
source = "MIS-0074 review 1, note 1"
file = "crates/minifactory-model/src/note.rs"
commit = "b8033a8"
kind = "defect"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`check_line` uses `char::is_control`, so a title or reason holding U+2028 or U+2029 (a pasted line separator) is accepted although the field is one line. Reproduced with `Debt::write(..., "t\u{2028}x", ...)`, which returned Ok. It does not fail a checklist line, which names line break, escape and blank.

A later mission would also refuse Unicode line and paragraph separators in `check_line`; small.
```

```markdown
+++
id = "NB-NEXT"
status = "open"
source = "MIS-0074 review 1, note 2"
file = "crates/minifactory-model/src/note/tests.rs"
commit = "c282833"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Tests commits of this mission do not compile alone (c282833: `cannot find type Role`), so no test commit shows a run-time failure, only a compile failure. Reproduced by building c282833 in a worktree.

If the process wants a failing run before code, the mission should ask for stubs; otherwise the rule should say compile failure counts.
```

## Notebook upkeep

No open note on the files this mission touched is fixed or obsolete by this change; NB-0152, NB-0153, NB-0165, NB-0186, NB-0189, NB-0197 and NB-0207 stay open.
