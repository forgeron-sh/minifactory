+++
id = "MIS-0010"
title = "minifactory run: launch an agent session for a role on a mission"
status = "ready"
lane = "full"
difficulty = "high"
model = "opus"
decided = ["DEC-0002", "DEC-0007", "DEC-0010"]
context = ["CLAUDE.md", "docs/direction.fr.md", "work/decisions/DEC-0002-flow-and-roles.md", "work/decisions/DEC-0010-human-gates-have-one-actor.md", "work/notebook/NB-0035-a-mistyped-role-marker-is-the-human.md", "work/notebook/NB-0048-should-the-reviewer-write-the-mission-drive.md", "crates/minifactory-cli/src/actor.rs"]
touches = ["crates/minifactory-cli/**", "Cargo.lock"]
drives = []
+++

## Objective

Today a person launches every agent session by hand and types its role marker. Add `minifactory run <MIS-ID> <role>`: it launches one agent session for that role on that mission, with the role marker set exactly, and waits for it. No vendor is decided: the program to launch comes from a local, untracked file `.minifactory/agent.toml`, with a command as a list of arguments and a prompt template using `{mission}`, `{role}` and `{lane}`. `run` itself is a human gate (DEC-0010): an agent never launches another role, or a coder could start the reviewer of its own work.

## Milestones

1. **The launch plan, tests first.** A pure function that turns the config, the mission and the role into a command, its arguments and its environment, with no process spawned. The environment sets `MINIFACTORY_ROLE` to the exact role word and removes any value inherited from the caller. A malformed or missing config is a failure that names the file and the key. `--dry-run` prints the plan and spawns nothing.
2. **Which role fits which state.** `run` refuses a role the mission is not ready for: `coder` only on a mission that is `ready`, `reviewer` only when implementation is done, `fixer` only when the last verdict is not valid. The refusal names the state and the role that fits. The rules are read from the existing board and verdict data, not copied from FLOW.md.
3. **Spawn and wait.** The session runs in the current directory, inherits stdio, and `run` exits with its status. `--timeout <seconds>` kills the session and its children and exits non-zero with a clear message. The role marker never reaches `run`'s own later commands.
4. **The human gate.** `run` is refused to an actor with an agent role, with the same failure shape as the other gates, and a test per role.

## Checklist

- [ ] `run --dry-run` prints the command, the arguments and the one environment change, and spawns nothing.
- [ ] The child's `MINIFACTORY_ROLE` is exactly the role word, even when the caller's value was another word, an agent role or empty.
- [ ] A missing or malformed `.minifactory/agent.toml` fails with the file and key named, and spawns nothing.
- [ ] Each role is refused on a mission in a state that does not fit it, and accepted in the state that fits it.
- [ ] An agent actor of any role is refused, one test per role.
- [ ] The timeout kills the child and its children, and a test shows no process is left.
- [ ] The exit status of the session is the exit status of `run`.
- [ ] `fmt`, `clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.

## Notes for the coder

Stay inside `crates/minifactory-cli/**`. Use a fake agent (a small script that prints its environment) in the tests; never call a real model. Do not write the agent's prompt text for this repository: the template is the user's. Do not add log events: a launch is not a state change here. If recording launches looks needed, say so in the report. NB-0035 explains why the marker must be exact; NB-0048 is open, do not settle it.
