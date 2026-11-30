# Review 2, MIS-0061

- Reviewed head: `bb2c1a2` (fix commit `c170f0c`; previous review at `8876a97`).
- Standard: `fix-brief-1.md`.
- Verdict: **valid**. Blocking findings: none. Chores: none.

## Items

| Item | Proof of done at `bb2c1a2` | Verdict |
| --- | --- | --- |
| 1.1 Stop naming the removed `board` command in `src/` | `grep -rnE '`(board\|inbox\|overview)`\|question answer' crates/minifactory-cli/src crates/minifactory-cli/instructions docs/getting-started.md README.md \| grep -v 'tests\.rs\|/tests/'` prints nothing (exit 1) | fixed |

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | 0 failed: cli unit 355, `tests/cli` 538 (1 ignored), model 283, store 277, doc 1 + 2 |

## Process

- Commits since `8876a97`: `fc908df` (review 1, from this branch), `c170f0c` (the fix), `bb2c1a2` (fix-round-1.md).
- The fix touches `read.rs`, `view/app.rs`, `view/model.rs`, the item's scope; comments only, no code, no test or assertion changed.

## Fix diff

Read in full (5 lines). Nothing blocks. One wording point: `view/model.rs:404` still ends "Both are the commands' own output", while the mission's half is now the board part of `show` rather than a command's whole output; and the line runs past 100 columns. Note below.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0061 review 2, note 1"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "c170f0c"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The doc of `detail` says a mission's detail is "the board part of `show`" and then "Both are the commands' own output": since `show <MIS-ID>` now prints the board and the mission body, the view's detail for a mission is not what `show` prints. A reader may expect the two to match.

Reword the comment, or make the detail call `show_in` for missions too if the human wants them equal (DEC-0041's output mission).
```

The seven candidates of `review.md` stand.
