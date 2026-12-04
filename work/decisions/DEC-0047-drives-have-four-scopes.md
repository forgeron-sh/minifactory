+++
id = "DEC-0047"
title = "Drives have four scopes, project, initiative, mission and session, each with its lifetime and writers; a drive may hold images"
status = "accepted"
amended_by = ["DEC-0063", "DEC-0072"]
kind = "architecture"
+++

## Context

DEC-0004 gives a drive the scope `mission` or `shared`. With notes made entities (DEC-0046), drives become the place for detail: an analysis behind a debt, the output that proves a defect, a screenshot of a terminal view. That detail belongs at the level of the work it serves, and DEC-0004's two scopes cannot say "for this initiative" or "for this session only". DEC-0004 also keeps drives to text, which excludes screenshots.

On 2026-12-01 the human asked for drives that differ by scope, with permissions per scope, approved the supervising agent's proposal and delegated the decision. The human also mentioned a drive bound to an agent; what that would hold is not settled, so it is left out here.

## Choice

| Scope | Bound to | Lifetime | Writers by default |
| --- | --- | --- | --- |
| `project` | the repository | permanent | `reviewer` and the human |
| `initiative` | one initiative (DEC-0048) | until the initiative is `done` or `abandoned`, then cleaned | `author`, and the reviewers of its missions |
| `mission` | one mission | as DEC-0004 and DEC-0014 | as today (DEC-0004 and the decisions since) |
| `session` | one agent session (DEC-0016) | cleaned with its mission | that session only |

- `shared` becomes `project`. `lifetime` is no longer a free field: it follows from the scope.
- Readers are everyone by default, as in DEC-0004. A mission may still open an existing drive to a role, within the writers the drive allows, and a human validates that with the mission.
- Cleaning a drive of scope `initiative` or `session` is the human gate of DEC-0014, with the same refusals: never a `project` drive, never one whose mission or initiative is still under way.
- A drive may hold images (PNG, JPEG, WebP) beside text, within the size limits of DEC-0018. Every other binary is refused. No secrets, as before.
- A note links to a drive path (DEC-0046); a drive never stands in for a note.

## Consequences

- This amends DEC-0004: its scopes, its lifetime field and its "text only" limit. The rest of DEC-0004 stands.
- Existing drives of scope `shared` read back as `project`.
- A drive bound to an agent, a role or an agent configuration is not decided. It needs its own decision once its content is known.
