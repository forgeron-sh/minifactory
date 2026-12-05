# MIS-0189 report

`agents <name> run` exists. A mission agent (author, coder, reviewer, fixer) is refused naming `minifactory run <MIS-ID>`. An agent with no skill (inspection, product, bench) says so. The steward, the one factory agent with a skill, asks for a job on the project root; the server has no queue yet, so the answer is "queue not available yet", the same as `run`, and nothing is written, so no worktree or branch can be left behind.

The mission assumed `run` would launch the session locally. DEC-0110 forbids that: `run` and `agents <name> run` only ask, and a runner executes. The session on the project root with no worktree or branch therefore moves to MIS-0170 (the runner), once MIS-0166 and MIS-0167 give the queue. The mission was changed to say so before it was set ready, and its touches shrank to the files this slice changes.

Checklist: the three refusals are proved by the unit tests `a_mission_agent_run_names_the_mission_command`, `a_factory_agent_without_a_skill_says_so` and `the_steward_run_waits_for_the_queue` in `crates/minifactory-cli/src/agents.rs` (`cargo test -p minifactory-cli --bin minifactory -- agents::tests`). Output: `a_mission_agent_run_names_the_mission_command ... ok`, `a_factory_agent_without_a_skill_says_so ... ok`, `the_steward_run_waits_for_the_queue ... ok`, and the seven digest tests still ok. Clippy and the full suite are left to CI.
