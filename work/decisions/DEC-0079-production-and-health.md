+++
id = "DEC-0079"
title = "Production is a page of its own, with an overview read as a production line and the time by phase; Health keeps its overview of the signals, improvements and clusters; each block has a title in capitals"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0073 gives Health four sections: signals, time, clusters and proposals. On 2026-12-04 the human asked for more:

- titles in capitals for each block, so the page reads as a dashboard;
- more diagrams, to know everything about the factory;
- a page of its own on the factory's speed of production, in industrial terms, apart from its health.

## Choice

**Two pages.** Production says how fast the factory produces and where it stops; Health says how well it works with the human and what to improve. Production has two sections, Overview and Time. Health has three: Overview (the signals), Improvements (DEC-0073's proposals, renamed: what the optimizer proposes to change) and Clusters.

**Health › Overview**, the signals.

- **RATES:** the three rates of DEC-0073, each as a dial, with its value and its change on the 30 days before. Under each dial, a scale places the project among the factory's projects: the best on the left, the percentile on the right.
- **The basis** is said once, in the line under RATES: how many messages the rates were counted on over 30 days, that lower is better, and how many projects the scale ranks this one among. Under 50 messages, the rates are not compared. Two lines of their own for it (SAMPLE and VERSUS) were tried and removed as noise.
- **TREND:** the three rates over 30 days on one chart, with a legend in their colours.
- **MEASURES:** what the CLI takes from its own log, per mission, over 12 weeks, each with its value, its change and a sparkline (DEC-0073, questions included).
- **BY ROLE:** the three rates split by the role of the session the message went to, with the number of sessions, so the role to fix first stands out.

**Production › Overview** reads the factory as a production line, to see how fast it produces and where it stops. From the CLI's log and GitHub's runs:

- **THE LINE:** the stations a mission goes through (queue, coding, checks, review, the human's gate), then merged. It is a macro view over 30 days, so it shows no live count; the boards of Missions and Sessions do. Each station shows:
  - the median time a mission spends there;
  - its yield: the share it lets through at the first try;
  - what the others met, such as sent back or fix rounds.

  The stations have no frame: each is a column, and a line on their names' row joins one to the next. The station with the longest median is marked as the bottleneck, its name in orange. The last box gives the missions merged in 30 days, of those started. Under the line, the first pass yield: the share of missions merged without going back, with the yield of each station it is the product of.
- **OUTPUT:** missions merged a week over 12 weeks, with the average of the last 4.
- **LEAD TIME:** the median hours from ready to merged, a week, over 12 weeks.
- **ACTIVITY:** sessions a day as GitHub draws contributions: one square a day, the weeks in columns over the whole width, an empty day in dark grey, then four steps of the theme's own gradient from its darkest up to its accent, so the grid follows the theme as GitHub's greens follow GitHub's. With room, a square is three cells wide and one row tall, with a blank row between the days and before the legend.
- **STOPPAGES:** what stopped a mission over 30 days (waiting on the human's gate, questions to the human, fix rounds, sent back by the checks, assumed answers then contradicted), how often, and the hours lost, the largest first. Under it, who answered the questions (DEC-0066): an agent from the record, meaning the knowledge was there but not injected; the human, meaning it was missing; or nobody, so the answer was assumed.

**Production › Time** gives the last 30 days from ready to merged as a Gantt of shares, one row a phase in the order a mission meets them (DEC-0080 draws the same chart for Cost), then each mission's minutes by phase.

**Improvements, Clusters** stay as DEC-0073 says of proposals and clusters.

**Every block** starts with its title in capitals, and a line in grey saying what it shows, then a blank row before its content. Two blank rows, not a rule, part one block from the next. A block that does not fit the terminal is left out whole, never cut.

## Consequences

- This amends DEC-0073 on the sections of Health.
- The CLI keeps, per mission, whether each step passed at the first try. It already logs each step (DEC-0003); the first try is read from it, not stored apart.
- The optimizer reads the line, the stoppages and the questions as it reads the rates (DEC-0073).
