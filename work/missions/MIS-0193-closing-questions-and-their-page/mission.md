+++
id = "MIS-0193"
title = "Questions: closed with where the answer goes, the instructions, and the Inbox order"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0066", "DEC-0065", "DEC-0017", "DEC-0049", "DEC-0053", "DEC-0010", "DEC-0083"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0066-a-question-is-a-ticket.md",
  "work/decisions/DEC-0065-work-to-do-is-a-ticket.md",
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/run.rs",
]
touches = [
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-model/src/question/**",
  "crates/minifactory-model/src/ticket.rs",
  "crates/minifactory-model/src/ticket/**",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/question/**",
  "crates/minifactory-cli/src/ticket.rs",
  "crates/minifactory-cli/src/ticket/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-model/src/sweep/tests.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  ".claude/skills/write-mission/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

This mission delivers close, instructions and the Inbox. It is one slice of the feature below, first written as one mission, MIS-0132, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0191, MIS-0192, MIS-0185 merged first.

The feature as a whole, of which this slice does only its own milestones:

> A question goes straight to the human even when the answer is written, and its answer stays in the closed question. After this mission a question is a ticket of type `QST` (DEC-0065) that keeps its options, answer and `blocking`, with its own states `open`, `answered`, `assumed`, and the ticket line `triage` while open and `done` once answered or assumed. An open question is routed first to the agent that can answer from the record (the author for a mission's question; the product role for a pitch's, once it exists), which answers with the reference it read or says why it cannot; only then does it reach the human, for whom answering stays a gate. A non-blocking question states its assumption; past the project's delay it becomes `assumed` and the work goes on; `minifactory question contradict` reopens the work that relied on it. Closing names where the answer goes: `local`, a proposed decision, or a ticket. Each question records who answered: an agent from the record, the human, or nobody. Existing `QST` notes are read once into tickets.

## Scope

**Out of scope.**
- The kind and its route: MIS-0191.
- Assumed and contradicted: MIS-0192.
- Destinations `term` and `feature` (MIS-0133), `convention` and `pitfall` (MIS-0136): those missions add them to the closing destinations.
- Health's count of questions by answerer: MIS-0139 reads what this mission records.
- Routing to the product role: the route table has the entry; the role works from MIS-0138.

**Accepted risks.**
- An agent's answer "from the record" may cite a reference that does not support it. Bounded: the reference is stored and shown with the answer, and the human can contradict.

## Milestones

Each milestone is a commit, tests first.

1. **Close, instructions and view.** Closing requires a destination; a decision destination writes a proposed decision with the answer; the author's skill gains "answer a routed question from the record, with the reference, or say why not"; Questions page under Tickets; open questions first in the Inbox, blocked-on first; `a` answers, `c` contradicts an assumed one.

## Checklist

- [ ] Closing without a destination is refused; with a decision destination it writes a proposed decision holding the answer, shown by tests.
- [ ] The Inbox lists blocked-on questions first, then routed ones, before every other kind, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0132; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0129 (tickets) and MIS-0128 (the delay lives in Settings).
- Exists, reuse: `question.rs` in model and CLI (DEC-0017, DEC-0049), the run refusal on a blocking question.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
