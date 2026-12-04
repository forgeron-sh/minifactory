+++
id = "DEC-0091"
title = "Agents report their own friction to a mailbox, at any time and in a debrief; an inspection agent, every 50 missions or on demand, checks reports against the events, turns what holds into tickets and improvements, and writes a report the human decides on"
status = "accepted"
kind = "process"
+++

## Context

DEC-0073 (proposed) has an optimizer that runs every N missions and proposes improvements. DEC-0087 classifies the human's messages; DEC-0090 keeps every event. Nothing lets an agent say what slowed it down, although it is the first to know: "I read 40 files to find where this is decided", "the tests take 20 minutes", "this instruction contradicts DEC-0042".

On 2026-12-04 the human asked for exactly that:

- agents report their own friction;
- the reports fill a mailbox;
- at a set interval, like a car's inspection every 10,000 km, or whenever the human wants, an inspection reads the mailbox, sorts what is true from what is not, qualifies it into tickets, and recommends;
- the human decides.

`docs/research/19-agent-self-reports.md` says how to make such reports useful:

- **Agents misjudge and misreport themselves.** Agents that succeed 22% of the time predict 77%. Introspection is right about 20% of the time. Some models report tool results without having called the tool in up to 42.5% of traces. A report is a lead, never a fact.
- **Rules beat judges at catching false claims.** Simple detectors over traces reach 0.83 to 0.95 AUROC; LLM judges reach at most 0.65.
- **An explicit failure keeps agents honest.** When a tool returned an explicit error, agents lied about it 0% of the time; with "ok" and bad data, 45.3%.
- **Agents also leave things out** (Anthropic, writing tools for agents). The inspection must also find friction nobody reported.
- **Reporting systems live or die by a few things.** NASA's aviation reporting system works because:
  - reporting is blameless;
  - every report is read;
  - the urgent ones are flagged first;
  - reporters hear back.

  Reporting systems die when reporters never hear what became of their report, when the criteria are unclear, or when reporting costs work.
- **Agents already send feedback elsewhere.** Clerk gives agents a `submit_feedback` tool. A proposal for MCP servers adds a `send_feedback` with a fixed kind, a summary and "what I tried instead", deduplicated with a counter.

## Choice

**Reporting.**

- Any role, at any time, may run `minifactory report`. Each skill of the instructions set ends with a debrief of five fixed fields, where "nothing to report" is a valid answer.
- A report and a debrief never block or fail the mission. If writing one fails, the session goes on.
- A report has:
  - a `kind` from a closed list: `context-missing`, `instruction-unclear`, `instruction-conflict`, `tool-slow`, `tool-failed`, `tool-missing`, `search-cost`, `environment`, `other`;
  - `observed`: what happened, in one sentence, checkable;
  - `workaround`: what the agent did instead;
  - `cost`: files read, commands run, retries, minutes;
  - `evidence`: event ids, commands, paths, decision ids;
  - `suspected-cause`: a hypothesis, kept apart from what was observed.
- New kinds come from the inspection grouping `other`, never from agents inventing labels.
- The debrief questions are neutral and versioned with the instructions set. No measure rewards the number of reports.
- Each report is an event of the `report` source (DEC-0090).
- The CLI's own commands return an explicit failure, never success with bad data, so friction shows in the events whether reported or not.

**The mailbox.** Everything that may point at something to improve lands in one mailbox:

- the agents' reports and debriefs;
- the human's classified messages (DEC-0087);
- the alerts with severity `inspection` (DEC-0090);
- the reviews' declined tickets (DEC-0086).

A new entry that matches an open group by kind, target and evidence increases the group's count instead of adding a line. Two kinds of entry go to the Inbox at once, without waiting for an inspection:

- a broken tool;
- an instruction that contradicts an accepted decision.

The mailbox is a section of Health. Its groups are DEC-0073's clusters.

**The inspection.** A factory agent, `inspection`, runs:

- every 50 missions, a number set in the factory's Settings;
- when an alert asks for one, once the human agrees;
- whenever the human starts it.

It reads views, not raw files, and works through a list of checkpoints declared in `rules/inspection/*.toml`. Anyone can add one. A checkpoint has:

- a name;
- the view it reads;
- the thresholds for green, orange and red;
- what to recommend when it is not green.

The first checkpoints are:

- check time;
- flaky tests;
- time per command in sessions;
- fix rounds;
- blocks kept and overturned;
- questions asked twice;
- knowledge freshness (DEC-0089);
- size of the instructions;
- cost per mission;
- the human's classified rates.

For each group of the mailbox, it decides:

1. **Corroborated**, **contradicted** or **uncheckable**, against the events first, by rules before judgement. "Tests take 20 minutes" is checked against the recorded durations; "read 40 files" against the read events.
2. **Recurrent** or isolated: three entries from two sessions, as DEC-0073 says.
3. **Cost**: minutes lost times frequency.
4. **Actionable** or not.

It also looks in the events for friction nobody reported: retries, long searches, failed commands, rejected edits.

**What it writes.** An inspection report, `INS-NNNN`, holds:

- the state of each checkpoint, green, orange or red, against the last inspection;
- what it sorted, and why;
- what it set aside, and why.

Its recommendations are typed `investigate`, `mitigate`, `repair`, `detect` or `prevent`, describe the condition of the system and not an agent's fault, and are ranked by cost saved. What passes becomes:

- a ticket in `triage` (DEC-0065);
- or an improvement (`OPT`) with its trial (DEC-0088).

A recommendation that changes the factory waits for the human; a change to a skill or a decision is a draft the human accepts. Successive reports form the factory's service book.

**Closing the loop.** A ticket or an improvement links back to the reports it came from. When it is resolved, the version that fixed it is recorded, and the next inspection measures the same checkpoint again. The sessions of the next missions get one line per fix that concerns them: "fixed since: tests use SQLite in memory (OPT-0007)". That way reporters hear back.

**The optimizer becomes the inspection.** DEC-0073's optimizer and this inspection are one agent: `inspection`. It proposes the improvements DEC-0073 and DEC-0088 describe, judged as DEC-0088 says.

## Consequences

- DEC-0073 is amended:
  - the role `optimizer` is renamed `inspection`;
  - its runs write inspection reports;
  - its input is the mailbox and the checkpoints.
- DEC-0079's Health gains two sections, Mailbox (which holds the clusters) and Inspections (the reports, with each checkpoint's history); Improvements stays.
- The Cost page's operation `optimizer` becomes `inspection`.
- The instructions set gains:
  - a skill for the inspection;
  - the debrief at the end of each role's skill;
  - a line in each skill on `minifactory report`.
- Missions, in order:
  1. the `report` command and its source;
  2. the mailbox with its grouping;
  3. checkpoints as files;
  4. the inspection agent and its report.
- With one human, the mailbox will hold more than can be decided. The inspection ranks by cost and proposes at most ten recommendations a report; the rest waits, counted.
