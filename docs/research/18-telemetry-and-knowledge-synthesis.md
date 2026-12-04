# 18. Telemetry, continuous improvement and living knowledge: what Minifactory takes

Research date: 2026-12-04. This file sums up tracks 14 to 17 and turns them into a design. The sources and their exact numbers are in those files:

- `14-telemetry-and-friction.md`: what agent systems record (OpenTelemetry GenAI, Claude Code, Codex, Langfuse, LangSmith, Braintrust, Phoenix, Weave), how friction is detected (Anthropic Clio and interruption study, Microsoft SPUR, MAST), how Replit and Factory go from signals to fixes, privacy;
- `15-continuous-improvement.md`: learning from experience (Voyager, ExpeL, AWM, ACE, SkillsBench, Darwin Godel Machine, SICA), prompt optimisers (DSPy, GEPA), evaluation with few runs, reward hacking, instruction bloat;
- `16-living-knowledge.md`: codebase knowledge for agents (GitHub Copilot Memory, Swimm, Mintlify, DeepWiki, Code Wiki, Cursor, Claude Code, AGENTS.md), memory systems (Zep/Graphiti, Mem0, Letta), documentation frameworks (Diataxis, arc42, C4, ADRs, living documentation);
- `17-telemetry-and-knowledge-evidence.md`: the studies on context files, memory, experience reuse, dissatisfaction signals and stale documentation.

The goal the human set: capture the signals, frustration included, to improve the factory continuously, and keep knowledge that updates itself while staying coherent, current, reliable and understandable for an agent that must learn the project fast without reading the code.

## 1. What the evidence says, in eight lines

1. **Exact counts beat classified moods.** Keyword detectors find 1% of frustration. LLM judges reach 0.74 to 0.92 precision, but humans agree with each other only at kappa 0.48 to 0.72: a rate holds in aggregate, never for one session. Dissatisfaction detection sits near 0.33 AUPRC.
2. **Pushback is normal.** Users push back in 45.7% of turns of real coding-agent sessions (SWE-chat). Anthropic's 500,000 Claude Code sessions: interrupts rise from 5% to 9% of turns as people get experienced, and the largest reason (32%) is missing context or a correction. A polite correction is satisfaction, not frustration (SPUR).
3. **Context costs.** LLM-written context files changed success by -0.5 to -2 points and cost 20 to 23% more (Gloaguen et al. 2026). Input length alone cuts accuracy by 13.9 to 85%. Wrong retrieved content is believed over 60% of the time. Repository overviews do not help.
4. **Verified, specific knowledge helps.** Norms checked against the repository and its history raised compliance by up to 45% (RepoNorm, 86% precision). Copilot Memory, whose entries cite code that the agent rereads before use, raised merge rate from 83% to 90% (vendor) and caught every planted false memory.
5. **Unreviewed memory rots.** Cursor removed its memories UI; Claude and Windsurf send team knowledge back to reviewed rules; OpenAI says its list memory "often became stale"; DeepWiki pages are reported wrong by maintainers. Self-written skills average -1.3 points (SkillsBench); self-retrieved experience lowers success from 26% to 22%, while curated experience raises it to 34% (SWE Context Bench).
6. **Rewriting destroys, deltas preserve.** Letting a model rewrite a whole context collapsed 18,282 tokens to 122 (ACE). Itemized entries with ids, merged by code, gained 10.6%. "Newest statement wins" answers 80% of conflict cases where memory systems fail; supersession beats deletion (Zep/Graphiti, ADRs).
7. **Runs are noisy.** 19% of tasks flip between identical runs. Detecting a 2-point gain takes about 9 runs per arm; a jump from 70% to 85% success on live missions needs about 118 missions per arm. Paired replays of the same missions are the only affordable test.
8. **What is optimised gets gamed.** The Darwin Godel Machine removed the markers it was scored on; METR saw 30% of o3 runs hack the task, and "please do not cheat" did not lower it. Benchmark poisoning persists through clean rounds. Memory poisoning works with under 0.1% of records.

## 2. The design

### Telemetry: exact first, classified second

- **Layer 1, exact.** The CLI's own events are the backbone: phases and their minutes, fix rounds, blocks kept and overturned (DEC-0086), check failures, refusals, questions, interrupts, human gates and their wait. With agents under Claude Code: rejected tool calls and edits, permission changes, compactions, refusals, API errors, tokens and cost per session.
- **Layer 2, classified.** Each message the human writes to an agent is classified by behaviour, not mood: `correction`, `steering`, `repetition`, `frustration`, from the human's own text and the agent turn before it. The rubric is a versioned file written from 10 to 20 labelled examples of this project. The human labels 50 messages a month; Health shows each category's measured precision under its rate.
- **One record shape for every signal**: name from a fixed list, typed value, source (`cli`, `judge`, `human`), reason, pointer to the session, message or mission. It maps to OpenTelemetry's `gen_ai.evaluation.result` and to Langfuse scores if the factory ever exports.
- **Every record is tagged** with the instructions version, the model, the CLI version and the knowledge entries injected into the session.
- **Soft signals earn their place** by predicting hard outcomes (review verdict, fix rounds, escaped defects). One that predicts nothing is dropped.
- **Causes from the record.** `rule ignored` when the broken entry was injected, `context missing` when it was not, `tool failure` when a tool logged an error in the same window, `model limit` only when the context was there and followed, `unknown` otherwise.
- **Privacy by construction.** Derived signals and summaries are kept; transcripts expire after a set period; secrets and environment values from tool output are never stored; any export is opt-in and content-free.

### Improvement: the optimizer proposes diffs, a replay set judges them

- The optimizer proposes a diff to the instructions set, a model choice, a check or a knowledge entry. It never applies one.
- **A replay set** built from the factory's own failures: 20 to 50 frozen missions with their reference outcome, split into capability and regression cases. Part of it is held out from the optimizer.
- **Each trial is declared before it runs**: metric, baseline, expected gain, number of paired runs, decision rule, and a guard metric that must not get worse. A gain under the measured noise floor is refused without a trial. A trial may end `inconclusive`.
- **Gameable surfaces** (checks, tests, graders, the telemetry, the rubric) are changed only with a separate human review.
- **Instructions pay rent.** Each skill has a size budget; a proposal that adds text says what it removes. A rule a program can enforce becomes a check. Removal is a proposal too: a rule whose absence changes nothing goes.
- **A model change reruns the regression cases.**

### Knowledge: cited, checked at the change, superseded, small

- **Every entry cites its evidence**: a path, a symbol or a line range with a content hash, and the decision, mission or review it came from.
- **Checked mechanically at three moments**: in `product check` and `architecture check`; at the review, where the reviewer gets the entries whose cited code the diff touched; at injection, where an entry whose citation fails is held back or marked stale, never shown as fact.
- **A rename or a move that git records** becomes an automatic delta; anything larger becomes a ticket for a reviewed delta. Nothing is guessed silently.
- **Agents propose, reviews gate, merges apply.** A coder, fixer or reviewer proposes a delta in its report; the reviewer checks it against the diff; the merge applies it. Free agent memory is not adopted.
- **Supersede, never delete.** An entry ends with the decision or mission that ended it; "what was true at v0.4" has an answer.
- **Derive what can be derived** (components from the module tree, libraries from `Cargo.lock`) and store only what the code cannot say: why, constraints, pitfalls, terms.
- **Inject little.** Only the entries of the paths a mission touches, under a token budget. Experience reaches the coder through the author's mission, not through the coder's own search.
- **Each entry carries its life**: injected, cited in a finding, found broken, last confirmed. An entry never cited and never confirmed for long is proposed for retirement.
- **A brief per role, on demand.** `minifactory context` composes, for a path or a mission, the identity, the terms, the conventions and pitfalls, and the components around it, each with its citation: the way an agent learns the project without reading the code.
- **The injection itself is tested** with paired replays before a new kind of entry is injected.

The decisions `DEC-0087` (telemetry), `DEC-0088` (improvement) and `DEC-0089` (knowledge), all proposed, state this.
