+++
id = "MIS-0241"
title = "Flow: when the coder finishes, its session pushes the mission branch and writes the step, and the server opens the change"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0064", "DEC-0107", "DEC-0110", "DEC-0109"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "work/decisions/DEC-0110-the-cli-is-the-factory-and-the-server-starts-the-work-by-itself.md",
  "work/missions/MIS-0155-the-change-and-the-pull-request-opened-by-the-server/report.md",
  "crates/minifactory-cli/src/milestone.rs",
]
touches = [
  "crates/minifactory-cli/src/milestone.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/worktree.rs",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0155 gave the server the `checks` and `human` states and the code backend that opens a pull request when the flow asks for it. After this mission the coder's own session closes the loop from its worktree: when its last milestone is done it pushes the mission branch to GitHub, and the report reaches the server as the step that makes the server open the change and move the mission to `checks`. The coder's instructions say so, and nothing runs locally to merge or check (DEC-0110).

## Scope

**Out of scope.**
- Reading checks, fix rounds and merging: MIS-0156 to MIS-0158.
- The runner that launches the session: MIS-0170.

**Accepted risks.**
- The push uses the session's git credentials on the machine; a session without push rights ends with the failure on one line, and the job fails.

**Review focus.**
- A mission whose branch is pushed but whose step is not written: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Push and step, tests first.** The coder's final command pushes the branch of the mission (`minifactory/MIS-NNNN`, DEC-0022) and, only if the push succeeded, writes the step that asks the server to open the change; a failed push writes nothing and prints the cause on one line.
2. **Instructions.** The coder's instructions name the command as the last step and say that no local merge or check run is left to do.

## Checklist

- [ ] With a bare repository as the remote, the coder's final command pushes `minifactory/MIS-NNNN` and the mission is in `review`, shown by a CLI test; `review` to `checks` is the server's, shown by MIS-0155's test.
- [ ] With a remote that refuses the push, no step is written and the mission stays `in progress`, shown by a CLI test.
- [ ] The coder instructions file names the command and says there is no local merge, shown by a test on the file.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0155 and MIS-0147 merged.
- Existing code to reuse: the branch naming and worktree helpers in `worktree.rs`. If the final step does not exist as a command, add it to `milestone.rs`; stop if it needs a protocol change MIS-0155 did not make.
