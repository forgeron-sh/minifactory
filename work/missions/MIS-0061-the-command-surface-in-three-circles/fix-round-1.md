# Fix round 1, MIS-0061

Reviewed commit `8876a97`; brief `fix-brief-1.md`; fix commit `c170f0c`.

## Item 1.1: stop naming the removed `board` command in `src/`

- **Was wrong.** Five doc comments named `board` as a command: `read.rs:1` and `:762`, `view/app.rs:124`, `view/model.rs:392` and `:404`. The evidence reproduced at `8876a97` (the grep of the brief printed those five lines).
- **Changed.** Comments only, in `read.rs`, `view/app.rs`, `view/model.rs`: they now say `show`, and the board part of `show` (`board_in`) where the code reads it. No behaviour change.
- **Tests.** None added, as the brief says; there is no test to fail on the reviewed commit. Proof of done is the grep.
- **Siblings.** The brief's grep over `src/`, `instructions/`, the guide and the README, plus the same without backticks (`grep -rnw 'board|inbox|overview|question answer'`, filtered of `board_in`, `read_board`, `.board()`, `Board`): what is left is the data concept "board" in comments and a message (`cannot read the board of`), the word "overview" for the screen of `view --all` (the brief's non-goal), and the module name `overview`. None names a command.
- **Side effects.** Comments only; nothing else can change.

## Commands on c170f0c

| Command | Result |
| --- | --- |
| grep of the brief | prints nothing (exit 1) |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | 0 failed: 355 unit, 538 cli (1 ignored), 283 model, 277 store, doc 1 and 2 |

## Commits since the reviewed head

`fc908df` (review branch, merged), `c170f0c` (the fix).

## Not done

Nothing in the brief. The non-goals (the word "overview", the Rust names) were left.

## Notebook candidates

None.
