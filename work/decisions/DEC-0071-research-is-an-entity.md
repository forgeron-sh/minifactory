+++
id = "DEC-0071"
title = "Research is an entity: a finding with its sources, when it was last checked and what it feeds; it goes stale, and a watch is research kept current"
status = "accepted"
kind = "architecture"
+++

## Context

Research was a note type in the prototype: a title and a link to a drive file. Yet pitches, benches, sketches, decisions and the radar all rest on it, and research ages: a benchmark run before a rewrite says nothing about the code after it.

On 2026-12-04 the human asked for a page of its own for research, linked to the Bench and the Sketches.

## Choice

- A research entry (prefix `RES`) has:
  - a title and its finding, in a few lines;
  - its kind: `benchmark`, `survey`, `study` or `watch`;
  - its sources, each named well enough to check again;
  - who wrote it, and when it was last checked;
  - what it feeds: pitches, benches, sketches, decisions, a library, a tool.
- Its state is `current` or `stale`. It becomes `stale` after a period the project sets per kind, or when one of its sources is a path or an entry that changed since. A `watch` has a shorter period.
- `minifactory research recheck <RES-ID>` launches a session that checks the sources again, updates the finding, and sets it `current`. The old finding stays in its history.
- Research is written by the product role, a bench, or any session that reads outside the code for its mission. A longer write-up goes in a drive file the entry links to.

## Consequences

- The view shows Research under Discovery, between Shaping and Sketches, with saved views for all, benchmarks, watch and stale.
- A decision, a pitch or a bench that cites stale research shows it as stale wherever it is cited.
- The notes of types `RES` and `WAT` of the prototype become research entries (DEC-0067).
