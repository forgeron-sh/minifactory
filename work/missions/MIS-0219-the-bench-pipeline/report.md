# MIS-0219 report

## What was done

The bench (`BEN`) is an entity of the model, the protocol and the server, and the `bench` agent's stages run through `minifactory agents bench run <BEN-ID>`.

Milestone 1, the model (`crates/minifactory-model/src/bench.rs`). A bench holds its kind (`tech`, `product`, `process`), who asked, what it is for, the problem, constraints, weighted criteria (`must`, `high`, `low`), the script every try is measured by, its options (each dropped with a reason or tried), the research entries it wrote, the workshop rounds (who, where, what was said, what changed) and the recommendation. States are `asked`, `researching`, `trying`, `workshop`, `recommended`, `decided` and `dropped`. The events are `Framed`, `Researched`, `Tried`, `Presented`, `Feedback`, `Retried`, `Recommended` and `Dropped`. Each refusal names its rule. `BenchState::waits_on_human` is true in `workshop` and `recommended`, which is the Inbox rule of DEC-0075.

Milestone 2, the pipeline. `bench new`, `list`, `show` and `drop` are CLI commands. `agents bench run <BEN-ID>` runs the next stage the bench's state calls for: frame, research (which also writes the options), try (one option per run, the last one opens the workshop), then recommend once the human has answered a round. The agent is a program named by `MINIFACTORY_BENCH_AGENT`, run as `<program> <stage> <BEN-ID> [<option>]` with the bench as JSON on stdin and the stage's result as JSON on stdout. A real session wraps itself in such a program under `.claude/skills/run-bench`; the tests give a fake. Each try runs in a throwaway detached worktree that is removed whether the try succeeded or failed.

## Decisions taken in the slice

- There is no runner yet (DEC-0110, MIS-0167), so `agents bench run` runs the stage in the process that calls it, with the agent program. When the queue exists, the same `run_stage` runs under a runner.
- The workshop and the human's choice are MIS-0220. This slice only needs one recorded round to let the recommend stage run, and `decided` is a state no event here reaches.
- The `bench` entry of `agents list` changed from "measures the factory against its benchmarks" to the DEC-0075 role, and it now has a skill.
- Files outside the listed touches that the new kind forced, as MIS-0206 did for research: the exhaustive matches in `minifactory-events/src/cli_source.rs`, `minifactory-cli/src/{logs,note,review,search,shown,read,help}.rs`, `view/ticket.rs`, `help.rs` and `tests/cli/help.rs` (the new `bench` command is classed in the Work circle), `client/cache.rs`, `model/{debt,initiative,flow,progress,stored,event/registry}.rs`, the schema `dev.minifactory.bench.recorded.v1.json`, and the counts in the debt, defect and id tests.

After the review: candidates are validated by the model before any research number is taken, a workshop that opens again waits for a new round (`presented_rounds`), and a worktree left by a killed try is removed before the next one is made.

## Checklist

- A bench walks from `asked` to `recommended` with the fake agent, one research entry and one try record per option, no worktree left: `cargo test -p minifactory-cli --bin minifactory bench::` (`a_bench_walks_from_asked_to_recommended_and_leaves_no_worktree`, which also counts `git worktree list` and the folder of tries), and `a_try_that_fails_writes_nothing_and_leaves_no_worktree`.
- The model walks the same stages and refuses each out of order event: `cargo test -p minifactory-model bench::`.
- The server judges and numbers a bench: `cargo test -p minifactory-server --test server bench`.
- The commands through the binary: `cargo test -p minifactory-cli --test cli bench`.
- Checks run locally: fmt; tests of the model, the CLI (598 end to end, 650 unit minus the warehouse tests) and the server; clippy with `-D warnings` on model, protocol, server, events and CLI. Six server tests and one CLI unit test that query the warehouse fail here because the `duckdb` binary is not on this machine's PATH; they fail the same way on `main`.

## Touches widened

Ely authorised the widening of the `touches` on 2026-12-05 (message of 21:43 UTC). They now include the files whose exhaustive matches the new `BEN` kind forces, the schema of its records, and the counts in the debt, defect and id tests.

## Tests removed

- `crates/minifactory-model/src/agent/tests.rs`, `only_inspection_product_and_bench_lack_a_skill`: renamed `only_inspection_and_product_lack_a_skill`. The `bench` agent now has a skill (`.claude/skills/run-bench`), so it leaves the list of agents without one.

## Left for follow-up slices

- The Inbox row and the Bench page (MIS-0221), the workshop commands `bench feedback`, `bench workshop`, `bench choose` and the proposed decision (MIS-0220).
- A runner that runs `agents bench run` from the queue.
