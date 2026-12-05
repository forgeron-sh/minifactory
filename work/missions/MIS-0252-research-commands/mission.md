+++
id = "MIS-0252"
title = "Research: `minifactory research list`, `show` and `new` on the client"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0071", "DEC-0110", "DEC-0109"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0071-research-is-an-entity.md",
  "work/missions/MIS-0206-research-entries-staleness-and-recheck/report.md",
  "crates/minifactory-model/src/research.rs",
]
touches = [
  "crates/minifactory-cli/src/research.rs",
  "crates/minifactory-cli/src/research/**",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0206 gave the server the `RES` entry with its kinds, sources, history and staleness, and left its commands for later. After this mission `minifactory research list [--stale]`, `research show RES-ID` and `research new` work on the client: `list` shows each entry with its kind, its age and its staleness with the reason, `show` prints the finding, the sources and the history, and `new` writes an entry (kind, title, finding and at least one source) as the actor of the caller, human or agent. `research recheck` is MIS-0253.

## Scope

**Out of scope.**
- `research recheck`: MIS-0253.
- The periods in Settings: MIS-0254. Reading what changed in the code: MIS-0255. Until then staleness uses the defaults and treats no source as changed.
- The Research page: MIS-0208.

**Accepted risks.**
- `list --stale` shows only staleness by age until MIS-0255.

**Review focus.**
- An entry with no source or an unknown kind written: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The commands, tests first.** `list`, `show` and `new` through the client, with the model's own refusals shown on one line; `new` refuses an unknown kind and an entry without a source.

## Checklist

- [ ] `research new` with kind `benchmark`, a title, a finding and a path source writes `RES-0001`, and `research show RES-0001` prints it with its source, shown by a CLI test against an in-process server.
- [ ] `research new` with an unknown kind, or with no source, is refused naming the allowed kinds or the missing source and writes nothing, shown by CLI tests.
- [ ] `research list --stale` lists a watch older than its period with the reason `older than 30 days` and not a survey within its period, shown by a CLI test with a controlled clock.
- [ ] `research list` prints each entry's kind, age and staleness on one line, shown by a CLI test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0206 and MIS-0147 merged. Read the report of MIS-0206 first.
- Exists, reuse: the generic `list` and `show` for `Shown` kinds; add the `research` namespace only for what they do not give.
