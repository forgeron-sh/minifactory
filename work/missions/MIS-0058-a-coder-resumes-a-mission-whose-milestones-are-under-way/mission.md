+++
id = "MIS-0058"
title = "A coder resumes a mission whose milestones are under way"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0017", "DEC-0021", "DEC-0026"]
context = ["CLAUDE.md", "work/decisions/DEC-0017-questions-go-through-the-inbox.md", "work/decisions/DEC-0021-orchestrator-defaults.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/orchestrate.rs", "crates/minifactory-cli/instructions/coder.md", "docs/getting-started.md"]
touches = [
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/tests.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/run_questions.rs",
  "crates/minifactory-cli/tests/cli/orchestrate.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

The first run with a real agent (2026-11-30, on a demo project) stopped a coder mid-mission: its shell commands were refused by a hook of the human's own Claude Code configuration, so it ended with MIL-0001 started and tests written. The mission is `running` at round 0. From there no session can ever continue it:

- `run <MIS> coder` is refused by `fits` in `run.rs`: "its milestones are under way, and a coder starts only on a ready mission". `turn` gives `Turn::Milestones`, which no role matches.
- `orchestrate <MIS>` stops at once on `Turn::Milestones` ("the coder ended with milestones under way"), even at the start of a run, when no session was launched by it.
- `mission hold` then `release` puts it back to `running` at round 0, so nothing changes. The only way out is to abandon the mission.

This contradicts DEC-0017 (accepted): once a question is answered, "`run` launches it and passes the question and its answer to the session, which resumes from its notes". A coder that asks during its milestones leaves the mission `running` at round 0, so after the answer `run` refuses it. It also contradicts the coder's own instructions (`instructions/coder.md`, "Resuming": "after a crash, a question or a restart").

After this mission a coder session may be launched on a mission `running` at round 0, to resume, and `orchestrate` launches it when its run starts on such a mission.

## Milestones

1. **`run` resumes the coder.** `fits` accepts `Role::Coder` when `turn` is `Turn::Milestones`. Every other check of `run` stays as it is and still applies to that coder: the refusal while a question of the coder waits (DEC-0017), the lane check, the worktree warning. Any other role on such a mission is refused as now, with a fix line that names `minifactory run <MIS> coder`. Keep `Turn::Milestones` as its own variant: `view` and the queue use it. Unit tests in `run/tests.rs` for `fits`: coder accepted at running round 0; reviewer, fixer and author refused with the coder's command as fix; coder still refused at running round 1 or more (that is the fixer's turn). A CLI test in `tests/cli/run.rs` launches a stand-in agent as coder that starts a milestone and exits, then launches the coder again and sees it run.

2. **The answer to a coder's question resumes it.** A CLI test in `tests/cli/run_questions.rs`: a coder at running round 0 asks a question and exits; `run` refuses the coder while it waits; the human answers; `run` launches the coder with `MINIFACTORY_ANSWERS` naming the question. Reuse the helpers of that file.

3. **`orchestrate` resumes the coder at the start of a run, and only then.** In `next_step` (`orchestrate.rs`), on `Turn::Milestones`:
   - with no session launched by this run (`last` is `None`), launch the coder;
   - after a session launched by this run, stop as now with "the coder ended with milestones under way" and the board as next. A coder that ended mid-way within one run is something the human looks at before more sessions are spent; running `orchestrate` again resumes it.
   Update the two existing unit tests in `orchestrate/tests.rs` (`running_at_round_zero_stops_for_the_board` becomes a launch of the coder; the one after a moved session keeps its stop) and add one CLI test in `tests/cli/orchestrate.rs` where a stand-in coder ends with a milestone under way, the run stops, and a second `orchestrate` launches the coder and carries the mission on.

4. **The guide says how to resume.** In `docs/getting-started.md`, section 6 ("When it stops"): one short paragraph for "A coder that ended mid-way": run `minifactory orchestrate <MIS>` again, or `minifactory run <MIS> coder` from the worktree; the coder resumes from its notes. Fix the question paragraph if it says otherwise. No other edit to the guide.

## Checklist

- [ ] No variant of `Turn` or `Role` is matched with `_`.
- [ ] The refusal text "a coder starts only on a ready mission" no longer exists anywhere.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- [ ] `report.md` in this folder.

## Out of scope

- Whether `run` should refuse a second coder while a first one is still alive. If you see it does not, say so in the report; do not change it.
- The hooks of a user's Claude Code configuration; that is guide work for later.
