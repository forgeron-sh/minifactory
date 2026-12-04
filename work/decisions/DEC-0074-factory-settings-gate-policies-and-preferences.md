+++
id = "DEC-0074"
title = "The factory has Settings shared by everyone on the project: the model and effort of each role, the flow, and a policy per gate; a person's display choices are Preferences"
status = "accepted"
kind = "process"
+++

## Context

DEC-0062's Settings page holds one person's display choices, kept in `view.toml`. The factory's own settings are spread elsewhere: `agent.toml` (DEC-0013, DEC-0029) for models, the flow's numbers in code, and the gates fixed by decision.

Some gates do not need the human every time. Triage of a ticket from a trusted agent is one; the human gate before a merge, which a project may want on every mission or on none, is another.

On 2026-12-04 the human asked for a factory Settings page, and for the personal page to be renamed Preferences.

## Choice

**Settings** are the factory's, shared by everyone on the project, kept in the store as a record whose changes are events, and changed by the human only. They hold:

- **Agents:** the model and the effort of each role (author, coder, reviewer, fixer, product, bench, steward, optimizer).
- **Flow:**
  - the fix rounds before the human (DEC-0021);
  - the merge method, the gating workflow and the pull request label (DEC-0064);
  - how many sessions run at once;
  - every how many missions the steward and the optimizer run;
  - the monthly budget and its warning (DEC-0073).
- **Gates:** a policy per gate:
  - `human`: a human acts;
  - `veto <delay>`: it passes unless a human refuses within the delay;
  - `auto`: it passes.

**What a policy may not change.**

- A policy never changes who the actor of a gate is (DEC-0010), only whether that actor must act.
- Three gates stay `human` whatever the settings: accepting a decision (and so a bet or a plan), cutting a release, and a risk's acceptance. Settings shows them marked fixed, and Enter on them says so.
- The gates Settings lists: start a delivery, accept a decision, accept a risk, validate a mission, merge a pull request on a valid review, triage a ticket, the human gate before the merge, freeze a release, cut a release, start an optimizer trial. In Settings, Enter on a gate gives it the next policy, and Enter on a role gives it the next model.

**Preferences** are one person's display: theme, motion, backdrop, icons. They are DEC-0062's Settings, renamed, still in `view.toml`, never in the store.

## Consequences

- This amends DEC-0062: its Settings page becomes Preferences, at the bottom of the sidebar, and key `0` opens the factory's Settings.
- This amends DEC-0029 and DEC-0013 on where the role-to-model map is kept: in the factory's Settings. `agent.toml` keeps how to launch an agent on this machine, which is not shared.
- An agent never changes a setting; the optimizer proposes a change of one (DEC-0073).
