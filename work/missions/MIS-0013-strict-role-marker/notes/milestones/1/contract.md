# Milestone 1 contract

| Requirement | Variants | Test (src/actor.rs) | Guards a fix |
|---|---|---|---|
| Unset gives `Actor::Human` | `None` | `no_marker_is_the_human` | no (preserved) |
| Exactly an agent word gives that agent | author, coder, reviewer, fixer | `an_agent_role_marker_makes_an_agent_actor` | no (preserved) |
| Any other value is refused, one line, `Failure`, naming `MINIFACTORY_ROLE`, value in quotes, the four words, the fix | `""`, `human`, `human via mcp`, `Coder`, ` coder`, `coder `, `agent:coder` (+ `orchestrator`, kept from the replaced test) | `any_other_marker_is_refused_on_one_line_naming_the_variable_and_the_value` | yes |
| `Actor::from_env` returns that result | via every command, milestone 2 | `tests/cli/marker.rs` | yes |
| `anything_else_is_the_human` replaced, said in report | - | report | - |
| Non-UTF-8 refused, shown lossily (accepted risk) | - | not tested: Scope accepts it; code uses `to_string_lossy` | - |

Ruling: value shown with Rust `{:?}` quoting; why: makes `""`, ` coder` and `coder ` visible; if wrong: a backslash escape in an odd value, cosmetic.
Ruling: `require_human_accepts_the_human` asserted `Actor::from_marker(Some("human"))` passes a gate, the rule DEC-0012 reverses; it now uses the unset marker, and `"human"` is covered by the refusal test.
