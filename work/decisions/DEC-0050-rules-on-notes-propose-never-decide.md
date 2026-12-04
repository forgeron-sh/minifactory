+++
id = "DEC-0050"
title = "Declared rules count notes and propose work: a draft mission, an alert or an inbox entry, never a decision"
status = "accepted"
amended_by = ["DEC-0065", "DEC-0067"]
kind = "architecture"
+++

## Context

With typed notes and closed properties (DEC-0046), much of what an agent would be asked to notice can be counted: several small debts on the same files, a critical defect, a question left open for many missions. Counting is deterministic and needs no agent. On 2026-12-01 the human asked for such rules, so that agents work inside a frame and no agent is spent on bookkeeping, approved the supervising agent's proposal and delegated the decision.

## Choice

- Rules are declared in `.minifactory/rules.toml`, beside `checks.toml` (DEC-0023). A repository without the file has no rules.
- A rule has a condition and an action. The condition selects notes by type, status, scope, properties, file globs and age, counted in missions done since the note was written, and compares their count to a threshold. The actions form a closed list:
  - propose a draft mission that links the selected notes and, once valid, moves them to `fixed`;
  - raise an alert linked to the selected notes;
  - put an entry in the inbox.
- A rule never validates, accepts, answers or closes anything. Every action ends at a human gate or in a draft.
- Rules run at known points: after a review verdict, after a note is written, and on demand with `minifactory rules check`, which lists what each rule would do without doing it.
- A rule acts once per set of notes: a note already linked to an open draft or an open alert from the same rule is not counted again.

## Consequences

- An example rule set ships with `minifactory init`: five open debts of effort `XS` or `S` on overlapping files propose a hardening mission; a defect or risk of severity `critical` raises an alert; a non-blocking question open for ten missions goes to the inbox. Values are examples, set by each repository.
- A periodic agent that reads notes, decisions and the direction to check the course is a later step, with its own decision. Rules do not need it.
