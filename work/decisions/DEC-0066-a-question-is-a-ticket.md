+++
id = "DEC-0066"
title = "A question is a ticket: it is routed to an agent that can answer from the record before the human, and closing it says where the answer goes, so the next session does not ask again"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0017 sends an agent's question to the human and stops the agent; DEC-0049 adds non-blocking questions and gives them the base of a note. Two things are missing.

First, a question reaches the human even when the answer is already written somewhere: in a decision, the glossary, a pitch. Second, an answer stays in the closed question. DEC-0053 chose that `answer` takes no decision link, so the next session that needs the same answer asks again.

On 2026-12-04 the human observed that a coder who asks a question is a symptom: the context it was given was not enough. Filling that gap is work, so a question is a ticket.

## Choice

**A ticket of type `QST`** (DEC-0065). It keeps what DEC-0017 and DEC-0049 give it: its options, its answer, `blocking` true or false. Its own states are `open`, `answered` and `assumed`; as a ticket it is `triage` while open and `done` once answered or assumed.

**The route.** An open question goes first to the agent that can answer from the record: the author for a question from a mission, the product role for one from a pitch. That agent answers with the reference it read, or says why it cannot. Only then does the question reach the human. Answering stays a human gate when it reaches the human (DEC-0010).

**If unanswered.** A non-blocking question states what the agent assumes if nobody answers. Past a delay set by the project, it becomes `assumed` and the work goes on with that assumption. The human may contradict an assumed answer later (`minifactory question contradict`), which reopens the work that relied on it.

**Closing it says where the answer goes.** One of:

- `local`: true for this mission only;
- a decision, proposed with the answer (DEC-0068);
- a term or a feature of the Product (DEC-0069);
- a convention or a pitfall of the Architecture (DEC-0070);
- a ticket, when the answer is work to do.

**The signal.** Health counts the questions per mission, split by who answered. An agent that answered from the record means the knowledge existed but was not given to the session: an injection problem. Only the human could answer: the knowledge was missing. The optimizer reads both (DEC-0073).

## Consequences

- This amends DEC-0017 (the route before the human), DEC-0049 (a question is a ticket, not a note), and the last row of DEC-0053 (closing a question names where the answer goes).
- A blocking question still stops its agent and `run` still refuses the role until it is answered, by the agent on the route or by the human.
- The Questions page leaves Knowledge; questions are a ticket page under Tickets, and open ones stay at the top of the Inbox.
- The author's and the product role's skills gain the step "answer a routed question from the record, with the reference, or say why not".
