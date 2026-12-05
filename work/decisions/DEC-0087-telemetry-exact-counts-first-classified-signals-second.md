+++
id = "DEC-0087"
title = "Telemetry records the factory's exact events first and classified signals second, each signal as one record tagged with the versions that produced it, and keeps derived signals rather than transcripts"
status = "accepted"
amended_by = ["DEC-0112"]
kind = "architecture"
+++

## Context

DEC-0073 (proposed) gives Health its signals: rates of the human's messages that carry a correction, a steering remark or frustration, and the measures the CLI takes by itself. It does not say what is recorded, how a message is classified, how far the classification can be trusted, or what is kept.

`docs/research/14` to `17` and their synthesis `18` answer:

- Keyword detectors find 1% of frustration.
- LLM judges reach 0.74 to 0.92 precision.
- Humans agree with each other only at kappa 0.48 to 0.72, so a rate holds in aggregate and never for one session.
- Pushback is normal: 45.7% of turns of real coding-agent sessions (SWE-chat).
- A polite correction is satisfaction, not frustration (SPUR).
- The tools converged on one record for a score: a name, a typed value, a source, a reason, and a pointer (OpenTelemetry `gen_ai.evaluation.result`, Langfuse, LangSmith, Braintrust).
- Anthropic's postmortem: without the version that produced a signal, a regression looks like noise for weeks.

## Choice

**Two layers.**

- *Exact.* The events the CLI and the checks write are the backbone of Health:
  - phases and their minutes;
  - fix rounds, and blocks kept and overturned (DEC-0086);
  - check failures, refusals, questions and interrupts;
  - human gates and how long they waited.
- *Exact, from the agent's tool.* When a session runs under Claude Code, the CLI collects the events that are signals for free:
  - rejected tool calls and edits;
  - permission changes, compactions, refusals, API errors;
  - tokens and cost.

  It keys them by session. Prompt text stays off in that export; the CLI reads transcripts locally.
- *Classified.* Each message the human writes to an agent gets zero or more of four behaviours:
  - `correction`: points out an error;
  - `steering`: adds missing context or changes the requirement;
  - `repetition`: restates an earlier instruction;
  - `frustration`: negative tone.

  The judge reads the human's own text and the agent turn before it. Pasted logs, diffs and tool output are stripped. No keyword list decides.

**The rubric is measured.**

- The classifier follows a versioned rubric written from 10 to 20 labelled examples of the project's own sessions.
- Each month the human labels a sample of 50 messages. Health shows each behaviour's measured precision under its rate.
- A rate carries a Wilson interval. Under 50 messages it is shown, not compared (DEC-0073).
- A classified signal never acts on its own: it selects sessions for reading and feeds clusters.

**One record.** Every signal, exact or classified, is one record:

- a `name` from a fixed list;
- a typed `value`;
- a `source`: `cli`, `tool`, `judge` or `human`;
- an optional `reason`;
- a pointer to its session, message or mission.

Every record is tagged with:

- the instructions version (DEC-0011);
- the model;
- the CLI version;
- the knowledge entries injected into the session (DEC-0089).

Attribute names follow OpenTelemetry GenAI where it costs nothing (`gen_ai.agent.name` for the role), without depending on those conventions, which are not stable.

**Soft signals earn their place.** Health relates each classified behaviour to the hard outcomes: review verdict, fix rounds, escaped defects. A behaviour that predicts none of them over 100 missions is proposed for removal by the optimizer.

**Causes come from the record.** A cluster (DEC-0073) gets a cause by evidence:

- `rule ignored`: the broken entry was injected into the session;
- `context missing`: it was not;
- `tool failure`: a tool or the CLI logged an error in the same window;
- `model limit`: only when the context was present and the rule was followed;
- `unknown` otherwise, a legitimate state.

**What is kept.**

- Derived records and summaries are kept.
- Transcripts expire after a period set in the factory's Settings, 90 days by default. Their records stay.
- A secret or an environment value seen in tool output is never written to a record.
- An export to an outside platform is opt-in and carries no content by default.

## Consequences

- This settles how DEC-0073's signals are taken. DEC-0073 still holds for what Health shows, the clusters and the optimizer.
- Health's Overview shows each classified rate with its measured precision and interval, and the exact measures first.
- A labelling task appears in the Inbox once a month, 50 messages, one key per behaviour.
- One mission builds the record and the exact layer, one the Claude Code collection, one the classifier with its rubric and labelling.
- With one human the samples are small. Most monthly changes in a rate will be inside its interval, and Health says so instead of drawing a trend.
