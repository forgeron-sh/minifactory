# MIS-0239 report

`minifactory settings show` prints every key of the Settings, one `key value` line each (and `--json` as a `settings` object), and `settings set KEY VALUE...` changes one key as a human step. The value is the words after the key, so `settings set gate.triage-ticket veto 1d` needs no quotes. Keys are `model.<role>`, `effort.<role>`, `fix-rounds`, `merge-method`, `gating-workflow` and `monthly-budget` (`none` clears them), `pull-request-label`, `sessions-at-once`, `steward-every`, `inspection-every`, `budget-warning`, `transcript-days` and `gate.<gate>`. A key or value of the wrong form is a usage error naming the key, the value and the expected form. Ranges and fixed gates are judged by the server and shown with the key and value in front of its message. An agent role is refused before anything is sent, and the steward may run `show` only.

## Checklist

- Fixed gates refused: `a_fixed_gate_set_to_anything_but_human_is_refused_naming_the_gate` (CLI) sets `gate.accept-decision auto`, `gate.cut-release auto` and `gate.accept-risk veto 1d`. The server's own tests of MIS-0180 (`a_fixed_gate_set_to_anything_but_human_is_refused_naming_the_gate`, the policy function) cover the hand-edited record; this mission did not touch them.
- Runner token refused, human token succeeds: `a_runner_token_is_refused_by_the_server_and_a_human_token_succeeds`. An agent role is refused: `an_agent_role_is_refused_and_nothing_is_written`.
- A role's model in Settings is the one a run request carries: not done, see below.
- Local gates, as run: `cargo fmt -p minifactory-cli`, and `cargo test -p minifactory-cli --test cli`, which ended `596 passed; 1 failed` (the help listing test, fixed by adding `settings` to its list) and then `help::` `10 passed`; the 7 settings tests pass. Clippy and the workspace suite are left to CI.
- Out of touches, by refresh: `crates/minifactory-cli/src/main.rs` was added to the mission's touches because the command is dispatched there, and the mission status was set to `ready` as asked by the coordinator.

## Milestone 2 is not done

`run` takes no request yet (DEC-0110: "queue not available yet"), so there is no request to carry a model. `agent.toml` `[models]` is still read by `agent_readiness` and the Project page; the coordinator decided this mission stops at milestone 1 and replans milestone 2 inside the slices that build the run queue (MIS-0165 to MIS-0167), where the model of a request is first needed. `agents list` already reads the model from Settings. The grep for model names in `crates/minifactory-cli/src` hits only `view/factory.rs` (the cycle `opus, sonnet, haiku` of the Settings page) and the example in `init.rs`.
