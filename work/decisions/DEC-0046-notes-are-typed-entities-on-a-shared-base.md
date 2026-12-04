+++
id = "DEC-0046"
title = "Notes are typed entities on a shared base: each type has its own prefix, counter, properties and life cycle; the detail goes in a drive"
status = "superseded"
superseded_by = ["DEC-0065", "DEC-0066", "DEC-0067"]
kind = "architecture"
+++

## Context

DEC-0005 made the notebook a drive of free files, one per finding, written by reviewers. It works: reviewers note what they let pass, and later missions group those notes into hardening work, so most refactoring needs no audit. But everything rests on a convention. On 2026-12-01 the notebook held 230 notes; the `kind` field of the review template allows five values and twelve were in use (`gap`, `improvement`, `process`, `refactor`, `smell`, `test`, `wording` beside the five); 36 notes were questions, a second channel beside the questions of DEC-0017; `disposition` had become free text recording which mission fixed what. Nothing can be counted, so nothing can be acted on without an agent reading every note.

On 2026-12-01 the human described the target: a short, typed note as the base, specialised types built on it, declarative properties in the manner of Linear, drives for the detail, and deterministic rules on top (DEC-0050). The human stated that each type is an entity of its own, with its own behaviour and numbering, not a property of a note, approved the supervising agent's proposal and delegated the decision.

## Choice

**The base.** Every note entity has the same base fields: `id`, a one-line `title`, a short free `body`, `status`, `scope` (DEC-0047: project, initiative or mission), the author (role and session, or the human), `links`, and the time it was written. `links` name a file and a commit, a path in a drive, other entities (notes, missions, decisions, initiatives). The body has a size cap set by the CLI; anything longer goes in a drive and the note links to it. A suggested template is offered per type; only the base fields and the properties of the type are required.

**The types.** Each is its own entity kind (DEC-0009: one ref per entity), with its own prefix and counter, its own closed set of properties and its own life cycle:

| Entity | Prefix | For | Properties | Life cycle |
| --- | --- | --- | --- | --- |
| Note | `NTE` | anything that fits no type below | none | `open` → `archived` |
| Defect | `DEF` | a latent bug | `severity`, `effort`, `evidence`, `actor` | `open` → `fixed` or `obsolete` |
| Debt | `DBT` | design, refactoring, naming, a missing test | `priority`, `effort` | `open` → `fixed` or `obsolete` |
| Risk | `RSK` | what could go wrong, not yet seen | `severity`, `actor` | `open` → `mitigated`, `accepted` or `obsolete` |
| Trap | `TRP` | a lesson the next agent must know | none | `active` → `obsolete` |
| Question | `QST` | what waits on an answer | DEC-0049 | DEC-0049 |
| Alert | `ALR` | something critical, pointing at other entities | `level` | `raised` → `acknowledged` → `closed` |

Property values are closed lists, and the CLI refuses any other:

- `severity`: `critical`, `high`, `medium`, `low`.
- `priority`: `urgent`, `high`, `medium`, `low`.
- `effort`: `XS`, `S`, `M`, `L`, `XL`.
- `evidence`: `reproduced`, `read only`.
- `actor`: `normal use`, `plausible misuse`, `crafted`.
- `level`: `warning`, `critical`.

**Who moves a status.**

- Any agent role writes a note in the scope of its mission, and in the scope of the mission's initiative. Only a reviewer, or the human, writes or moves a note to the project scope.
- A coder or fixer may say it believes a defect or debt is fixed, as a link from its fix; the reviewer sets `fixed` on the next review. `obsolete` is set by a reviewer or the human, with the reason.
- `accepted` on a risk, and `acknowledged` and `closed` on an alert, are human gates (DEC-0010).
- An alert links to at least one entity. Anyone may raise one; a rule may raise one (DEC-0050).
- Nothing is deleted. Every change is an event on the entity's ref (DEC-0006).

**Reading.** `minifactory notes` replaces `minifactory notebook`: it lists notes of every type, filtered by type, status, scope, property, and by a mission's `touches` with `--for <MIS-ID>`. As in DEC-0015, whether a prompt uses the filter is its own choice.

## Consequences

- This supersedes DEC-0005 and DEC-0015. The drive named `notebook` is no longer the notebook; it stays as a read-only archive.
- The existing notes are imported once, each keeping its old `NB-NNNN` id as a link: `defect` to Defect; `risk` to Risk; `trap` to Trap; `question` to Question (not blocking, DEC-0049); `design`, `refactor`, `smell`, `improvement`, `wording`, `gap` and `test` to Debt; `process` and notes with no kind to Note. `open`, `fixed` and `obsolete` map to the same status, or to `active` and `obsolete` for a trap. Free-text `disposition` becomes the body's last line. Properties the old notes lack are left empty and shown as such.
- The skills of the coder, fixer and reviewer write notes with the CLI instead of files.
- Adding a type later is a decision, not a convention.
