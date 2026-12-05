# MIS-0232 report

`minifactory replay <case> --instructions <version> --model <name>` exists as a request. It reads the case file, validates it, checks the model name and the version, then refuses with "queue not available yet", the same answer as `agents steward run`. DEC-0110 forbids running a session on the machine the command is typed on, and the server has no queue yet (MIS-0166), so the part of the mission that runs the case in a worktree and writes its score is not done here. It belongs with the runner (MIS-0170), which can use the model types added here.

What is delivered: `minifactory_model::replay` with `ReplayCase` (name, kind regression or capability, base commit, mission as validated, reference outcome, read from TOML with unknown keys refused), `Outcome` and `Score::of`, a pure comparison of a replayed outcome with the reference (tests pass, blocks above the reference). The mission's touches shrank to the files this slice changes, and its checklist was rewritten for the queue-less reality before it was set ready.

Checklist, line by line:
- The case parses and is validated, and the score compares with the reference: `cargo test -p minifactory-model --test replay`, 8 passed.
- `replay` of a valid case is refused as not queueable yet and refs and objects are unchanged: `cargo test -p minifactory-cli --test cli -- replay`, 2 passed (`a_valid_case_is_a_request_the_server_cannot_queue_yet_and_writes_nothing`, `an_invalid_case_is_refused_before_anything_is_asked`).
- The `help` tests of the CLI still pass with the new command listed.
- Clippy was run on both crates (`cargo clippy -p minifactory-model -p minifactory-cli --all-targets -- -D warnings`). Deny and the full suite are left to CI. The full binary test run had one failure, `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, because `duckdb` is not on PATH in this session; it does not touch this change.
