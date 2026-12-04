+++
id = "DEC-0081"
title = "Every record that moves through states has a board as well as a list; dashboards use titled sections; content that reads as a file is framed"
status = "proposed"
kind = "architecture"
+++

## Context

DEC-0060 gives a board to Missions and Sessions, and DEC-0061 and DEC-0062 keep the board or list choice per page. The pages added since hold records that also move through states: initiatives, tickets, pitches, sketches, benches, deliveries and releases.

On 2026-12-04 the human asked:

- for a board on each of these pages, tickets included;
- for the stage strip of a sketch to be removed;
- for the logs of a check to be framed as a drive's files are.

## Choice

**Boards.** These pages show a board by default, and `t` switches to a list:

| Page | Columns |
| --- | --- |
| Initiatives | draft, planned, active, review, achieved (DEC-0063) |
| Tickets, and each ticket type | triage, backlog, shaping, planned, in progress, done (DEC-0065) |
| Shaping | idea, exploring, shaped, bet (DEC-0072) |
| Sketches | active, in review, settled (DEC-0072) |
| Bench | asked, research, try, workshop, recommended, decided (DEC-0075) |
| Deliveries | draft, planned, active, review, done (DEC-0063) |
| Releases | planned, frozen, candidate, released (DEC-0077) |
| Missions, Sessions | as DEC-0060 |

- A column is a state, headed by the state's glyph, its name and its count.
- A state off the board (dropped, abandoned, archived, won't do) shows only in a list. A saved view whose records are all on the board shows as a board; a view with any record off the board, such as Dropped or Archived, shows as a list.
- A card says what its column does not:
  - its id and age, then its title;
  - one line of what waits or what moves it: "choose a variant", "your turn", "plan proposed in DEC-0008", the mission that closes a ticket;
  - one faint line of context: its kind, its links, its period.
- The glyphs of a state are the same on every page: `◌` draft, `○` planned or ready, `◍` active, `◉` in review, `●` done or achieved.
- The board or list choice of each page is kept in `view.toml`, as DEC-0062 keeps it.

**Titled sections.** A page made of several blocks, such as Health, Cost or Settings, gives each block a title in capitals and a line in grey saying what it shows. Blank rows, not rules, separate the blocks: one between a title and its content, two between blocks.

**Figures without frames.** A row of key figures, such as Cost's or the stations of Production's line, draws no box around each figure. Each is a column: its label, its figure in bold in its own colour, then its trend or its chart. Frames around figures made the page heavy; frames are kept for content that reads as a file, and for cards that can be selected.

**Solid cells.** A filled cell of a chart, such as a day of the activity grid or the body of a column, is a space on a coloured background, not a block glyph: block glyphs show seams in many terminals. A glyph is kept only where it carries a fraction of a cell, such as the top of a column.

**A margin.** The sidebar and the shell start one row below the top of the terminal, so neither touches its edge.

**Framed files.** Content that reads as a file is drawn in one frame:

- a drive's explorer and file;
- a run's logs;
- a workflow file.

What it is goes in the top border, and its length or when it was saved in the bottom border. A divider inside the frame, such as between the explorer and the file, joins the frame at both ends.

**No stage strip on a sketch.** A sketch's status says where it is; the strip "Ideation › Conception › Planning › Integration" repeated it in other words, and is removed.

## Consequences

- This amends DEC-0060 on which pages have a board.
- Moving a card between columns is not a way to change a state. A state changes by the act its gate names (DEC-0028), from the card or the record.
