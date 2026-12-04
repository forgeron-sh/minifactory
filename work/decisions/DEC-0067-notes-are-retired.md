+++
id = "DEC-0067"
title = "Notes are retired: a trap becomes a pitfall of the Architecture, research and watch become Research, a free note becomes a file in the drive of its scope"
status = "proposed"
kind = "architecture"
+++

## Context

After DEC-0065 and DEC-0066 take work and questions out of the notes, DEC-0046 leaves two note types: Trap (`TRP`), a lesson the next agent must know, and Note (`NTE`), anything that fits no type. The prototype also used notes for research (`RES`) and watch (`WAT`).

Each of these has a better home, one that says what it concerns. A trap is about some code. Research is evidence for a choice. A free note is working material. A note held apart from what it concerns cannot tell when it goes stale: nothing links a trap to the path that, once deleted, makes it obsolete.

On 2026-12-04 the human asked what notes are for, given everything built around them, and agreed to give each kind of note its home.

## Choice

- **Trap → pitfall.** A pitfall is an entry of the Architecture (DEC-0070): what breaks if you do not know it, tied to the paths it concerns, with where it came from (a question, a review, a spike). It keeps the prefix `TRP` and its counter. It is injected into the sessions whose mission touches its paths. `architecture check` reports a pitfall whose path is gone.
- **Research and watch → Research** (DEC-0071), with prefix `RES`. A watch is research of kind `watch`, kept current.
- **Note → a file in a drive.** A free note is a file in the drive of its scope (DEC-0047): the project's, a delivery's or a mission's. It is working material, not knowledge the factory keeps true.
- There is no note family any more. DEC-0046's base fields stand as the base of tickets, pitfalls and research.

## Consequences

- This amends DEC-0046 (no Note entity; Trap becomes a pitfall) and DEC-0050 (rules count tickets, pitfalls and research, not notes).
- The existing notes are read once: each `TRP` becomes a pitfall with the paths of its links; each `NTE` becomes a file `notes/NTE-NNNN.md` in the project drive, keeping its id in its first line.
- `minifactory notes` is replaced by `minifactory ticket`, `minifactory architecture pitfalls` and `minifactory research`.
- The Notebooks page of DEC-0060 is gone. Its pitfalls are a section of the Architecture page, research a page under Discovery (DEC-0076).
