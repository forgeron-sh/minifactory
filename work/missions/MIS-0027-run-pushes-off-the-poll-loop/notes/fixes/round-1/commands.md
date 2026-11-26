# Fix round 1: commands

At the tests commit 5ca0259 (code of 661a838):
- `cargo test -p minifactory-store --test store sync::`: 9 passed, 1 failed (`a_write_does_not_wait_for_a_push_in_progress`: "the push ended first, so the write proves nothing")
- `cargo test -p minifactory-cli --test cli -- run_sessions::the_end_save run_sessions::a_folder_is_saved_while`: 0 passed, 2 failed (end save: "DRV-0001 not saved by SES-0001: .../minifactory.lock is held by another writer"; while running: the agent's listing was "")

After the first store change (symbolic refs refused): `cargo test -p minifactory-store`: 148 passed, 4 failed (contents::bad_content_pushed..., names::a_symbolic_ref_pushed..., names::fix_refs_to_a_counter..., names::refs_holding_another_kind...): each pushes a symbolic ref. Fixed by following symbolic refs; then 152 passed.

At cb3676b:
- `cargo fmt --all --check`: exit 0
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, no warning
- `cargo test --workspace`: exit 0; CLI unit 101, CLI end-to-end 262 passed 1 ignored, model 236, store 0 and 152, doc tests 0, 1, 2
- `cargo test -p minifactory-cli --test cli run`, 5 runs: 78 passed, 1 ignored each; 62.5 to 63.4 s
- `cargo test -p minifactory-store --test store sync::`, 5 runs: 10 passed each; 6.2 s
