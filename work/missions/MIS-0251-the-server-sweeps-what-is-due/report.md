# MIS-0251 report

Each project's server now runs a sweep every minute (`[sweep] every` in `server.toml`, at least 5 seconds) that assumes the non-blocking questions whose delay has passed. The CLI no longer assumes anything when a session asks a question.

Decisions of the slice:

- The policy is a new role, `Role::Policy` (text `policy`), which `is_human` refuses, so DEC-0010's rule of one human actor on a human gate is untouched. It is not an agent role: the CLI cannot launch it, print its instructions, or give it a turn. Adding a variant forced an arm in `instructions.rs`, `next_step.rs` and `run.rs`, which are outside the mission's touches; the arms only say "not an agent". Say so if that was not wanted.
- `Assumed` is now refused to everyone but `Role::Policy` (model rule in `stored.rs`). The server's writer refuses `Role::Policy` to any caller whose token is not the server's own `FLOW_TOKEN`, so no route, tool or message of any token kind can write it. The event keeps an empty token id.
- `model::sweep::due(questions, settings, now)` is the pure function. A declined question is never due, since the author passed it to the human on purpose.
- `server::sweep::sweep` reads the questions and the Settings, and writes each `Assumed` as one append, one transaction each. A write that finds the question moved (answered meanwhile) is skipped and read again at the next tick; any other failure is returned after the others were tried. `sweep::run` is the loop, saying a failure once on stderr until it changes or succeeds.
- Projects are opened when `serve` starts (`Server::open_projects`), so a project with no request since a restart still gets its tick; the first tick is immediate.
- The CLI test fixture of `contradict` now gets its assumption from the server's sweep on the test server, since no client can write it.

Tests removed: `only_the_non_blocking_questions_past_the_delay_are_due` (CLI unit test of `question::due`, which went with `assume_due`). It is kept under the same name and now checks the model's `sweep::due`, the function the server's sweep calls.

The mission's touches were widened, with Ely's approval, to the files `Role::Policy` forces an arm in.

## Checklist

- Three questions asked 3 days, 1 day and 1 hour ago, delay 2 days: server test `the_sweep_assumes_what_is_due_and_what_comes_due_later` (first sweep assumes the first; at +1 day the second). Pass.
- Twice and across a restart: `a_sweep_twice_and_after_a_restart_writes_each_assumption_once`. Pass.
- Blocking, answered, declined never assumed: model test `a_blocking_an_answered_and_a_declined_question_are_never_due`. Pass.
- `Assumed` refused over every transport: the writer test `no_token_kind_writes_as_the_policy_or_assumes_by_hand` (owner, human, runner), plus the HTTP, MCP and WebSocket tests `..._over_http`, `..._over_mcp`, `a_mutation_cannot_write_as_the_policy_over_the_socket`. A job token does not exist yet (MIS-0151 is not in this tree), so it is not tested. Pass.
- Policy actor and no token id: `the_assumption_is_the_policys_and_carries_no_token`. Pass.
- A failing sweep is said once and the next tick runs: `a_failing_sweep_is_said_once_and_the_next_tick_runs`, on the loop with a failing sweep closure and paused time. There is no way to make the real writer fail on demand, so the writer itself is not the failing part. Said as it is.
- `git grep -n "assume_due" crates/` hits nothing.
- Gates run here: `cargo fmt`, clippy with `-D warnings` on model and server, model tests (937), server tests (133 of 139; the 6 failures are the warehouse tests, `duckdb` is not on PATH here), the CLI `contradict` and `question` integration tests. The CLI binary's unit tests pass except `every_builtin_view_answers_on_an_empty_warehouse`, same missing `duckdb`. The full workspace suite is left to CI.
