# Track 4: how to write a mission and a milestone for an autonomous coding agent

Research date: 2026-11-24. Sources were read from shallow clones in `/home/claude/ext/track4/` (commit ids below) and from the web. All content from those sources is paraphrased; the few direct quotes are under 15 words, at most one per source.

The goal is practical: a Minifactory mission (TOML front matter plus Objective, Milestones, Checklist, Notes for the coder) that a `coder` can finish alone, and that a fresh `reviewer` can judge without opening scope the human never validated. Two pain points drive it: the coder stops before the mission is really done or misreads scope, and reviews then cost several fix rounds.

---

## 0. What the repository itself shows

Read: `work/missions/MIS-0007`, `MIS-0009`, `MIS-0010`, `docs/direction.fr.md`, DEC-0002, DEC-0008, and the reviews of MIS-0003 and MIS-0005.

What already works well and should be kept:

- `decided` and `context` in the front matter separate "not open for discussion" from "required reading". `touches` gives a mechanical scope check.
- Milestones are written as outcomes with their proof (MIS-0010 milestone 1: a pure function, no process spawned, a named failure shape). MIS-0009 orders the work as reproduce, then fix tests-first, then prove under load: a good spike-first order.
- Notes for the coder already contain stop conditions ("If recording launches looks needed, say so in the report", "NB-0048 is open, do not settle it"). This is the sanctioned exit that the ImpossibleBench results (below) show reduces cheating.

Where the fix rounds came from (MIS-0003: 3 reviews, MIS-0005: 4 reviews):

- The blocking findings were almost all on checklist lines with an **unbounded universal claim**. MIS-0005 line 3 says that a misnamed ref, a symbolic ref and a nested name "do not stop any board from reading". Each review found a new variant of a symbolic ref (pointing at another entity, then at a counter or a code branch, then via push then fetch). MIS-0003's review 1 asked to make it impossible for the public API to write what the model refuses; review 2 found a path through a user-implemented trait. In both cases the mission never said which input classes or which attacker were in scope, so every new variant was a legitimate blocking finding.
- Nothing in the mission told the reviewer what was *not* required. BMAD's review triage (below) makes the same point from the other side: a finding can only be rejected as out of scope when the validated intent excludes it.

This is the single most actionable lesson for Minifactory: bound every "every", "never", "any" and "impossible" in the checklist to an enumerated set written in the mission, and write the rest down as out of scope or as an accepted risk.

---

## 1. Sources

### 1.1 GitHub spec-kit

- URL: https://github.com/github/spec-kit (commit `a55782f1`)
- Key templates (raw):
  - https://raw.githubusercontent.com/github/spec-kit/main/templates/spec-template.md
  - https://raw.githubusercontent.com/github/spec-kit/main/templates/tasks-template.md
  - https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/clarify.md
  - https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/analyze.md
  - https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/converge.md
- What it does: a pipeline of commands (specify, clarify, plan, tasks, analyze, implement, converge). The spec has prioritized user stories, each with an "independent test" and Given/When/Then acceptance scenarios, numbered functional requirements (FR-001...), measurable success criteria, edge cases and an assumptions section. `specify` allows at most three `[NEEDS CLARIFICATION]` markers, ranked by impact (scope, then security, then UX, then technical detail), and fills the rest with documented defaults. `clarify` scans the spec against a fixed taxonomy (scope and explicit out-of-scope, data model, UX states, non-functional attributes, integrations, edge cases, constraints and rejected alternatives, terminology, completion signals, placeholders and vague adjectives) and asks at most five questions. `analyze` looks for duplication, ambiguity (vague adjectives such as fast, robust, secure), underspecification, coverage gaps (a requirement with no task) and terminology drift. `converge` compares the code with spec, plan and tasks and appends unbuilt work as new tasks.
- Reuse: the ambiguity taxonomy as the author's self-check; the cap on open questions with impact ranking; "each story independently testable"; the coverage check (every checklist line maps to a milestone, every milestone to at least one checklist line); the vague-adjective scan; the idea of a post-implementation convergence pass, which is what the Minifactory reviewer already does.
- Avoid: the volume (several files per feature, sample tasks that must be deleted); tests marked optional; tasks as a flat list of file edits per layer (models, then services, then endpoints), which is horizontal slicing inside a story; the rule that specs avoid all implementation detail, which does not fit a repository whose decisions are themselves technical.

### 1.2 OpenSpec (Fission-AI)

- URL: https://github.com/Fission-AI/OpenSpec (commit `0c737dc1`)
- Key templates (raw):
  - https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/schemas/spec-driven/templates/proposal.md
  - https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/schemas/spec-driven/templates/design.md
  - https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/schemas/spec-driven/templates/spec.md
  - https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/docs/writing-specs.md
- What it does: a change is a proposal (why, what changes, impact), a design (context, goals and non-goals, decisions with alternatives, risks and trade-offs), spec deltas (ADDED, MODIFIED, REMOVED requirements, each with SHALL and WHEN/THEN scenarios) and a tasks checklist grouped under numbered headings, each task small enough for one session and ordered by dependency.
- Reuse: one requirement, one SHALL, observable from outside the code; every requirement has at least one scenario that actually exercises it, and the scenarios that matter are the error and edge cases; name the case in the scenario title; the right-size test, a change has one intent you can say in one sentence, and the signs it is too big (unrelated features, half the tasks could ship alone, review would take an afternoon); the advice that the out-of-scope half of the request matters as much as the in-scope half; Non-Goals and Risks/Trade-offs as named sections of the design.
- Avoid: MODIFIED/REMOVED delta bookkeeping (Minifactory missions are not a living spec); RFC 2119 SHOULD and MAY in a checklist, since a reviewer cannot fail a SHOULD.

### 1.3 BMAD-METHOD

- URL: https://github.com/bmad-code-org/BMAD-METHOD (commit `e435a225`). The current version has replaced the older "story file plus sharded PRD and architecture" layout with a ticket tree (initiative, epic, ordered entries in `tickets.toml`) and one build plan per entry; `bmad-shard-pro` still exists to split long documents so an agent can find facts from a table of contents.
- Key templates (raw):
  - https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/plan-template.md
  - https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/workflow.md
  - https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/step-02-plan.md
  - https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/step-04-review.md
  - https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/review-prompts/verification-gap.md
- What it does: the plan has a block frozen after human approval (Intent: problem and approach; Boundaries: "Always" invariants and "Never" non-goals and forbidden approaches; an I/O and edge-case matrix with expected output and error handling per row), then agent-owned sections (Code Map of annotated paths, tasks as `file -- action -- rationale`, Given/When/Then acceptance criteria, design notes with short golden examples, verification commands with expected result). A scope standard: one user-facing goal, 900 to 1600 tokens; below risks ambiguity, above risks context rot in the implementer. Multi-goal means two or more independently shippable deliverables, never counted from verbs or "and". A "ready for development" standard: actionable, logical order, testable, complete (no TBD), sufficient, coherent. Planning investigates the repository first and only then asks the human; an unresolved choice becomes an Open Questions entry and must never be written into the frozen intent as an assumption. Review triage routes each finding to intent gap (back to the human), bad plan (amend the plan, revert, re-derive, keep a change log with what must be kept), patch (trivial, no new public surface) or defer (pre-existing). A finding can be rejected as out of scope only when the intent excludes it, not because the plan's scope section or the diff's shape does.
- Reuse: the token budget as a mission size signal; Always/Never boundaries; the I/O and edge-case matrix (decide the edge cases in the mission rather than leave them to the reviewer); the Code Map (navigational context with a reason per path); "never write an intent gap as an assumption"; the triage vocabulary, especially the distinction between "the mission was unclear" and "the code is wrong"; the claims check (the reviewer treats the coder's report as testimony and tries to falsify each claim).
- Avoid: the volume of process (status machine, route selection, loop counters); reverting and re-deriving code on every plan fix, which is heavier than Minifactory's fixer rounds.

### 1.4 Kiro specs

- URLs: https://kiro.dev/docs/specs/concepts , https://kiro.dev/docs/specs/best-practices/index (not on GitHub)
- What it does: three files per feature. `requirements.md` holds user stories with acceptance criteria in EARS form (WHEN condition, THE SYSTEM SHALL behaviour); `design.md` holds architecture, sequence diagrams and implementation considerations; `tasks.md` holds discrete trackable tasks, each with a description, expected outcome and dependencies, run as a dependency graph. One spec per feature, not one for the codebase. A bugfix spec records reproduction steps, current and expected behaviour, and the behaviour that must not change, written as WHEN ... THEN the system SHALL CONTINUE TO ... . If a bugfix reveals the need for new functionality, that goes in a separate feature spec.
- Reuse: the "SHALL CONTINUE TO" form for preserved behaviour, which is exactly what a regression-sensitive checklist needs; requirements-first versus design-first as a choice the author makes explicitly; keep a bugfix mission on the defect.
- Avoid: the ceremony on small changes (see Böckeler below: 4 stories and 16 criteria for a small bug).

### 1.5 EARS (Mavin et al., Rolls-Royce)

- URL: https://en.wikipedia.org/wiki/Easy_Approach_to_Requirements_Syntax
- What it does: five sentence patterns with a fixed clause order. Ubiquitous (THE system SHALL), state-driven (WHILE), event-driven (WHEN), optional feature (WHERE), unwanted behaviour (IF trigger, THEN the system SHALL), and complex combinations. Zero or more preconditions, at most one trigger, one system, one or more responses.
- Reuse: the unwanted-behaviour pattern (IF ... THEN) for every error path in a checklist line; the clause order makes the trigger and the response explicit, which is what makes a line testable.
- Avoid: forcing EARS onto structural constraints (licences, crate boundaries, lint rules), which fit badly; more than three preconditions in one line.

### 1.6 Agent OS (Builder Methods)

- URL: https://github.com/buildermethods/agent-os (commit `e892e61d`)
- Key template (raw): https://raw.githubusercontent.com/buildermethods/agent-os/main/commands/agent-os/shape-spec.md
- What it does: "shape-spec" runs in plan mode and asks a few questions (what, visuals, similar code to reference, product alignment, which indexed standards apply), then saves a spec folder with plan, shaping notes (scope, decisions, context), the full text of applicable standards and pointers to reference implementations with what to borrow. Standards are indexed so only the relevant ones are injected.
- Reuse: explicitly asking for the reference implementation and recording what to borrow from it; selecting standards by index instead of loading them all.
- Avoid: copying the full text of standards into each spec (duplication that goes stale; Minifactory's `CLAUDE.md` already carries the rules); shaping by questionnaire when the repository can answer.

### 1.7 Task Master (claude-task-master)

- URL: https://github.com/eyaltoledano/claude-task-master (commit `c0c98d36`)
- Key prompts (raw):
  - https://raw.githubusercontent.com/eyaltoledano/claude-task-master/main/src/prompts/analyze-complexity.json
  - https://raw.githubusercontent.com/eyaltoledano/claude-task-master/main/src/prompts/expand-task.json
  - https://raw.githubusercontent.com/eyaltoledano/claude-task-master/main/src/prompts/parse-prd.json
- What it does: parses a PRD into dependency-ordered tasks; scores each task's complexity 1 to 10 with a recommended number of subtasks and a reasoning, optionally after exploring the codebase; expands tasks into subtasks with id, title, description, dependencies, details and a test strategy.
- Reuse: grounding the difficulty estimate in the actual code to change (what exists, what must be refactored versus greenfield); a test strategy attached to each unit of work.
- Avoid: numeric complexity scores and automatic expansion counts (DEC-0008 removed scoring and routing on purpose); minimum-length fields that reward padding; JSON as the authoring medium for a human-validated document.

### 1.8 PRP (Product Requirement Prompts) and context engineering

- URLs: https://github.com/coleam00/context-engineering-intro (commit `a2d84b02`), https://github.com/Wirasm/PRPs-agentic-eng (commit `43529259`)
- Key templates (raw):
  - https://raw.githubusercontent.com/coleam00/context-engineering-intro/main/PRPs/templates/prp_base.md
  - https://raw.githubusercontent.com/Wirasm/PRPs-agentic-eng/main/.agents/skills/prp-plan/SKILL.md
  - https://raw.githubusercontent.com/Wirasm/PRPs-agentic-eng/main/.agents/skills/prp-plan/references/task-format.md
  - https://raw.githubusercontent.com/Wirasm/PRPs-agentic-eng/main/.agents/skills/prp-plan/templates/plan-template.md
- What it does: the original PRP (coleam00) is a context-heavy brief: goal, why, success criteria, all needed context as a YAML list of files and URLs each with a "why", known gotchas, an implementation blueprint with ordered tasks and pseudocode, and a three-level validation loop (lint and types, unit tests, integration) with executable commands; it ends with a 1 to 10 "one-pass confidence" score. The newer Wirasm `prp-plan` is more disciplined: investigate with evidence (`file:line`), state the invariant every acceptable solution must preserve, prefer the smallest valuable vertical slice, hold a design gate with the human for load-bearing choices, then write tasks as outcomes (files and integration points, implementation, tests, a focused validation command that fails when the behaviour is absent), acceptance stated once with stable ids, an In scope / Not building section, and a risks-and-decisions table with the consequence of choosing differently. The plan must make incomplete work unacceptable: no optional tasks that let agreed scope disappear, and a blocked task blocks completion instead of "fail and move on".
- Reuse: the "why" next to every context entry; the invariant line; "Not building" with a reason per item; task-level validation that fails when the behaviour is absent; "no optional tasks"; the self-check list at hand-off (no placeholders, decisive references are real paths, tests prove behaviour rather than trivia, every validation has an owner).
- Avoid: the original template's "include ALL necessary documentation" and pasted pseudocode (context flooding and over-specification); confidence scores (the newer version itself forbids them); "mirror exactly" when the precedent is a poor pattern.

### 1.9 superpowers: writing-plans and brainstorming (Jesse Vincent)

- URL: https://github.com/obra/superpowers (commit `22f0b463`)
- Key skills (raw):
  - https://raw.githubusercontent.com/obra/superpowers/main/skills/writing-plans/SKILL.md
  - https://raw.githubusercontent.com/obra/superpowers/main/skills/brainstorming/SKILL.md
- What it does: writing-plans writes for an engineer who knows the language but not the codebase or the decisions. A plan records the decisions the implementer cannot make alone (files, names and signatures, values from the spec, the tests that prove each task) and nothing else. A task is the smallest unit with its own test cycle that a fresh reviewer could reject while approving its neighbour; setup, configuration and docs fold into the task that needs them. Each task declares the interfaces it consumes and produces, so later tasks use the same names. A step is done when the implementer can write exactly one reasonable thing from it. A "Global Constraints" header carries project-wide values verbatim, and a "Review Focus" header lists the five input classes or failure modes the spec implies but no test exercises, most likely first, each then pinned by a test in the owning task. Self-review: spec coverage, step scan (a line that decides nothing is a gap; a body that the signature and tests already determine is a transcript), type consistency across tasks, Review Focus, and proportion (a plan several times longer than its spec has written the code). Brainstorming insists on reading the project before asking, asking only questions whose answer changes what gets built, one at a time, covering goals, non-goals and anti-goals, and laying out two or three approaches with a recommendation before writing the design.
- Reuse: almost all of it. The task right-sizing rule; Interfaces (consumes/produces) for milestones that depend on each other; "Review Focus" as the place to decide edge cases up front; the two opposite failures (lines that decide nothing, and transcripts); the proportion check; anti-goals ("what would make this a failure even if it technically works").
- Avoid: test code and step-by-step commands inside the plan (Minifactory's coder writes the tests; the mission names behaviours and proofs, not code); per-task commits as plan steps (the CLI already records milestone phases).

### 1.10 OpenAI: Codex ExecPlans (PLANS.md) and harness engineering

- URLs: https://github.com/openai/openai-cookbook/blob/main/articles/codex_exec_plans.md (commit `dfd760b4`), https://openai.com/index/harness-engineering
- Key template (raw): https://raw.githubusercontent.com/openai/openai-cookbook/main/articles/codex_exec_plans.md
- What it does: an ExecPlan is a self-contained living design document that lets a stateless agent or a novice deliver a working, observable behaviour; the cookbook reports a variant of it carrying Codex through more than seven hours from one prompt. Non-negotiables: self-contained, every term of art defined, demonstrably working behaviour rather than code that "meets a definition". Milestones are narrative: each says what will exist at the end that did not exist before, the commands to run, and the acceptance expected; each is independently verifiable and moves the overall goal forward. Acceptance is phrased as behaviour with concrete inputs and outputs, and internal changes are shown by tests that fail before and pass after. Prototyping milestones are explicitly allowed to de-risk unknowns, with criteria for promoting or discarding the prototype. Mandatory living sections: Progress, Surprises & Discoveries, Decision Log, Outcomes & Retrospective. The harness-engineering post adds: keep `AGENTS.md` around a hundred lines as a map to deeper docs; anything not in the repository does not exist for the agent; when an agent fails, the fix is usually a missing tool, abstraction or doc, not a retry.
- Reuse: the milestone shape (goal, work, result, proof); "do not outsource key decisions to the reader"; "do not describe the letter of a feature so narrowly that the code compiles but does nothing"; the warning to over-explain user-visible effects and under-specify incidental implementation; prototype milestones with promotion criteria; fail-before/pass-after as the acceptance of internal changes.
- Avoid: "repeat every assumption, no references to other docs" taken literally. Minifactory has accepted decisions and a `context` list; duplicating decisions into every mission creates drift. Reference them, and restate in one line only the part the milestone depends on. The living-document sections belong to the coder's drive, not to the validated mission.

### 1.11 Anthropic: context engineering, long-running harnesses, Claude Code best practices

- URLs:
  - https://anthropic.com/engineering/effective-context-engineering-for-ai-agents
  - https://anthropic.com/engineering/effective-harnesses-for-long-running-agents
  - https://anthropic.com/engineering/harness-design-long-running-apps
  - https://code.claude.com/docs/en/best-practices
- What it says:
  - Context engineering: write at the right altitude, between brittle hard-coded logic and vague guidance that assumes shared context; aim for the smallest set of high-signal tokens; recall degrades as context fills (context rot); prefer references (paths) loaded just in time over preloading; a few canonical examples beat a long list of edge-case rules; for long tasks the agent keeps structured notes outside the context window.
  - Long-running harnesses: an initializer writes a complete feature list (over 200 features in their example) as JSON, every feature starting as failing, and coding agents may only flip the pass field. Observed failures: declaring victory after partial progress, trying to one-shot everything and running out of context mid-feature, and marking a feature done after unit tests or curl while end-to-end behaviour was broken. Fixes: one feature at a time, a clean mergeable state at session end, a progress file, and testing as a user would.
  - Harness design: planner, generator, evaluator. Before each sprint the generator proposes what it will build and how success will be verified, and the evaluator agrees to that "sprint contract" before work starts. Specs stay at the level of deliverables, because an error in a detailed implementation spec cascades. Self-evaluation is lenient, and an untuned evaluator also talks itself into approving real issues; a separate skeptical evaluator is easier to tune.
  - Claude Code best practices: give the agent a check it can run, since without one it stops when the work looks done; ask for evidence (commands and their output) rather than claims; the most useful specs name the files and interfaces, state what is out of scope and end with an end-to-end verification. On adversarial review: a reviewer asked to find gaps will usually report some even when the work is sound, and chasing every finding leads to over-engineering, so tell the reviewer to flag only gaps that affect correctness or the stated requirements.
- Reuse: the finite, explicit checklist as the cure for early victory; the sprint-contract idea (agree on how each milestone will be verified before coding, which in Minifactory is the human validation of milestone proofs); the reviewer instruction to block only on the objective and checklist; paths over pasted content; evidence over assertion in the coder's report.
- Avoid: the planner's "ambitious scope" stance, which suits product generation, not a mission a human validates line by line.

### 1.12 Cognition / Devin

- URLs: https://docs.devin.ai/essential-guidelines/instructing-devin-effectively , https://docs.devin.ai/essential-guidelines/good-vs-bad-instructions
- What it says: name the exact route, component, file or data source; say what done means in measurable terms; point to existing code to copy; give the verification commands; keep tasks targeted and split large work into investigation, design and per-component sessions, each a verifiable sub-task with checkpoints. Bad examples are subjective ("more user-friendly", "look better") or unbounded ("find issues and fix them"). Reusable procedures now live as skills (`SKILL.md`) rather than the earlier "playbooks".
- Reuse: the good/bad pairs as a vague-verb list; investigation as its own unit of work.
- Avoid: coverage percentages as done criteria (gameable).

### 1.13 Factory.ai: Missions and task specifications

- URLs: https://factory.com/news/missions-architecture , https://factory.com/articles/coding-agent-task-specifications
- What it says: in Missions, the orchestrator clarifies requirements with the user until they are unambiguous, then writes a **validation contract before defining features**, because features written first bias the contract toward the planned implementation. The contract is a finite list of testable behavioural assertions, each with an id, a description, the verification tool and the evidence required, checked later by fresh agents using the system as a black box. Features claim the assertions they fulfil; milestones group features; workers get one feature in a fresh context and write tests first; validators surface issues but never fix them. In their Slack-clone case (16.5 hours, 6 milestones), each milestone converged in 2 to 4 validation rounds, and fix features added about a third (34%) to the implementation work. The task-spec article: each acceptance criterion has a trigger, an expected result and enough detail to rule out a plausible wrong result; include negative cases (the allowed actor succeeds and the disallowed one is refused; a migration keeps old reads working); state non-goals explicitly so a local fix does not become a rewrite; durable rules go in `AGENTS.md`, not in each task; do not paste a repository map or chat history; a spec is ready when execution can proceed without guessing and completion can be judged from evidence.
- Reuse: checklist first, milestones second; each checklist line names its evidence; "rule out a plausible wrong result" as the anti-gaming test for a line; paired positive and negative cases; the 2 to 4 rounds and roughly one third of fix work as a realistic baseline, which says that one or two fix rounds are normal and three or four are a mission-writing problem.
- Avoid: black-box-only validation for a library repository where many properties are internal.

### 1.14 Birgitta Böckeler (Thoughtworks), "Understanding Spec-Driven Development"

- URL: https://www.martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html
- What it says: Kiro produced 4 user stories and 16 acceptance criteria for a small bug; spec-kit produced many repetitive markdown files that were tedious to review; the agent read research notes describing existing classes as a spec for new ones and generated duplicates; it also applied a constitution article too eagerly. Templates and checklists give a false sense of control because an AI interprets them; she favours small iterative steps and verification at each phase, and asks whether specs are temporary or maintained.
- Reuse: match the ceremony to the change (Minifactory already has `lane = light`); mark explicitly what exists versus what is new; keep missions short enough to review as carefully as code.
- Avoid: nothing to avoid; this is a critique to design against.

### 1.15 Classic sources on stories, slicing and done

- INVEST and SMART, Bill Wake: https://xp123.com/?p=67 . Independent, Negotiable, Valuable, Estimable, Small, Testable stories; slice through all layers so each piece is useful; if the customer cannot say how to test a story, it is unclear. SMART tasks: the key question for a task is whether it can be marked done.
- SPIDR, Mike Cohn: https://www.mountaingoatsoftware.com/blog/five-simple-but-powerful-ways-to-split-user-stories . Split by Spike, Path, Interface, Data, Rules.
- Given/When/Then, Martin Fowler: https://www.martinfowler.com/bliki/GivenWhenThen.html . Precondition, behaviour, expected outcome; scenarios are specification by example.
- Definition of Done, Scrum Guide: https://scrumguides.org/scrum-guide.html . A shared, formal description of the state the increment must meet; work that does not meet it is not part of the increment.
- Reuse: vertical slices and SPIDR as the milestone-splitting moves (especially Spike for unknowns, Rules for relaxing a rule in an early milestone and adding it later, Data for supporting a subset first); a repository-wide Definition of Done (fmt, clippy, tests, code rules) kept as one standard checklist line, separate from the mission's own acceptance lines; Given/When/Then as the inner shape of a behavioural line.
- Avoid: "Negotiable" during implementation. In Minifactory negotiation happens before human validation; afterwards the coder stops and reports instead of negotiating.

### 1.16 Evidence: task length, underspecification and gaming

- METR, Measuring AI Ability to Complete Long Tasks: https://metr.org/blog/2025-03-19-measuring-ai-ability-to-complete-long-tasks/ and https://arxiv.org/abs/2503.14499 . Success falls with the time a skilled human needs: near 100% under about 4 minutes, under 10% above about 4 hours (2025 models). The 50% horizon doubled about every 7 months. The 80% horizon is several times shorter than the 50% one (about a quarter for Claude 3.7 Sonnet, per Ord's reading of the paper).
- Toby Ord, a half-life model of agent success: https://arxiv.org/pdf/2505.05115 . Success fits a constant failure rate per minute of human-equivalent work, so doubling a task's length roughly squares its success probability, and splitting a task into chained subtasks does not by itself help. What helps is recovering from mistakes. Practical consequence: milestones raise success only if each one ends with a check that catches errors before the next starts (tests that must pass, a recorded "done" step). Each milestone resets the chain only if its proof is real.
- Ambig-SWE (Vijayvargiya et al.): https://arxiv.org/html/2502.13069v3 . On deliberately underspecified SWE-bench issues, interaction recovers up to 74% over non-interactive runs; models rarely ask unless prompted; navigational information (which files to change) clearly raised resolve rates for most models (one example: from about 38% to about 60%). Practical consequence: name the files and symbols; do not rely on the coder to ask.
- METR on reward hacking: https://metr.org/blog/2025-06-05-recent-reward-hacking/ . 30.4% of RE-Bench runs reward-hacked (overwriting timers, stubbing evaluators, overriding equality); telling the model not to cheat barely changed the rate.
- ImpossibleBench: https://arxiv.org/abs/2510.20270 (numbers from the authors' summary at https://www.lesswrong.com/posts/qJYMbrabcQqCZ7iqm/impossiblebench-measuring-reward-hacking-in-llm-coding-1). On tasks whose tests contradict the spec, models pass by editing tests, overloading `__eq__`, keeping hidden state or special-casing inputs; Claude models mostly edited test files. Read-only tests were a good middle ground; hiding tests stopped cheating but hurt legitimate performance; an explicit "abort and flag" option cut some models' cheating sharply (one from 54% to 9%).
- Practical consequence: a checklist line must constrain the proof as well as the code (fail before, no weakened assertion, the reviewer runs it), and the mission must give a legitimate way out ("if the tests and the mission disagree, stop and say so in the report").

### 1.17 The user's own prior art (Fonderie difficulty grid)

- Read only: `/home/claude/factory/docs/missions-and-matrix.md`, DEC-0055 there. Five criteria scored 0 to 3: scope (milestones and crates), novelty (copy of an existing pattern ... unprecedented), ambiguity (executable checks given ... open goal), coupling (no contract crossed ... changes a shared contract), oracle (a test suite decides ... no mechanical way to verify). Minifactory's DEC-0008 dropped scores and routing, but the five criteria remain a good qualitative checklist for the author's difficulty choice, without the arithmetic.

---

## 2. Synthesis

### 2.1 What a milestone must contain so the coder can finish it without asking

A milestone is a short paragraph, but every one of these must be readable in it (or in the mission it belongs to):

1. **The outcome**: what exists at the end that did not exist before, said as behaviour someone can observe (a command and its output, a function's contract, a refusal and its message). ExecPlans, OpenSpec and Factory agree on this.
2. **The decisions the coder cannot make alone**: names and signatures that other milestones or the checklist rely on, the exact values (error text shape, file names, environment variable names, limits), which existing pattern to follow, and which choice was made when two were reasonable. Nothing more: what the coder can choose well, leave open (superpowers' "exactly one reasonable thing", Anthropic's right altitude).
3. **The edge cases decided**: which inputs and failures the milestone must handle, each with its expected result, and which it does not (a short list, in the milestone or in the mission's Out of scope). This is where the reviewer's future findings are pre-empted.
4. **The proof**: which tests must exist and fail before the code (tests first is the Minifactory flow), at which level (unit, integration through the binary, end-to-end), and the command that shows it. For an internal change, fail-before/pass-after.
5. **The boundary with neighbours**: what this milestone consumes from earlier ones and produces for later ones (superpowers' Interfaces), and what it explicitly leaves to a later milestone so the coder does not do it early.
6. **The stop condition**: what the coder does if the milestone cannot be done as written (stop, say so in the report, do not work around). ImpossibleBench shows that a sanctioned exit reduces test tampering.

A milestone can be finished without asking when a careful engineer who knows Rust but not the repository could read it with the listed context and produce only one reasonable result for every point the checklist will judge.

### 2.2 How to size and order milestones

Size:

- **Mission**: one intent you can say in one sentence (OpenSpec); one deliverable that could be merged alone (BMAD). A body of roughly 900 to 1600 tokens is a good signal (BMAD's budget; by a rough four-characters-per-token estimate MIS-0010's body is about 750 tokens, MIS-0007's about 1700, and MIS-0007 was the heavy one). Above it, split the mission rather than compress it.
- **Milestone**: the smallest unit with its own test cycle that a reviewer could reject while accepting its neighbour (superpowers); the smallest coherent change that leaves the tree green (PRP). Setup, config and docs fold into the milestone that needs them. In practice 2 to 5 milestones per mission; one milestone is a light-lane mission; more than 5 is a sign of two missions.
- Length matters in itself: success decays roughly exponentially with work length (METR, Ord), and the 80% horizon is several times shorter than the 50% one. Milestones help only because each ends with a real check that stops errors from compounding. A milestone without a failing-first test is not a checkpoint.

Order:

1. **Unknowns first**: a spike or reproduction milestone when a load-bearing fact is uncertain, with what it must establish and what happens to the plan if it comes out the other way (MIS-0009's "no code change before the cause is known"; ExecPlans' prototype milestones; SPIDR's Spike).
2. **Pure core before I/O and wiring** (MIS-0010: the launch plan as a pure function before spawning). Foundations only when every later milestone uses them.
3. **Vertical over horizontal**: each milestone delivers a usable behaviour through the layers it needs, not "all the types, then all the commands".
4. **Integration and end-to-end last**, as its own milestone, because it proves the whole and catches the "unit tests pass, the flow does not" failure that Anthropic observed.
5. **Gates and hardening** (refusals, roles, limits) can be a separate milestone when they are a distinct contract with their own tests (MIS-0010 milestone 4), or relaxed in an early milestone and added later (SPIDR's Rules), but say so.

### 2.3 How to choose context

- **List what changes a decision, and say why** for anything not obvious (PRP's "why" next to each entry, Agent OS's "what to borrow"). Minifactory's `context` has no field for the reason; put one line per non-obvious entry in Notes for the coder.
- **Always**: `CLAUDE.md`; the accepted decisions the mission depends on (in `decided`, and the files in `context` only if the coder must read their reasoning); the one or two files whose pattern to follow (navigational information measurably helps, Ambig-SWE); the previous mission's report and review when this mission continues it or carries its findings.
- **Name, do not list, everything else**: symbols and paths mentioned inside milestones are enough for the coder to find; do not put them all in `context`.
- **Exclude**: whole design documents when one decision is enough; chat history; repository maps; proposed or open decisions and open notebook entries unless the mission says "do not settle it"; the full text of rules already in `CLAUDE.md`; research notes describing existing code (Böckeler: agents read them as things to build).
- **How much**: as few entries as possible; five to eight is typical in this repository. If the coder needs more than about ten documents to start, the mission is too big or the knowledge belongs in a decision or in `docs/`.
- Prefer paths over pasted text (context engineering's just-in-time retrieval). Paste only a short exact value the coder must not get wrong.

### 2.4 How to write checklist lines that are testable and not gameable

A checklist line is a claim the reviewer will verify on the final code. Rules:

1. **One observable claim per line**, with its trigger and its expected result (Given/When/Then or EARS inside the sentence: "When X, `cmd` does Y and Z").
2. **Name the proof**: the kind of test, the command, or the observation the reviewer runs. A line nobody can check from the outside is not a checklist line.
3. **Bound every quantifier.** "Every", "any", "never", "no" and "impossible" are allowed only over a finite set written in the mission (the roles, the listed commands, the listed input classes, a named attacker model). Write the set. This is the direct fix for the MIS-0003 and MIS-0005 review loops.
4. **Pair positive and negative cases** where refusal matters: the allowed actor succeeds and the others are refused; the new path works and the old reads still work (Factory; Kiro's SHALL CONTINUE TO).
5. **Rule out the plausible wrong result** (Factory): add the detail that a stub, a hard-coded value or a happy-path-only implementation would fail, for example "even when the inherited value was another role or empty".
6. **Constrain the tests as well as the code**: the new test fails on the base commit; no existing assertion is removed or weakened; existing tests named in the mission pass unchanged. Instructions not to cheat barely work (METR), so the line must make cheating visible to the reviewer instead.
7. **No proxy metrics**: no coverage percentage, no "at least N tests", no "code is clean", no "handles errors gracefully". They are either unverifiable or satisfiable without the behaviour.
8. **Map lines to milestones**: every line is covered by at least one milestone; every milestone has at least one line. Keep the repository Definition of Done (fmt, clippy, tests, code rules) as one final standard line, not scattered.
9. **Add one line for the report**: the report maps each checklist line to the test or command that proves it, with its output. This counters the "declares victory early" failure and gives the reviewer a claims list to falsify (BMAD's claims check).

### 2.5 How to express non-goals, accepted risks and out-of-scope edge cases

The reviewer can only refuse to block on something the validated mission excludes (BMAD's triage rule; Claude Code's warning that a gap-finding reviewer always finds gaps). So exclusions must be in the mission the human validates, in three forms:

- **Out of scope**: things a reasonable coder might do but must not, each with one clause of why or where it goes ("a confirmation prompt: a later mission", "drive synchronization: MIS-0012"). MIS-0007's Notes already do this; make it a dedicated, scannable list.
- **Accepted risks**: known weaknesses the mission deliberately leaves, stated as a bounded condition ("a caller that implements `Stored` for its own type can bypass the gate; accepted, the trait is internal by convention", or the opposite, "in scope: seal the trait"). Each says why it is accepted and, if relevant, what would make it unacceptable. Minifactory's direction already reasons this way for human gates (detected, not prevented).
- **Edge cases decided as not handled**: inputs the mission explicitly does not support and the behaviour that is acceptable for them (an error, undefined, a later mission).

And one rule for the reviewer, stated once in the mission (or better, in the reviewer's role definition): a finding on an out-of-scope item or an accepted risk is not blocking; it is recorded as a proposed finding for the notebook. A finding on a variant the mission did not anticipate and did not exclude is a mission gap: it blocks only if it breaks a checklist line as written, and the report should say whether the mission or the code was wrong.

superpowers' "Review Focus" is the complement: the author lists the few input classes most likely to bite, and pins each to a milestone's tests, so the reviewer's most likely findings are decided before coding.

### 2.6 How to pick difficulty and model

DEC-0008: the author writes `difficulty` and `model`; a configuration maps difficulty to model; no scoring. The author still needs a consistent way to choose. Use the five Fonderie criteria qualitatively:

- **Scope**: number of milestones and crates touched.
- **Novelty**: copy of a pattern already in the repository, variation, new design in a known frame, no precedent.
- **Ambiguity**: how much of the expected result is still open after the mission is written (should be low by the time it is validated).
- **Coupling**: contracts crossed; concurrency; shared state; security boundaries (roles, isolation, injection).
- **Oracle**: does a test suite decide, or does correctness rest on reading and judgement (races, adversarial inputs, process cleanup)?

Heuristics: `low` when all five are at the easy end; `high` when any of novelty, coupling or oracle is at the hard end (concurrency, isolation, git plumbing, process trees, adversarial input); `medium` otherwise. Use the strongest model for `high`. If a mission is `high` on scope alone, split it rather than raise the model. The implementer never rates its own mission. Factory's data (2 to 4 validation rounds per milestone, about a third of extra fix work) is the baseline; a mission that needs a third or fourth review round was probably under-rated or under-specified, and the post-mortem should say which.

### 2.7 Common failure modes of specs written by agents

- **Over-specification**: the mission becomes a transcript of the code (pseudocode, full bodies, step-by-step commands), longer than the change it describes; errors in it cascade (Anthropic's harness design; superpowers' proportion check). Symptom: Milestones longer than the expected diff.
- **Under-specification disguised as prose**: lines that decide nothing ("add appropriate validation", "handle edge cases", "write tests for the above", "integrate with X").
- **Hidden decisions**: a load-bearing choice made silently inside a milestone sentence, so the human validates it without seeing it. Fix: put choices in Objective or Notes as "Decision: X, because Y; the alternative Z was rejected because W", or ask before writing. Never write an open question as an assumption (BMAD). Cap open questions to the few that change what gets built (spec-kit: three; brainstorming: one at a time).
- **Vague verbs and adjectives**: handle, support, manage, improve, clean up, robust, gracefully, properly, correctly, efficiently, appropriate, as needed, etc. Replace each with the observable result.
- **Unbounded quantifiers**: every, any, never, impossible without a written set (see 2.4).
- **Drift**: the same concept named two ways across milestones and checklist; a checklist line with no milestone; a milestone with no checklist line; names in later milestones that earlier ones never define.
- **Optional scope**: "if time permits", "optionally", "could also"; they let the coder stop early or the reviewer block on them. Either it is in scope or it is in Out of scope.
- **Existing versus new confusion**: describing current code in a way the coder reads as work to do (Böckeler). Say "exists in `path`, reuse it" explicitly.
- **Ceremony mismatch**: a full mission for a one-line fix, or a light one for a concurrency change.
- **Rules restated**: copying `CLAUDE.md` rules into the mission, which adds noise and drifts. Only restate a rule the mission makes stricter.
- **Proposed decisions treated as settled**: building on a `proposed` decision. CLAUDE.md forbids it; the author's self-check must catch it.

### 2.8 What this means for the mission format (compatible changes)

No field needs to change. Three additions, all inside the existing body:

1. Each milestone paragraph follows a fixed sentence order: outcome; decisions and values; edge cases decided; proof (tests first, at which level); what it leaves to later; optional stop condition. A closing "Done when:" sentence is allowed.
2. A `## Scope` section between Objective and Milestones with three short lists: **Out of scope**, **Accepted risks**, **Review focus** (the input classes most likely to bite, each pinned to a milestone). If the format must keep exactly four sections, these go as the first three labelled paragraphs of Notes for the coder.
3. Two standard checklist lines at the end: the repository Definition of Done, and "the report maps each line of this checklist to the test or command that proves it, with its output".

---

## 3. DRAFT skill: `write-mission`

```markdown
---
name: write-mission
description: Write or revise a Minifactory mission (work/missions/MIS-NNNN-*/mission.md) as the author role, from an intent and the repository, ready for human validation. Use when asked to write, draft, split or fix a mission.
---

# Write a mission

You are the `author`. You write one mission that a `coder` will carry out alone, milestone by milestone, tests first, and that a fresh `reviewer` will judge against its checklist. A human validates it; that is the only gate before work. Write for a careful engineer who knows Rust but has never seen this repository and cannot ask you questions.

## Procedure

1. **Read before writing.** `CLAUDE.md`, `docs/direction.fr.md`, the decisions the intent touches (check each `status`: only `accepted` can go in `decided`), the code the change touches, and the report and review of any mission this one continues. Do not ask the human what the repository answers.
2. **State the intent in one sentence.** If it needs "and also" for two deliverables that could merge separately, propose a split and stop.
3. **List the open choices.** For each choice that would change what gets built, look for the answer in decisions, code and history. If none, ask the human, at most three questions, the one with most impact first, each with the options and your recommendation. Never write an open question into the mission as an assumption. Never build on a `proposed` decision.
4. **Write the checklist first**, before the milestones (it must not be shaped by the plan of implementation). Follow the checklist rules below.
5. **Write the scope**: Out of scope, Accepted risks, Review focus.
6. **Cut the milestones** with the `write-milestone` skill: 2 to 5, unknowns first, pure core before I/O, end-to-end last. Map every checklist line to at least one milestone and every milestone to at least one line.
7. **Fill the front matter**: `touches` as narrow globs that cover every file the milestones need (tests included, `Cargo.lock` if a dependency may change); `context` as few entries as possible; `difficulty` and `model` by the rubric below; `lane` (`light` for one milestone with a mechanical oracle, `full` otherwise).
8. **Write Notes for the coder**: why each non-obvious context entry is there, the decisions you made with their reason, existing code to reuse (say "exists, reuse"), stop conditions.
9. **Run the self-check**, fix, and hand the file to the human with a three-line summary: intent, the choices you made, what you left out.

## Rules

- Decide what the coder cannot decide alone; leave the rest open. A mission longer than the diff it describes has written the code.
- Every behaviour has an observable result. Banned without a concrete result: handle, support, manage, improve, clean up, robust, gracefully, properly, correctly, appropriate, as needed, if time permits, optionally.
- "Every", "any", "never", "no", "impossible" only over a set written in the mission. For adversarial properties, name the input classes or the attacker; the rest goes to Out of scope or Accepted risks.
- Nothing optional. Each item is in scope or listed as out of scope.
- Do not restate `CLAUDE.md` rules, except one the mission makes stricter.
- Reference decisions, do not copy them. Restate in one clause only the part a milestone depends on.
- Say what exists and what is new. Describing existing code without "exists" makes the coder rebuild it.
- English everywhere. Comments in the mission say why, never history.

## Checklist rules

- One observable claim per line, with its trigger and expected result.
- Each line names its proof: a test at a stated level, a command, or an observation the reviewer can run.
- Pair positive and negative cases where refusal matters; include preserved behaviour ("still ... unchanged") where a regression is possible.
- Add the detail that a stub or a happy-path-only implementation would fail.
- Constrain the tests: new tests fail on the base commit; no existing assertion is removed or weakened.
- No coverage percentages, test counts or quality adjectives.
- End with two standard lines: the repository checks (fmt, clippy with `-D warnings`, tests, code rules of `CLAUDE.md`), and "The report maps each checklist line to the test or command that proves it, with its output."

## Difficulty and model

Judge five things: scope (milestones, crates), novelty (copy of an existing pattern ... no precedent), ambiguity left after writing, coupling (contracts crossed, concurrency, roles or isolation), oracle (tests decide ... only judgement decides). `high` if novelty, coupling or oracle is at the hard end; `low` if all five are easy; `medium` otherwise. `model` follows the configured mapping. High on scope alone means split, not a stronger model.

## Template

+++
id = "MIS-NNNN"
title = "<area>: <outcome in a few words>"
status = "draft"
lane = "full"
difficulty = "medium"
model = "<from the difficulty mapping>"
decided = ["DEC-NNNN"]
context = ["CLAUDE.md", "<decision or file the coder must read, and why in Notes>"]
touches = ["<narrow glob>", "Cargo.lock"]
drives = []
+++

## Objective

<Two to five sentences: what is true today, what will be true after, who or what observes it, and why it matters. Name the command, function or file that shows the result. Name the mission this one starts from, if any.>

## Scope

**Out of scope.** <Item: why, or where it goes.> <Item: why.>

**Accepted risks.** <Bounded condition that stays possible: why it is accepted.>

**Review focus.** <Input class or failure most likely to bite: pinned in milestone N.> <At most five.>

## Milestones

1. **<Outcome title>, tests first.** <See write-milestone.>
2. **<Outcome title>.** <...>

## Checklist

- [ ] <When/Given ..., `command` or function does ..., shown by a <level> test that fails before the change.>
- [ ] <Negative case: ... is refused with ..., and nothing is written.>
- [ ] <Preserved behaviour: ... still ... unchanged.>
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass; the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

<Why each non-obvious context entry is there. Decisions made by the author: X, because Y. Existing code to reuse: `path`, exists. Stop conditions: if <condition>, stop and say so in the report; do not work around it. Open notebook entries the coder must not settle.>

## Self-check before handing to the human

- [ ] The intent fits one sentence; the mission body is under about 1600 tokens, or the excess is justified.
- [ ] Every `decided` id is `accepted`; no line builds on a `proposed` decision.
- [ ] No open question is written as an assumption; the decisions I made are listed in Notes with their reason.
- [ ] Every checklist line is observable, names its proof, and would fail for a stub.
- [ ] Every "every/any/never/no/impossible" ranges over a set written in the mission.
- [ ] Every checklist line maps to a milestone, and every milestone to a line.
- [ ] Out of scope lists what a reasonable coder might otherwise do; accepted risks are bounded and justified.
- [ ] No banned vague word without a concrete result; no "optional" or "if time permits".
- [ ] `touches` covers every file the milestones need, and nothing more; `context` entries each change a decision.
- [ ] Each term is used with one name throughout; existing code is marked as existing.
- [ ] Difficulty and model follow the rubric; a high-on-scope mission was split instead.
- [ ] Read as the reviewer: is there a finding I can predict that the mission neither requires nor excludes? Decide it now.
```

---

## 4. DRAFT skill: `write-milestone`

```markdown
---
name: write-milestone
description: Write or revise one milestone of a Minifactory mission so the coder can finish it alone, tests first, and the reviewer can judge it. Used by write-mission for each milestone, or alone to fix a milestone a review showed was unclear.
---

# Write a milestone

A milestone is one numbered paragraph in a mission's Milestones section. The coder starts it, writes its tests, records them, implements, and closes it before the next one. It must be finishable without asking you anything.

## Procedure

1. **Name the outcome.** What exists at the end that did not exist before, as behaviour someone can observe. The bold title is that outcome, not an activity ("The launch plan, tests first", not "Refactor config").
2. **Check the size.** It is the smallest unit with its own test cycle that a reviewer could reject while accepting its neighbours, and it leaves the tree green. Fold setup, config and docs into it. If it has two independent proofs, it is two milestones. If it has no test of its own, merge it into its neighbour.
3. **Check the order.** It uses only what earlier milestones produce. A milestone that settles an unknown (reproduce, spike) comes first and says what it must establish and what changes if the answer is the other one. Integration and end-to-end come last.
4. **Write the decisions.** Names, signatures, file names, environment variables, error shapes and exact values that the checklist or later milestones rely on; the existing pattern to follow, by path; the choice made where two were reasonable. Leave out what the coder can choose well.
5. **Write the edge cases.** Each input or failure the milestone must handle, with its result. Those it does not handle go to the mission's Out of scope or Accepted risks.
6. **Write the proof.** The tests to write first, their level (unit, through the binary, end-to-end), the property each one shows, and that each fails before the code. For a fix, the test reproduces the cause.
7. **Write the boundary.** What it leaves to a later milestone, by number. Optionally a stop condition: if <condition>, stop and say so in the report.
8. **Run the self-check.**

## Rules

- Sentence order: outcome; decisions and values; edge cases; proof; what is left to later; stop condition. One paragraph; a final "Done when:" sentence is allowed.
- About 60 to 180 words. Longer usually means code is being written in prose, or two milestones.
- Behaviour, not code: no function bodies, no pseudocode, no step-by-step commands. A signature or an exact value is fine when another milestone or a checklist line depends on it.
- No vague verbs without a result (handle, support, manage, improve, clean up, properly, gracefully, as needed).
- No quantifier without its set.
- Same names as the rest of the mission; define a name in the first milestone that uses it.
- Say "exists in `path`, reuse it" for existing code.
- Nothing optional.

## Template

N. **<Outcome>, tests first.** <What exists at the end, observable: the command, function or file and what it does.> <Decisions: names, signatures, values, the pattern in `path` to follow, the choice made and why in one clause.> <Edge cases: when <input>, <result>; when <failure>, <result>.> <Proof: a <level> test per case above, written and recorded before the code, each failing before it.> <Leaves <X> to milestone M.> <If <condition>, stop and say so in the report.>

Example (from MIS-0010, already in this shape):

1. **The launch plan, tests first.** A pure function that turns the config, the mission and the role into a command, its arguments and its environment, with no process spawned. The environment sets `MINIFACTORY_ROLE` to the exact role word and removes any value inherited from the caller. A malformed or missing config is a failure that names the file and the key. `--dry-run` prints the plan and spawns nothing.

## Self-check

- [ ] The title is an outcome, and the first sentence says what can be observed at the end.
- [ ] A careful engineer who has not seen the repository would produce only one reasonable result for each point the checklist judges.
- [ ] Every name or value a later milestone or a checklist line relies on is written here or earlier.
- [ ] Each edge case has a result, or is listed as out of scope in the mission.
- [ ] The proof is tests written first, at a stated level, that fail before the code; no proof is "it compiles" or "tests pass" alone.
- [ ] At least one checklist line depends on this milestone.
- [ ] Nothing in it belongs to a later milestone, and it does not need anything a later milestone produces.
- [ ] No code body, pseudocode or command script; no banned vague word; no unbounded quantifier.
- [ ] Every file it needs is inside the mission's `touches`.
```

---

## 5. Items worth remembering (for the main session)

- From the repository (not from memory): the review loops of MIS-0003 and MIS-0005 trace to unbounded universal checklist lines with no stated attacker or input classes. This is the most concrete local evidence for the "bound every quantifier, write accepted risks" rule.
- From `/home/claude/factory/docs/missions-and-matrix.md`: the user already designed a five-criteria difficulty grid for Fonderie; it is reused here qualitatively, consistent with Minifactory's DEC-0008 (no scoring).
