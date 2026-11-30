# Fix brief 1, MIS-0061

- Mission: MIS-0061. Reviewed commit: `8876a97`. Round 1 of 3.
- Items, in working order: 1.1.
- Everything not listed here is a note in `review.md` and is not to be touched in this round.
- Keep every existing assertion.

### Item 1.1: Stop naming the removed `board` command in `src/`

- **Blocks because:** the checklist line "No removed name is left in `src/`, `instructions/`, the guide or the README, except in a test that checks it is refused." is false: five doc comments outside tests still name `board` as a command, and two of them say it exists.
- **Evidence:** at `8876a97`:

  ```
  $ grep -rnE '`(board|inbox|overview)`|question answer' crates/minifactory-cli/src crates/minifactory-cli/instructions docs/getting-started.md README.md | grep -v 'tests\.rs\|/tests/'
  crates/minifactory-cli/src/read.rs:1://! The read commands: `list`, `show`, `log` and `board`. None of them writes.
  crates/minifactory-cli/src/read.rs:762:/// `board`, over `store`.
  crates/minifactory-cli/src/view/app.rs:124:/// An open detail: the text of `board` or `show` for one item.
  crates/minifactory-cli/src/view/model.rs:392:/// A detail cut into what `board` or `show` print and the block of log lines that ends
  crates/minifactory-cli/src/view/model.rs:404:/// What Enter opens: the text of `board` for a mission, of `show` for anything else, read
  ```

  The report says the same grep "returns nothing"; it matched `minifactory board` only.
- **Actor:** a coder or reviewer reading `read.rs` or the view's model, who is told a `board` command exists.
- **Expected:** no comment or string in `crates/minifactory-cli/src/` (tests excepted), `instructions/`, `docs/getting-started.md` or `README.md` names `board`, `inbox`, `overview` or `question answer` as a command; the comments say what the code reads now (the board part of `show`, via `board_in`).
- **Scope:** `crates/minifactory-cli/src/read.rs`, `crates/minifactory-cli/src/view/app.rs`, `crates/minifactory-cli/src/view/model.rs`. Comments only; no behaviour change.
- **Proof of done:** the grep above prints nothing at the new head; `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass. No new test: the item changes comments only.
- **Non-goals:** the word "overview" for the screen of `view --all` and the module name `overview` (not a command name); the Rust names `board_in`, `read_board`, `Board`. Renaming them is not asked.
- **Depends on:** none.
