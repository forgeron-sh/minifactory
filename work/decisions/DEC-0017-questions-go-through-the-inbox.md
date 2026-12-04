+++
id = "DEC-0017"
title = "An agent's question goes to the human's inbox; the agent stops, and the next session resumes with the answer"
status = "accepted"
amended_by = ["DEC-0066"]
kind = "process"
+++

## Context

An agent sometimes needs the human to decide something the mission does not settle. Today it can only stop and write the question in its report, which nobody sees until the review. The human asked on 2026-11-25 that questions reach the inbox, like everything else that waits on them, and chose how the agent waits, accepting this decision in the same instruction.

## Choice

- A question is an entity with its own ref (DEC-0009), `questions/QST-NNNN`, linked to its mission and to the session that asked it (DEC-0016). It holds the text of the question, the options the agent proposes if any, and later the answer.
- An agent session asks with a CLI command; the question appears in `minifactory inbox` beside proposed decisions, draft missions and missions in problem, oldest first.
- Asking blocks the work: the agent writes where it stands in its mission drive, ends its session, and the session ends as waiting on that question.
- Answering is a human gate (DEC-0010): `minifactory question answer <QST-ID>` from the CLI, or through an agent the human drives. An agent session with a role never answers.
- `run` refuses to launch the role whose question is unanswered, saying which question waits; once it is answered, `run` launches it and passes the question and its answer to the session, which resumes from its notes.

## Consequences

- No session runs while it waits; the delay is the human's.
- The inbox is the one place where everything waiting on the human appears, whatever the tool that reads it: the CLI, a Claude session, later the dashboard.
- Questions are kept with their answers: the log of a mission shows what was asked and decided along the way.
