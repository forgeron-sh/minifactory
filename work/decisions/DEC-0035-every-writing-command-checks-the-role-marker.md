+++
id = "DEC-0035"
title = "Every command that writes refuses a malformed role marker, not only the commands that derive their actor"
status = "accepted"
amended_by = ["DEC-0104"]
kind = "process"
+++

## Context

DEC-0012 refuses a `MINIFACTORY_ROLE` that is set but is not exactly an agent role, in every command that derives its actor. Commands that write but derive no actor still run with such a marker: `decision propose`, `mission new`, `init` and `sync` (NB-0061, `crates/minifactory-cli/src/decision.rs`). A session with a mistyped marker is refused at its first gate, but not at its first proposal, so the mistake goes unnoticed a little longer. No right is gained: those commands are open to every actor.

The supervising agent recommended surfacing the mistake at the first command that writes. The human approved that recommendation on 2026-11-27 and delegated the writing of this decision. It is accepted on that delegation.

## Choice

- Every command that writes reads the role marker as DEC-0012 says, whether or not it uses the actor. A command writes when it can move a ref, send to the authority, or write a file in the working tree. Those commands are:
  - `init`;
  - `agents`, without `--check`;
  - `sync`;
  - `checks`;
  - `decision`, `mission`, `milestone`, `fix`, `review`, `question` and `drive`, every subcommand except `drive status`;
  - `run`, `worktree`, `merge` and `orchestrate`.
- A malformed marker is refused by all of them as DEC-0012 refuses it: one line naming the variable and its value, exit 1, nothing written.
- An unset marker or an exact agent role changes nothing: the command runs as before, with the rights it already gives that actor.
- The read commands stay unaffected: `list`, `show`, `search`, `log`, `board`, `inbox`, `notebook`, `diff`, `overview`, `drive status` and `agents --check`. `diff` and `notebook` derive their actor for the readers' rule and refuse already.
- `view` acts through the commands' functions (DEC-0028), so an act refuses a malformed marker as its command does.

## Consequences

- DEC-0012 stands. This decision widens its third point from "every command that derives its actor" to "every command that writes", and replaces its consequence "commands that do not derive an actor are unaffected" for the commands that write.
- A session launched with a wrong marker fails at its first write, whatever it is.
- A later command that writes follows this rule without a new decision.
- NB-0061 is settled by the mission that implements this decision, with a test per command listed above.
