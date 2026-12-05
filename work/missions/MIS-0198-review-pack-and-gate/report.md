# MIS-0198 report

Milestone 1 is one commit: the context pack, the gate, and what the CLI reads from git for them.

## What was built

- `minifactory-model` `review::pack`: `PackInputs` and `ContextPack::assemble`. The assembly is pure. A rules document carries the revision it was read at, and `assemble` refuses any that was not read at the base. `render` writes the pack as text, with the report, commit messages, change text and code comments last, as data in a fence no inner text can close.
- `minifactory-model` `review::gate`: `DiffId`, `checks_passed` and `start`, which answers `Start`, `ChecksNotPassed` or `DiffUnchanged`. The server's `merge_flow` now calls the same `checks_passed`, so the rule exists once.
- `minifactory-cli` `review::pack`: `rules_from_base` reads `CLAUDE.md` and the listed decisions from the base commit, `diff_id` takes the diff's identity from `git patch-id --verbatim`, and `diff`, `log` and `callers_of` read the rest of the pack's inputs.

## Checklist

- The pack holds `CLAUDE.md` and decisions from the base even when the branch changed them: `cargo test -p minifactory-cli --bin minifactory review::pack`, test `the_pack_holds_the_rules_from_the_base_even_when_the_branch_changed_them` on a scratch repository; the model test `a_rules_document_not_read_at_the_base_is_refused` shows the assembly refuses the rest.
- A force-push with the same tree does not start a review, a changed diff does: CLI test `a_rebase_with_the_same_changes_has_the_same_diff_id_and_a_changed_diff_does_not` (same id after a rebase onto a moved main) and model tests `the_gate_starts_on_a_first_review_and_on_a_changed_diff_only`. No orchestrator exists since DEC-0110, so the gate is tested as the pure rule the server's orchestrator will call, not through a fake agent.
- Local gates: `cargo fmt`, `cargo test -p minifactory-model review` (52 passed), the three CLI tests above, and the server's merge tests (10 passed) since `merge_flow` changed. Clippy and the full suite are left to the CI.

## Not done, on purpose

- No command and no server flow call the pack or the gate yet: the stages as sessions are MIS-0200 and the storage of the last reviewed `DiffId` comes with MIS-0199's verdict records.
- No dependency was added.

## Review round

One fix round after the one-pass review: the pack module carries an `expect(dead_code)` until MIS-0200 calls it, git failures other than "no match" are errors, the diff and the log are fenced as data, and a test builds a pack from rules read at the base, a listed decision included. The checklist line asking for orchestrator tests with a fake agent is met by the pure gate tests only, because DEC-0110 retired the orchestrator; the mission text should be amended by a human.
