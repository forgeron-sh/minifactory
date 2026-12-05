+++
id = "DEC-0080"
title = "Cost opens on four figures without frames, the budget used first, spent and projected, then the spend a day, a Gantt of the share by operation, and where the money goes"
status = "accepted"
amended_by = ["DEC-0112"]
kind = "architecture"
+++

## Context

DEC-0073 lists what Cost shows. On 2026-12-04 the human found the figures right but dull, and asked for them to be more striking to the eye, with titled sections as Health has (DEC-0079).

## Choice

The page, top to bottom, each block titled in capitals:

- **THIS MONTH**, with the day of the month, then four figures side by side, the budget first as the figure the others explain:
  - **budget used:** the share of the month's budget spent, the amounts spent and left, a bar of one glyph with what is spent in colour and what is left in grey, and what the month will cost at the pace so far, in orange past the warning threshold;
  - **spent** this month, with its change on last month and a sparkline a day;
  - **average mission cost:** what a merged mission cost, with its change over the last 12 and a sparkline;
  - **from the cache:** the share of input read from the cache.

  The tiles have no frame: each is a column with its label in grey, its figure in bold in its own colour, then its trend and its chart. Frames around them, and large digits drawn in strokes, were tried and made the row heavy. It turns orange when the projection passes the threshold. The budget and the threshold are the factory's Settings (DEC-0074).
- **SPEND A DAY:** 30 days, with the average as a faint line, and the average and the highest day in the title.
- **WHERE IT GOES:**
  - the month by operation as a Gantt of shares: one row an operation, its name on the left, its block starting where the block above ends, its share written in the block (after it when the block is too small), and its amount on the right;
  - then two columns: by model, with the sessions each ran, and each delivery against its appetite, in red when it is over.
- **MOST EXPENSIVE:** the missions that cost the most this month, each with its model, its amount and a bar against the most expensive.

## Consequences

- This amends DEC-0073 on how Cost is drawn; what it counts stands.
- The projection is the month's spend divided by the days gone, times the days in the month. It is a pace, not a forecast, and the page says so.
