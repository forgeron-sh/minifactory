# Notebook note template

```markdown
+++
id = "NB-NNNN"
status = "open"              # open | fixed | obsolete
source = "MIS-NNNN review N, finding N"
file = "crates/<crate>/src/<file>.rs"
commit = "<short sha>"
kind = "defect"              # defect | risk | trap | question | design
actor = "crafted"            # normal use | plausible misuse | crafted
evidence = "reproduced"      # reproduced | read only
disposition = "none"         # none | hardening proposed | accepted (by whom, why, until what)
+++

<One paragraph. What happens, for which input, produced by whom through what path. If reproduced: the command or test and the observed output in a line or two. Which blocking test it does not pass.>

<One line: what a later mission would do about it, and roughly how big it is.>
```

Rules:

- `file` is a real path and `commit` a real commit.
- A note is an observation, not a rule. A remark that must last is proposed as a decision for a human.
- Nothing is deleted. A wrong note becomes `obsolete` with the reason.
