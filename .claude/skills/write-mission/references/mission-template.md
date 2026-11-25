# Mission template

```markdown
+++
id = "MIS-NNNN"
title = "<area>: <outcome in a few words>"
status = "draft"
lane = "full"
difficulty = "medium"
model = "<from the difficulty mapping>"
decided = ["DEC-NNNN"]
context = ["CLAUDE.md", "<decision or file the coder must read>"]
touches = ["<narrow glob>", "Cargo.lock"]
drives = []
+++

## Objective

<Two to five sentences. What is true today, what will be true after, who or what observes it, why it matters. The command, function or file that shows the result. The mission this one starts from, if any.>

## Scope

**Out of scope.** <Item: why, or which mission takes it.>

**Accepted risks.** <Bounded condition that stays possible: why it is accepted.>

**Review focus.** <Input class or failure most likely to bite: tested in milestone N.>

## Milestones

1. **<Outcome>, tests first.** <See the write-milestone skill.>
2. **<Outcome>.** <...>

## Checklist

- [ ] <When ..., `command` does ..., for <the written set>, shown by a <level> test that fails before the change.>
- [ ] <Refused case: ... is refused with ..., and nothing is written.>
- [ ] <Preserved behaviour: ... still ... unchanged.>
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

<Why each non-obvious context entry is there. Choices made by the author: X, because Y. Existing code to reuse: `path`, exists. Stop conditions: if <condition>, stop and say so in the report. Notebook notes that apply, and open notes the coder must not settle.>
```
