+++
id = "DEC-0079"
title = "Health has five sections: signals with the basis of each rate and the rates by role, the flow of work, time, proposals and clusters; each block has a title in capitals"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0073 gives Health four sections: signals, time, clusters and proposals. On 2026-12-04 the human asked for more:

- titles in capitals for each block, so the page reads as a dashboard;
- a richer account of what the rates rest on than the single line "n = 212 messages in 30 days";
- more diagrams, to know everything about the factory.

## Choice

**Signals.**

- **RATES:** the three rates of DEC-0073, each as a dial, with its value and its change on the 30 days before. Under each dial, a scale places the project among the factory's projects: the best on the left, the percentile on the right.
- **The basis**, in two lines:
  - **SAMPLE:** the messages and sessions the rates were counted on over 30 days, as a bar with the minimum of 50 marked on it. Under the minimum, the rates are not compared.
  - **VERSUS:** what they are compared with (the 30 days before, how many projects, over 12 months), that lower is better, and when the rates were last read.
- **TREND:** the three rates over 30 days on one chart, with a legend in their colours.
- **MEASURES:** what the CLI takes from its own log, per mission, over 12 weeks, each with its value, its change and a sparkline (DEC-0073, questions included).
- **BY ROLE:** the three rates split by the role of the session the message went to, with the number of sessions, so the role to fix first stands out.

**Flow**, from the CLI's log and GitHub's runs:

- **PIPELINE:** over 30 days, how many missions got through each step at the first try, and why the others did not. The steps are ready, coded, checks passed at the first run, review valid at the first round, human gate passed, and merged; the reasons are sent back by the checks, fix rounds, or sent back by the human.
- **THROUGHPUT:** missions merged a week, over 12 weeks.
- **ACTIVITY:** sessions a day over 12 weeks, as a heatmap of weeks by weekdays.
- **QUESTIONS:** who answered the questions of the last 30 days, and what each part means (DEC-0066):
  - an agent from the record: the knowledge was there but not injected;
  - the human: the knowledge was missing;
  - nobody, so the answer was assumed.

**Time** gives the last 30 days from ready to merged as a Gantt of shares, one row a phase in the order a mission meets them (DEC-0080 draws the same chart for Cost), then each mission's minutes by phase.

**Proposals, Clusters** stay as DEC-0073 says.

**Every block** starts with its title in capitals, and a line in grey saying what it shows, then a blank row before its content. Two blank rows, not a rule, part one block from the next. A block that does not fit the terminal is left out whole, never cut.

## Consequences

- This amends DEC-0073 on the sections of Health.
- The CLI keeps, per mission, whether each step passed at the first try. It already logs each step (DEC-0003); the first try is read from it, not stored apart.
- The optimizer reads the pipeline and the questions as it reads the rates (DEC-0073).
