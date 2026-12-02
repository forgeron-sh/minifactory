+++
id = "DEC-0052"
title = "Every project, mission, initiative and session drive is created with what it serves; there is no agent drive"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0047 set four drive scopes. A mission drive is created with its mission, and an initiative drive when the initiative becomes active (DEC-0048). A project drive and a session drive are created only by the human with `drive create`, so an agent that needs one cannot rely on it. DEC-0047 left a drive bound to an agent open.

On 2026-12-02 the human asked for drives created automatically, for sessions, projects and missions, and for no other target. The human delegated the rest of the decision, asking for the most coherent and conservative choice.

## Choice

- `minifactory init` creates one drive of scope `project`, named `project`, unless the repository already has a drive of that scope. Running `init` again creates nothing more.
- A mission drive is created with its mission, and an initiative drive with its activation, as today.
- `run` and `orchestrate` create a drive of scope `session` for each session they launch, in the same write as the session's start, bound to that session. A session that writes nothing leaves an empty drive; it is cleaned with its mission (DEC-0047, DEC-0014). A steward session's drive (DEC-0051) is cleaned by the human with `drive clean`, as any session drive whose mission is not under way.
- `drive create` stays for the human, for any further drive.
- There is no drive bound to an agent, a role or an agent configuration. What an agent must keep across sessions is a note (DEC-0046) or a project drive file.

## Consequences

- This closes the question DEC-0047 left open on agent drives.
- Repositories made before this decision get their project drive at their next `init`.
