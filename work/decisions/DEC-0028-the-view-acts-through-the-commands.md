+++
id = "DEC-0028"
title = "The view acts on what waits on the human, through the same code as the commands, one confirmed key at a time"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0027 made `minifactory view` read-only and left acting from it to a later decision. The view now exists (MIS-0038). Its detail screen names the commands to run. The human must still leave the view, type a command, and come back.

On 2026-11-26 the human asked the supervising agent to build acting from the view, and to take its design decisions coherently. This decision is that answer. It settles four things:
- which acts the view offers;
- how one is asked for and confirmed;
- what code carries it out;
- what stays outside the view.

## Choice

**The acts.** Each act applies to the selected item, in the section that shows it. Each is the act of an existing command, a human gate.

| Item | Key | Act | Command it is |
| --- | --- | --- | --- |
| open question | `a` | answer it, from one line of text | `question answer` |
| draft mission | `v` | validate it | `mission ready` |
| proposed decision | `v` | accept it | `decision accept` |
| proposed decision | `x` | reject it | `decision reject` |
| held mission | `u` | release it | `mission release` |
| mission in problem | `d` | resolve it as done | `mission resolve done` |
| mission in problem | `x` | resolve it as abandoned | `mission resolve abandoned` |
| queued mission | `h` | hold it, from one line of reason | `mission hold` |

A key with no act for the selected item does nothing.

**Text.**
- `a` and `h` open one input line at the bottom of the screen.
- For a question, the digits 1 to 9 fill the line with the answer the agent proposed at that number.
- Enter submits and Esc cancels.
- A blank line is refused, as the command refuses it.
- A hold from the view gives `minifactory mission release <MIS-ID>` as its next command.

**Confirmation.**
- Every act shows, before it is carried out, the command line it is equal to. For example: `minifactory decision accept DEC-0031`.
- Only `y` carries the act out. Any other key cancels it.
- The text of `a` and `h` is part of the line shown.

**Same code as the commands.**
- The view calls the functions the commands call. It never writes a record itself.
- The gates, the checks and the records are those of the command: an agent's session with a role is refused as on the command line.
- The result is one line at the bottom of the screen: the command's own line, or its error and its cause. It stays until the next key.
- The store is read again at once after every act, carried out or refused.

**What stays outside the view.** Nothing from the view runs a session, merges, makes a worktree, runs the checks, supersedes a decision or touches a drive:
- `orchestrate`, `run`, `merge`, `worktree` and `checks` run long or take the terminal, and DEC-0021 keeps them in the foreground of their own command;
- supersede and drives are rare and take more than one argument.

The detail screen goes on naming those commands.

**Read-only still possible.** `minifactory view --read-only` keeps DEC-0027's behaviour: no act key is bound, and the footer says so. It is for a screen left open where no one should act, such as the hypervision of DEC-0019 point 2.

**Signals.** The view restores the terminal on TERM and HUP as it does on `q` and Ctrl-C. Once one is seen, it starts no new act; an act already writing finishes (DEC-0026).

## Consequences

- DEC-0027 stands, apart from its "read-only, first" point, which this decision replaces.
- One mission adds the acts to the view. The same mission settles the view's open notes:
  - NB-0137: the strays of `inbox` are counted in the footer;
  - NB-0138: the tests' directory guard;
  - NB-0139: TERM and HUP.
- The commands' functions may need a variant that takes an opened store. If so, the command keeps its output and its tests unchanged.
- A later act follows the same rules without a new decision, as long as it is a human gate of one item that runs no session.
