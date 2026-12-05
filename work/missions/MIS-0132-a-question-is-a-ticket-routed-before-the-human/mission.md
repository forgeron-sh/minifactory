+++
id = "MIS-0132"
title = "Questions: a question is a `QST` ticket, routed to the agent that can answer from the record before the human, assumed past a delay, contradicted later, and closed with where its answer goes"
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
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  ".claude/skills/write-mission/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

A question goes straight to the human even when the answer is written, and its answer stays in the closed question. After this mission a question is a ticket of type `QST` (DEC-0065) that keeps its options, answer and `blocking`, with its own states `open`, `answered`, `assumed`, and the ticket line `triage` while open and `done` once answered or assumed. An open question is routed first to the agent that can answer from the record (the author for a mission's question; the product role for a pitch's, once it exists), which answers with the reference it read or says why it cannot; only then does it reach the human, for whom answering stays a gate. A non-blocking question states its assumption; past the project's delay it becomes `assumed` and the work goes on; `minifactory question contradict` reopens the work that relied on it. Closing names where the answer goes: `local`, a proposed decision, or a ticket. Each question records who answered: an agent from the record, the human, or nobody. Existing `QST` notes are read once into tickets.

## Scope

**Out of scope.**
- Destinations `term` and `feature` (MIS-0133), `convention` and `pitfall` (MIS-0136): those missions add them to the closing destinations.
- Health's count of questions by answerer: MIS-0139 reads what this mission records.
- Routing to the product role: the route table has the entry; the role works from MIS-0138.

**Accepted risks.**
- An agent's answer "from the record" may cite a reference that does not support it. Bounded: the reference is stored and shown with the answer, and the human can contradict.

**Review focus.**
- A blocking question answered by the routed agent while `run` still refuses the role: milestone 2.
- `contradict` on an answered (not assumed) question, or reopening work that did not rely on it: milestone 3.
- The delay counted from the wrong time after a restart: milestone 3.

## Milestones

Each milestone is a commit, tests first.

1. **The model and the migration.** `QST` as a ticket type with its states, the answer's reference, the answerer, the assumption, and the closing destination (`local`, decision, ticket); one-time read of `QST` notes.
2. **The route.** The route table (mission question → author, pitch question → product), `question answer --from-record <ref>` for the routed agent, `question decline <reason>` that passes it to the human; `run` refuses a role while a blocking question is open, and accepts it once the routed agent or the human answered.
3. **Assumed and contradicted.** The delay in Settings; the orchestrator sets `assumed` when it passes; `contradict` by the human records the new answer and moves the missions that ran after the assumption and named the question back to `in progress` with a fix item.
4. **Close, instructions and view.** Closing requires a destination; a decision destination writes a proposed decision with the answer; the author's skill gains "answer a routed question from the record, with the reference, or say why not"; Questions page under Tickets; open questions first in the Inbox, blocked-on first; `a` answers, `c` contradicts an assumed one.

## Checklist

- [ ] A coder's question on a mission is routed to the author first; it reaches the Inbox only after the author declines, shown by an orchestrator test.
- [ ] The author's answer carries its reference and the answerer `agent`; the human's carries `human`; an assumed one carries `nobody`, shown by tests.
- [ ] With a blocking question open, `run <MIS> coder` is refused naming the question; after the author answers it is accepted, shown by tests.
- [ ] A non-blocking question with a 1-day delay is `assumed` after a day on the test clock and not before, also when the orchestrator restarts in between, shown by tests.
- [ ] `contradict` on an assumed question sends back to `in progress` the missions that named it after it was assumed, and no other; on an answered question it is refused, shown by tests.
- [ ] Closing without a destination is refused; with a decision destination it writes a proposed decision holding the answer, shown by tests.
- [ ] A `QST` note fixture becomes a ticket with the same id, options, answer and blocking flag, shown by a store test.
- [ ] The Inbox lists blocked-on questions first, then routed ones, before every other kind, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0129 (tickets) and MIS-0128 (the delay lives in Settings).
- Exists, reuse: `question.rs` in model and CLI (DEC-0017, DEC-0049), the run refusal on a blocking question.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
