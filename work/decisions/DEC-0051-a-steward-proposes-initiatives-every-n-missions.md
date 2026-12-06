+++
id = "DEC-0051"
title = "A steward agent reads the course every N missions and proposes draft initiatives; it decides nothing"
status = "superseded"
amended_by = ["DEC-0063"]
kind = "architecture"
+++

## Context

Rules (DEC-0050) count notes; they cannot read them. Grouping scattered debts, defects and risks into coherent work, and checking that the work still follows `docs/direction.fr.md` and the decisions, needs an agent that reads. DEC-0050 left that agent to a decision of its own.

On 2026-12-02 the human stated its goal: the creation of initiatives. The human delegated the rest of the decision, asking for the most coherent and conservative choice.

## Choice

- A fifth agent role, `steward`, beside `author`, `coder`, `reviewer` and `fixer`. It has its own instructions in the versioned set (DEC-0011).
- It reads the open notes of every type and scope, the initiatives and their missions, the accepted decisions and the direction. It edits no code, no mission and no decision, and works in no worktree of its own.
- What it writes is closed:
  - draft initiatives (DEC-0048), each with a title, a goal, and links to the notes it gathers;
  - non-blocking questions (DEC-0049) at the project scope, when the course and a decision or the direction seem to disagree.
- It moves no status of any entity. A draft initiative waits in `minifactory inbox`; activating it stays the human gate of DEC-0048, and its missions are then written by the `author`.
- `orchestrate` launches one steward session when a set number of missions have reached `done` since the last steward session that ended. The number is set by each repository in `.minifactory/rules.toml` (DEC-0050), as `every` in a `[steward]` table; with no such table there is no automatic launch, and `init`'s example file shows it commented out. The human may launch one at any time with `minifactory run --steward`.
- A note already linked from a draft or active initiative is not gathered again by the steward, as a rule acts once per set of notes (DEC-0050).

## Consequences

- `Role` gains `steward`; the role marker checks (DEC-0035) and every exhaustive match on roles give it its own answer, which is a refusal everywhere but writing a draft initiative, a project-scope question at project scope, and reading.
- Only a reviewer or the human writes at the project scope (DEC-0046); the steward is added to that list for non-blocking questions only.
- A steward session has no mission. Its session record and its session drive (DEC-0052) are bound to the project.
