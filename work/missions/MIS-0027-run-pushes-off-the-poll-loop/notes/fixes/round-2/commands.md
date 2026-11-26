# Fix round 2: commands

At the tests commit f46f914 (code of c110104):
- `cargo test -p minifactory-store --test store sync::a_clean`: 1 passed (before the authority answers), 1 failed (REPRO-C: "cleaned content on the authority (Ok(()))", content `d2dddd1f…`)

At f46f914 plus the guard of d7fec51 (worktree, own target directory):
- the same filter: 2 passed (before answers, after landed), 1 failed (REPRO-C)

At d7fec51:
- `cargo fmt --all --check`: exit 0
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, no warning
- `cargo test --workspace`: exit 0; CLI unit 101, CLI end-to-end 262 passed 1 ignored, model 236, store 0 and 155, doc tests 0, 1, 2
- `cargo test -p minifactory-store --test store -- sync:: clean::`, 5 runs: 26 passed each; 8.2 to 8.6 s
- `cargo test -p minifactory-cli --test cli run`, 5 runs: 78 passed, 1 ignored each; 62.5 to 63.3 s
