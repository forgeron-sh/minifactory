+++
id = "DEC-0012"
title = "A role marker that is set but is not an agent role is refused, not read as the human"
status = "accepted"
kind = "process"
+++

## Context

DEC-0010 makes the actor `agent:<role>` when `MINIFACTORY_ROLE` holds an agent role, and the human otherwise. The CLI reads "otherwise" widely: a marker that is set but misspelled (`Coder`, ` coder`, `agent:coder`, empty, a typo) is the human, and passes every human gate and every readers rule (NB-0035, NB-0058). An agent session launched with a wrong marker, by hand or by a script, then acts as the human without anyone noticing. The human asked on 2026-11-25 to make the marker strict, and accepted this decision in the same instruction.

## Choice

- `MINIFACTORY_ROLE` unset: the actor is the human, as DEC-0010 says.
- `MINIFACTORY_ROLE` set to exactly `author`, `coder`, `reviewer` or `fixer`: the actor is `agent:<role>`.
- `MINIFACTORY_ROLE` set to anything else, the empty string, `human` and `human via mcp` included: every command that derives its actor refuses to run, on one line naming the variable and its value, and writes nothing. The fix is to unset the variable or to set an agent role.

## Consequences

- DEC-0010 stands; this decision narrows what "does not carry a role marker" means to "the variable is unset".
- Commands that do not derive an actor (the read commands) are unaffected.
- `minifactory run` still sets the exact role word in the child and removes the inherited value, so sessions it launches are never refused for their marker.
- The tests that asserted the old reading (a malformed marker is the human) are replaced, not weakened: their rule changed.
