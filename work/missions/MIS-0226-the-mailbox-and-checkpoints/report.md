# MIS-0226 report

## What was built, milestone 1

The model gains two pure pieces in `minifactory-model::friction`. `mailbox` groups entries (reports, alerts of severity `inspection`, declined review tickets) by kind and target in order of first appearance, counting repeats and the sessions they came from. A group is recurrent at three entries from two sessions. `immediate` says which entries go to the Inbox at once: a `tool-failed` report, and an `instruction-conflict` report that cites a `DEC-NNNN` in its evidence. `checkpoint` parses one file of `rules/inspection/*.toml` (name, view, `[thresholds]` green and orange, recommendation), refuses unknown keys, empty fields and disordered thresholds, and `check_view` refuses a view that is not in a given list.

`minifactory rules check` now also reads `rules/inspection/*.toml` of the worktree. Each valid file adds one line `checkpoint <name> view <view> ok` and a `checkpoints` key in the JSON. A bad file or an unknown view fails on one line naming the file and the view. A repository with no such directory prints exactly what it printed before. The views known are the builtin ones of `events` plus the `.sql` files of the user's views directory.

## Differences from the mission text

- Touches refreshed (the coordinator asked for it): `checkpoints.rs` (new), `rules.rs`, `events.rs` (`known_views`), `output.rs` (`add_checkpoints`) and `main.rs` (one `mod` line). The mission's touches did not reach `rules check`, which its checklist requires. The CLI change is small to ease the rebase on MIS-0147's second PR.
- Evidence is not part of the grouping key: it differs on every occurrence (event ids, paths), so keying on it would never group a repeat. A group collects its distinct evidence instead. A report's target is the first line of its evidence, else what it observed.
- Thresholds are two numbers, `green` and `orange`, for a measure where less is better; above `orange` is red.
- Not done: the ten first checkpoints of DEC-0091. Their views (flaky tests, fix rounds, cost per mission and so on) do not exist yet and a checkpoint with an unknown view fails `rules check`; they come with MIS-0212 and MIS-0227. No Inbox row is written yet: `immediate` is the pure judgement, the writing belongs to the slice that reads reports from the warehouse.

## Checklist

- Three `tool-slow` reports on one command from two sessions form one group of count 3, recurrent; a `tool-failed` report is immediate: `three_slow_reports_on_one_command_from_two_sessions_make_one_recurrent_group`, `a_failed_tool_goes_to_the_inbox_at_once` (`cargo test -p minifactory-model friction`, 10 passed).
- A checkpoint naming an unknown view fails `rules check` naming file and view: `a_checkpoint_naming_an_unknown_view_fails_rules_check_naming_the_file_and_the_view` (`cargo test -p minifactory-cli --test cli rules`, 53 passed).
- Clippy, the workspace suite and the product checks are left to CI.

## Dependencies

None added.
