+++
id = "DEC-0089"
title = "Knowledge cites the code it speaks of and is checked at every change: agents propose deltas, reviews gate them, an entry is superseded and never deleted, and a session gets a small brief of what its paths need"
status = "proposed"
kind = "architecture"
+++

## Context

The Product (DEC-0069), the Architecture (DEC-0070) and Research (DEC-0071), all proposed, keep the project's knowledge as current state in the store, changed through deltas. Their checks find a path that is gone. The human wants knowledge that updates itself while staying coherent, current, reliable and understandable, so that a coder, a reviewer or the product role learns the project fast without reading the code.

The research (`docs/research/16`, `17`, synthesis `18`):

- **Unreviewed memory rots.**
  - Cursor removed its memories UI.
  - Claude Code and Windsurf send team knowledge back to reviewed rules.
  - OpenAI says its list memory became stale.
  - Maintainers report DeepWiki pages as wrong.
  - Agents that retrieve their own experience do worse (26% to 22% on SWE Context Bench); curated experience does better (34%).
- **Cited, rechecked knowledge works.** GitHub Copilot Memory stores a subject, a fact, file and line citations and a reason. The agent rereads the cited lines before using a memory. Merge rate rose from 83% to 90% (vendor), and every planted false memory was caught. Norms checked against the repository raised compliance by up to 45% (RepoNorm).
- **Rewriting destroys.** A model rewriting a whole context collapsed it from 18,282 tokens to 122 (ACE). Itemized entries merged by code did better.
- **Supersession is the right shape.** "Newest statement wins" answers 80% of the conflict cases where memory systems fail. Zep/Graphiti and ADRs end a fact instead of deleting it.
- **Context costs.** Overviews do not help agents; LLM-written context files cost 20% more for no gain (Gloaguen et al. 2026). Wrong context is believed over 60% of the time.
- **Staleness is cheap to detect and most harmful right after it appears.** Over 25% of popular repositories cite code that is gone. A comment out of step with the code makes a bug-introducing commit about 1.5 times more likely.

## Choice

**Every entry cites its evidence.** A feature, a term, a component, a convention, a pitfall and a research finding each carry:

- *citations*: paths, symbols, or a `path:start-end` range with a short hash of its content;
- *provenance*: the decision, mission or review that wrote it, and the one that last confirmed it.

An entry that only restates what a lint or the code already says is reduced to a pointer to that lint or code.

**Checked at three moments.**

1. *In the checks.* `product check` and `architecture check` report:
   - a cited path or symbol that is gone;
   - a cited range whose hash changed since the entry was confirmed;
   - two live entries that contradict each other mechanically: two conventions on overlapping paths that name opposite rules, or two terms with one name.

   They run as a job of the checks (DEC-0064), so a mission that breaks a citation fails like a test.
2. *At the review.* The context pack (DEC-0086) lists the entries whose cited code the diff touched. The contract finder checks the mission's delta against them: an entry the diff made false and the delta does not change is a finding.
3. *At injection.* Before an entry is given to a session, its citations are checked. A failing entry is held back and counted, never shown as fact.

**Updates.**

- A rename or a move that git records is applied as an automatic delta, logged with the commit.
- Anything larger becomes a ticket (DEC-0065) for a reviewed delta. Nothing is guessed.
- The coder, the fixer and the reviewer propose deltas in their reports: an entry to add, change, confirm or end. The reviewer checks them against the diff, and the merge applies them, as DEC-0069 says for the Product. This is how knowledge updates itself: every merged mission confirms or corrects the entries of the paths it touched.
- No free memory is written by an agent outside a delta.
- No model rewrites a section; deltas are itemized, with ids, and merged by the CLI.

**Supersede, never delete.** An entry that is replaced or no longer true gets an end: the decision or mission that ended it, and when. It leaves the current view and stays readable, so "what was true at v0.4" has an answer and a reviewer sees why a rule went away.

**Derive, then store.** What the code says is computed, not stored:

- components and their dependencies from the module tree;
- libraries from `Cargo.toml` and `Cargo.lock`;
- commands from the checks.

The check compares the derived facts with the stored entries. Stored knowledge is what the code cannot say: why, constraints, pitfalls, terms, the product's intent.

**A brief, on demand and small.**

- `minifactory context <path | MIS-ID>` composes what an agent needs for those paths:
  - the identity;
  - the terms used there;
  - the conventions and pitfalls of the paths;
  - the components around them;
  - each with its citation and its last confirmation.
- A session's prompt gets the brief of its mission's paths, under a token budget set in the factory's Settings. Going over the budget is reported, not silently cut.
- Experience reaches the coder through the author's mission, which names the pitfalls and research that apply. The coder does not search past sessions.

**Each entry carries its use:** how often it was injected, cited in a finding, found broken, and when it was last confirmed. An entry never cited and not confirmed for 50 missions touching its paths is proposed for an end, through a delta a human accepts.

**The injection is tested.** A new kind of entry joins the brief only after a paired replay (DEC-0088) shows it does not lower success or raise cost beyond its budget.

## Consequences

- This amends DEC-0069, DEC-0070 and DEC-0071: entries gain citations, provenance, an end instead of deletion, and use counters. Their checks gain hashes and contradictions, and run in the checks.
- It amends DEC-0086's context pack and contract finder with the entries touched by the diff.
- The reviewer's skill gains the check of the proposed knowledge deltas. The coder's and fixer's reports gain a section "knowledge deltas".
- Missions implement it, in this order:
  1. citations, provenance and ends in the model;
  2. the checks with hashes and contradictions;
  3. derivation of components and libraries;
  4. `minifactory context` and the injection with its budget and its check;
  5. the use counters.
- The Knowledge pages of the view show, per entry, its citations, its last confirmation and its use. A stale entry is marked, and the pages show ended entries on demand.
- What this does not do: generate a wiki of the project. Generated overviews do not help agents and mislead humans when wrong. `PRODUCT.md` or an architecture page may be generated from the store as views, checked for drift in the checks.
