# Community feedback on agent skills and planner / coder / reviewer / fixer pipelines

Research date: 2026-11-24. Track: what practitioners report. All claims are paraphrased. Evidence labels: SINGLE (one anecdote or one small test), REPEATED (several independent reports), MEASURED (numbers from a controlled or instrumented test; sample size noted).

Caveat on dates: several pages show no absolute date (Hacker News shows relative ages). Where so, I give the relative age as seen on 2026-11-24 and the fact that it is approximate.

---

## 1. Which skills and skill packs are useful, which are too heavy, and what people change

### 1.1 The big packs and their reputation

- Superpowers (brainstorm, plan, TDD, subagent-driven development with two reviewers per task). Reported as valuable for the forced sequence and for the artifacts it leaves (specs, plans). Individual modules (debug, plan, brainstorm) are said to carry much of the value at lower cost. Token cost is built into the design: brainstorms, long specs, adversarial spec review and subagent dispatch all spend tokens before code exists. Experienced solo developers are advised to install selected modules, not the whole plugin. https://mcp.directory/blog/superpowers-skill-worth-it-2026 (updated 2026-06-12). Evidence: REPEATED (commenters in one thread, plus a second article saying the same).
- Same verdict from a comparison article: Superpowers' ceremony is overhead on small tasks, a bare prompt is better for a change describable in one sentence. https://theaiengineer.substack.com/p/superpowers-vs-gsd-vs-compound-engineering (2026-08-01). Evidence: SINGLE opinion, consistent with the above.
- The most concrete failure report: a ~300-line Rust CLI took about 9 hours instead of an expected 20 to 30 minutes with Superpowers v4.0.3. Brainstorming ran although the spec was clear, the planning skill produced a 1000+ line plan for 11 tasks, and the subagent-driven skill dispatched an implementer, a spec reviewer and a code-quality reviewer per task, with re-review after every fix, for 33+ subagent calls. The reporter estimates 10 to 50x overspend (estimate, not measured). Claude followed the loop literally and kept going after the user interrupted. Reporter's proposed fixes: a complexity threshold before the workflow activates, permission for the agent to skip a disproportionate workflow, a warning before multi-subagent launches, no multi-agent default. https://github.com/anthropics/claude-code/issues/21564 (undated; Claude Code 2.1.22, so roughly early 2026). Evidence: SINGLE, but the mechanism is clear and is the exact pattern our pipeline risks.
- Superpowers 5's own guidance reportedly tells users that their CLAUDE.md or AGENTS.md should win over its internal instructions, and some users say Claude makes more mistakes with it than without. https://mcp.directory/blog/superpowers-skill-worth-it-2026 . Evidence: SINGLE to REPEATED (anecdotes).
- GSD (Get Stuff Done): plan, execute, review each in a fresh session or fresh subagent context, state kept in files on disk. Praised for marathon work and context rot, small verifiable tasks, goal-backward checks. Criticised as heavyweight, slower than prompting on small work, overkill for single-file changes. https://www.pulumi.com/blog/claude-code-orchestration-frameworks/ (2026) and https://theaiengineer.substack.com/p/superpowers-vs-gsd-vs-compound-engineering (2026-08-01). The author of the GSD explainer claims fewer correction cycles from clean-context review, no data. https://www.mindstudio.ai/blog/gsd-framework-claude-code-clean-context-phases (2026-03-24). Evidence: REPEATED opinion, no measurements.
- gstack (23 specialist roles): called heavy for work that is not product work, and weak at the actual code writing. https://www.pulumi.com/blog/claude-code-orchestration-frameworks/ . Evidence: SINGLE.
- Compound Engineering: records each bug or correction into a rules file future agents load; parallel persona reviewers are token-heavy because review cost multiplies by the number of reviewers, so the author suggests gating them to security or money related changes. https://theaiengineer.substack.com/p/superpowers-vs-gsd-vs-compound-engineering . Evidence: SINGLE.
- Native features (plan mode, native skills, built-in subagents) now cover part of what the packs used to supply, which weakens the case for heavy packs. https://mcp.directory/blog/superpowers-skill-worth-it-2026 . Evidence: SINGLE.

### 1.2 What people change when they trim or fork

Reported trims, all from the sources above:
- Gate the ceremony by task size (skip planning and TDD for throwaway work, skip phase ceremony on small tasks, gate multi-persona review to risky changes).
- Keep a lean set: core rules, a few skills, hooks. One commenter reports low token use this way.
- Add a CLAUDE.md line telling the agent to implement small tasks directly and not use the planning or subagent skills unless asked (workaround suggested in the issue above).
- Keep the project's own CLAUDE.md or AGENTS.md as the authority over the pack.
No survey data exists on which changes are most common. Evidence for "what forks change": SINGLE suggestions, convergent.

### 1.3 What is reported as useful across sources

- Artifacts on disk (plan file, spec, report) that the next fresh agent reads, instead of conversation history. (GSD, Superpowers, the "separate verifier" write-up in 3.4.)
- Verification before "done" with commands whose output is pasted (see 3.4).
- A short, fixed review output format with severity (see 3.3).
Evidence: REPEATED.

---

## 2. What makes a skill trigger and be followed

### 2.1 Official documentation (authoritative on limits)

- Description: required, max 1,024 characters, third person, say what the skill does and when to use it, include trigger terms; vague descriptions are the stated anti-pattern. SKILL.md body under 500 lines; references one level deep (nested references lead to partial reads such as head -100); a table of contents for reference files over 100 lines. Match freedom to fragility: high freedom for review-like judgment, low freedom (exact commands) for fragile sequences. Use copyable checklists for multi-step work and run-validator, fix, repeat loops. Build at least three evaluations, test with Haiku, Sonnet and Opus. https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices (fetched 2026-11-24).
- Claude Code docs: the description plus when_to_use text is truncated at 1,536 characters in the listing, so put the key use case first. disable-model-invocation: true removes the skill from the model's view (and blocks preloading into subagents) and suits side-effect workflows. context: fork runs the skill in a subagent that does not see the conversation, so the skill must be a complete task. After invocation the rendered SKILL.md stays in the conversation; on auto-compaction only the first 5,000 tokens of each skill are re-attached, within a 25,000 token combined budget, newest first. https://code.claude.com/docs/en/skills (fetched 2026-11-24). Evidence: official documentation.

Consequence: a long SKILL.md both costs tokens every turn after invocation and may be cut to its first 5,000 tokens after compaction. Put the rules that must survive at the top.

### 2.2 Measured activation results

- 650-trial study (Opus 4.5, 3 skills, 18 queries, 3 description styles, 4 environment conditions, 3 reps): overall activation 88.9%. Passive "Use when..." descriptions activated 87.5% bare, directive imperative descriptions 100% bare. Odds ratio about 20.6 for directive vs passive. A prompt-submit hook alone cut passive activation to 37%, but directive and expanded styles stayed at 100% with it. Adding extra keywords to frontmatter had no measurable effect. Author's own limits: one model, three skills, tool restriction unlike real use, directive wording may lose force if many skills all shout. https://medium.com/@ivan.seleznov1/why-claude-code-skills-dont-activate-and-how-to-fix-it-86f679409af1 (2026). Evidence: MEASURED, small, single author.
- Vercel's eval, as discussed on Hacker News: in 56% of eval cases the skill was never invoked even when available. A permanent AGENTS.md docs index scored 33/33 against 31/33 for skills (32/33 with an explicit "use the skill" prompt) and 29/33 baseline, per one commenter reading screenshots. Vercel's theory: always-in-context text removes the decision point. Commenters note the sample is small and that skills and AGENTS.md are both just context composed by the harness. https://news.ycombinator.com/item?id=46809708 (about 9 months before 2026-11-24, so around early 2026). Evidence: MEASURED but small, plus REPEATED anecdotes of low adherence unless the skill is named explicitly.
- A troubleshooting article says autonomous triggering succeeds about 50% of the time even with valid setup, that a default listing budget of roughly 15,000 characters can silently truncate descriptions when many skills are installed (raise with SLASH_COMMAND_TOOL_CHAR_BUDGET), that YAML block scalars reformatted by Prettier can break loading, and that directive wording helped on 5 of 6 public skills in Anthropic's own testing. https://dev.to/lizechengnet/why-claude-code-skills-dont-trigger-and-how-to-fix-them-in-2026-o7h (Mar 15, 2026). Evidence: SINGLE source, partly unverified claims (the 50% and Anthropic test figures are not backed by a linked dataset).

### 2.3 What works, what fails (synthesis)

Works:
- Directive description with explicit triggers and a negative constraint naming what the agent would otherwise do itself (measured above).
- Naming the skill in the prompt or invoking it by slash command; for a pipeline where roles are fixed, the orchestrator should load the skill explicitly, not rely on auto-trigger. (REPEATED anecdote on HN.)
- Bundled scripts for deterministic steps; only their output costs tokens. Official docs plus an HN commenter citing a diagram skill that ships scripts.
- Content that is always needed goes in AGENTS.md / CLAUDE.md, situational content in skills. (Vercel eval and HN discussion.)
- Specific, narrow descriptions, no overlapping triggers between skills (measured study's recommendation, HN commenters).

Fails:
- Passive descriptions, many skills with overlapping triggers, descriptions pushed past the budget.
- Skills that hold large reference text inline.
- Hooks that inject a "use skill X" instruction can cause over-eager activation (HN comment).
- Rigid loops with no proportionality check (the 9-hour report).
- Reportedly, first-person phrasing was followed slightly more than "you must" commands in a small informal Gemini test on the same HN thread. Evidence: SINGLE, weak, do not build on it.

Open question flagged by an Ask HN thread: whether skills beat the same text in AGENTS.md at equal context budget is not settled; the main agreed benefit is lazy loading. https://news.ycombinator.com/item?id=49139845 (about 3 months before 2026-11-24). Evidence: opinion.

---

## 3. Multi-agent pipelines of planner / implementer / reviewer / fixer

### 3.1 Does a separate reviewer help?

- Anthropic's own Claude Code team runs Claude review on every PR. Substantive review comments on internal PRs rose from 16% to 54% when it launched; merged PRs more than doubled June to September and the share needing reverts fell by over 40%. Multiple agents look for bugs and a separate group votes, posting only findings enough agree on. https://claude.dev/blog/solving-code-review-at-anthropic/ (2026-10-15). Evidence: MEASURED internally, vendor-reported, not independently verified.
- A small instrumented case: a one-line missing clamp (a value could go negative) was caught by a per-task reviewer subagent against the spec; the later tasks built without review had no bugs surfaced by tests and linting, so the marginal value of review there is unclear. https://lukaszblania.com/blog/subagent-review-loop-budget-limit/ (2026-08-06). Evidence: SINGLE anecdote.
- Review by a different model family: one preprint on 116 LiveCodeBench tasks found a reviewer lifted pass rate from 71.6% to 89.7% when Codex GPT-5.5 wrote the draft and Claude Opus 4.7 reviewed, but when Opus 4.7 wrote the draft, self-review changed nothing (91.4%) and Codex review lowered it to 82.8%. So review helps most when the reviewer is stronger than or different from a weaker writer, and can hurt a strong writer (regression rates on previously passing drafts: 2.6% to 11.2%). One model pair, static reviewer that cannot run code. https://arxiv.org/html/2607.21656v1 (2026-07-22). Evidence: MEASURED, small and narrow.
- An essay argues same-family review shares blind spots, citing self-preference studies on question answering, and admits nobody has measured it on code review. https://dev.to/gabrielanhaia/dont-let-claude-review-claudes-code-models-that-think-alike-make-the-same-mistakes-55bp (Nov 5, 2026). Evidence: indirect, extrapolated.
- Passing the diff through a review pass before declaring done raised useful-suggestion rate from under 50% to about 75% in one blogger's setup, mostly by prompt iteration; the main cause of useless findings was being out of scope. https://hamy.xyz/blog/2026-02_code-reviews-claude-subagents (2026-02-20). Evidence: SINGLE, self-estimated.

### 3.2 What goes wrong with reviewers

- Over-review and invention: a reviewer instructed to default to "changes requested" invents objections and the revise-reject loop does not converge; the author confirmed on harder plans that the reviewer keeps finding new concerns each round; single skeptical reviewers are inconsistent; hitting the cap stalls the pipeline. https://dev.to/execute25/i-built-a-multi-agent-loop-where-an-adversarial-claude-reviewer-reads-your-actual-codebase-before-2d8n (June 25, 2026, year inferred from context). Evidence: REPEATED within the thread (author plus commenters).
- Unbounded loops in packs: per-task spec reviewer then quality reviewer, each re-run after every fix (the 33-subagent report in 1.1).
- False and misread findings: a bot review of 162 findings (3 critical, 80 major, 79 minor) had some not real, one misread of a lock lifetime, two fixes not applicable as written. Treat findings as drafts to verify. https://lukaszblania.com/blog/subagent-review-loop-budget-limit/ . Evidence: SINGLE.
- Churn on pre-existing code: Anthropic found about 59% of what its reviewer kept re-flagging was code present since the first pass, which fed endless rounds. https://claude.dev/blog/solving-code-review-at-anthropic/ . Evidence: MEASURED internal.
- Out-of-scope findings are the main reason a finding is judged useless (HAMY blog above).

### 3.3 Fixes that were reported to work

From Anthropic (measured internally, https://claude.dev/blog/solving-code-review-at-anthropic/):
- Tag every finding Important, Nit or Pre-existing; drop style-only and cleanup-only findings (A/B tested before keeping); separate pre-existing bugs from the change under review.
- Convergence controls: cap of three rounds, diff-only re-review after the first passes, flag the whole class of a bug in one go, never repeat a posted finding.
- Result: PRs passing after one review-and-fix round went from 65% to 78%; PRs needing five or more rounds from 8.9% to 1.5%; mean reviews to pass from 2.08 to 1.32.
- Every finding must be answered by fixing or by closing with a reason, so a false positive has a cheap exit.

From community builders:
- Harness-side stop conditions, not model-side: max rounds (default 3), time budget (45 minutes), converged, stuck detection, then human pause. Nits are closed and written to a memory file the reviewers read first; HIGH or CRITICAL findings are reproduced by a verifier agent and marked confirmed or refuted; a fix that turns tests red is reverted and deferred. https://github.com/BishalSunuwar202/claude-review-loop (undated, 2026). Evidence: SINGLE design, not benchmarked.
- Stuck detection by hashing the artifact: if it did not change after a revision and the verdict is still negative, stop. Calibrate strictness to scope, approve when only stylistic objections remain, human override at the cap. No automatic escalation to a bigger model because deadlocks usually come from under-specified plans. https://dev.to/execute25/i-built-a-multi-agent-loop-where-an-adversarial-claude-reviewer-reads-your-actual-codebase-before-2d8n . Evidence: SINGLE, partly planned, calibration "helps but does not stop the loop".
- Separate read-only verifier that gets only the criteria, the diff and the implementer's report (not its reasoning), re-runs commands, checks for weakened tests, placeholder code and out-of-scope edits; gate closes on PASS, escalates to a human after two failed verifications. https://dev.to/yureki_lab/how-i-stopped-my-ai-coding-agent-from-claiming-done-too-early-ln8 (2026). Evidence: SINGLE, author states hit rate not measured.
- Review only against the written spec, one small task at a time, gate the next task on the previous review. https://lukaszblania.com/blog/subagent-review-loop-budget-limit/ .

### 3.4 The implementer declaring done too early (and stopping early)

- Causes reported: the author is the only judge of its own work; vague criteria ("make it more robust"); hedged language such as "should pass" meaning tests were not run; loosened assertions; placeholder returns; one of three criteria silently dropped; later tasks stacked on a false "done". https://dev.to/yureki_lab/how-i-stopped-my-ai-coding-agent-from-claiming-done-too-early-ln8 . Evidence: SINGLE, but each failure mode is a familiar one.
- Another write-up attributes quitting mid-task to long edit runs making stopping feel natural, missing build or test feedback being read as confirmation, and loose instructions letting the agent pick its own stop point. Fixes: numeric completion criteria (count remaining matches, require zero), explicit checkpoints, a fixed completion-report template that forbids "complete" while build or tests fail, and a verifier script that exits non-zero, optionally run by a PostToolUse hook with short output and affected tests only. https://claudelab.net/en/articles/claude-code/claude-code-task-abandonment-prompt-verification-loop (2026). Evidence: SINGLE, practical.
- A related failure in orchestration: a background subagent can return an interim report while its own command still runs, and the real result arrives later; orchestrators that treat the first message as final act early. Key results by task id, keep tasks open until a confirmed report, set per-task timeouts. https://mer.vin/news/why-claude-code-subagents-hand-back-before-the-job-finishes/ (2026-09-23). Evidence: MEASURED, tiny (one prompt, one model, five trials per job length), but the mechanism matters for any pipeline that launches long test runs in subagents.
- Early multi-agent research systems from Anthropic: vague task text caused duplicated work, gaps and misreading; each delegated task needs an objective, an output format, tool guidance and clear boundaries; effort-scaling rules in the prompt stopped over-spawning (early agents spawned 50 subagents for simple queries). https://www.anthropic.com/engineering/multi-agent-research-system (2025-06-13). Evidence: vendor-reported, qualitative.
- Hooks as enforcement: practitioners recommend moving "must happen" rules from prompt text to hooks and scripts, because prompt rules get skipped. (Claudelab article above; HN comments on skill adherence.) Evidence: REPEATED opinion.

---

## 4. Token and cost numbers for review and fix loops, and tactics

### 4.1 Numbers found

- Anthropic: agents use about 4x the tokens of chat, multi-agent systems about 15x; token volume explained about 80% of performance variance on one benchmark, so cost buys quality, but only pays for high-value tasks. https://www.anthropic.com/engineering/multi-agent-research-system (2025-06-13). Evidence: MEASURED, vendor, research workload not coding.
- Subagent-heavy coding workflows: an estimate of roughly 7x a single thread; a four-level subagent tree used 1.5M tokens against 200K for a flat session (about 7.5x); the author's team sees 5 to 10x. Each subagent carries roughly 3,000 tokens of start-up context. https://www.meritforgeai.com/ai-coding/claude-code-subagent-token-cost-when-worth-it-may-2026/ (2026-05-07). Evidence: one measured example, the rest estimates.
- One measured session: first requests of 19 subagents wrote 12,427 to 40,763 tokens to cache with no cache reads; one long subagent wrote 253,567 in a single request; a third-party report counts 66K to 84K tokens per subagent over a whole run. Anecdotes conflict: one reports a 40% billing cut by delegating grunt work, another hit a plan limit in about 15 minutes with five parallel subagents. The article also cites the Claude Code cost docs for roughly 7x tokens for agent teams in plan mode. https://tokenade.net/en/articles/claude-code-subagents-token-usage (2026-09-17, updated 2026-10-07). Evidence: MEASURED on one session, order-of-magnitude only.
- Review loop tokens: on one branch, a single-agent style review took about 3 minutes, about 100k tokens and 9 findings, a swarm review about 2 minutes, 85k tokens, 4 findings; the author calls it one run, not a rule. https://github.com/BishalSunuwar202/claude-review-loop (2026). Evidence: SINGLE.
- Review economics from the preprint: solo draft cost $0.19 to $0.23 per task, reviewed $0.31 to $0.44, so review roughly doubled cost; cost per net fixed task about $0.95 to $1.40, and some pairings lost net passes. https://arxiv.org/html/2607.21656v1 (2026-07-22). Evidence: MEASURED, narrow benchmark.
- Case with no counts: a per-task review loop needs at least twice the model calls per task; a monthly API cap was hit partway through a ten-task plan. https://lukaszblania.com/blog/subagent-review-loop-budget-limit/ (2026-08-06).
- No source found gave a dollar cost per Anthropic code review, nor a measured cost for Superpowers' per-task double review beyond the 9 hour and 33 subagent anecdote.

### 4.2 Tactics reported to cut cost

- Spawn a subagent only when work is parallel, output is large (about 5,000 tokens or 10 turns), or the parent needs protected context; avoid serial dependent subagents, tiny tasks, and nesting. (meritforgeai, tokenade.)
- Trim CLAUDE.md since subagents load it, or omit it for agents that do not need it; narrow the tools list; use cheaper model for search or summarizing; cap turns; short fixed output formats; measure per agent from transcripts. (tokenade.)
- Cap rounds and time at the harness (3 rounds, 45 minutes), diff-only re-review after the first rounds, drop style-only findings, do not repeat findings. (Anthropic, claude-review-loop.)
- Gate expensive reviewers by risk: run multi-persona or deep review only for security, money, large diffs; Anthropic's Quick, Standard, Deep tiers and the finding that most small PRs come back clean support this. (theaiengineer; claude.dev.)
- Verify findings before fixing: send only confirmed HIGH or CRITICAL to the fixer, close nits without a fix round. (claude-review-loop.)
- Skip review when tests, linter and spec check already prove the change on small, low-risk tasks; one developer's unreviewed tasks 5 to 10 surfaced no bugs. Evidence: SINGLE.
- Put effort-scaling rules into the orchestrator prompt. (Anthropic multi-agent post.)
- Fresh context per phase with state in files avoids carrying a long conversation; GSD users say the main session stays around 30 to 40% utilisation. (theaiengineer; mindstudio.) Evidence: SINGLE claim.

---

## Implications for Minifactory skills

1. Make each skill small and role-specific: one skill per role (author, coder, reviewer, fixer), body well under 500 lines, ideally under about 150, with the must-survive rules in the first screen (compaction keeps only the first 5,000 tokens of a skill).
2. Write descriptions in a directive style with an explicit trigger list and a negative constraint, front-load the use case inside the first 1,536 characters, third person, no overlap between the four skills. Measured activation was far better than with passive "Use when" text.
3. Do not rely on auto-triggering in the pipeline: the orchestrator or CLI should load the role skill explicitly (slash command or preloaded skill) and use disable-model-invocation for side-effect skills. Use auto-trigger only for the human-facing entry point.
4. Put role-invariant rules (no unwrap, report format, scope boundaries) in CLAUDE.md or AGENTS.md, which are always in context, and keep skills for the procedure. This matches the Vercel finding that always-present text is followed more reliably than lazy lookups.
5. Add a proportionality rule to every skill: a trivial mission gets one milestone, no separate reviewer, no extra subagents. The Superpowers 9-hour report is the model failure; the author should write the review tier into the mission (none, quick, standard) and the reviewer skill should obey it.
6. Prevent early stopping with checkable acceptance criteria written by the author: each milestone lists commands whose output proves it (test names, counts, exit codes). The coder skill requires a completion report with pasted command output, a mandatory "Not verified" section, a "Deviations" section, and bans hedges like "should work".
7. Move completion checking out of prose into a script or hook: a milestone gate command that exits non-zero until tests, clippy and the mission checklist pass, so "done" is not the coder's opinion. Keep its output to one line per failure.
8. Reviewer skill: judge only against the mission's stated scope, tests and checklist; findings are tagged blocking, nit or pre-existing; only blocking findings may trigger a fix round; nits go into the report and never into the fix brief; style-only and out-of-scope findings are dropped. Mirror Anthropic's Important, Nit, Pre-existing split.
9. Give the reviewer an explicit approve condition: approve when no blocking finding remains, and "no findings" is a valid outcome. Do not instruct it to default to rejection; reports show that invents objections and prevents convergence.
10. Hard convergence limits owned by the harness, not the model: at most two or three review-fix rounds, then escalate to the human with the open findings; round 2 and later re-review only the diff since the last round; a finding already posted is never repeated; the reviewer flags the whole class of a bug at once.
11. The fix brief contains only confirmed blocking findings, each with file, evidence (command or failing test) and expected behavior. Optionally have blocking findings reproduced (a failing test or command) before the fixer starts; a refuted finding is closed with a reason. This also gives false positives a cheap exit.
12. Keep the reviewer fresh and read-only, giving it the mission, the diff and the report but not the coder's reasoning. Consider a different model for the reviewer when the coder is weaker; with a strong coder, evidence says self-review adds little and cross-review can regress, so make review optional by risk instead of mandatory.
13. Token tactics for the pipeline: have each role return a short fixed-format result; state lives in mission files (plan, report, fix brief) so no agent needs the previous conversation; omit or slim CLAUDE.md for read-only reviewer runs where possible; set a turn cap per role; use scripts for deterministic work (diff scope check, checklist tick, gate) since only their output costs tokens.
14. Delegation text for subagents must contain objective, output format, tools or files to use, and boundaries; vague handoffs caused duplicate work and misreading in Anthropic's research system. The author skill should produce missions that satisfy this by construction.
15. Make the orchestrator robust to interim results: key results by task id and accept only a final report file (the mission's report.md) as completion, not the first message from a subagent, especially when tests run long.
16. Evaluate the skills before trusting them: write at least three test missions per role, run them with and without the skill and with a cheaper model, and track activation, rounds to pass, and tokens per mission. No source measured Minifactory-like pipelines end to end, so own measurement is the only reliable evidence.

---

## Source list

Official documentation
- https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices (fetched 2026-11-24)
- https://code.claude.com/docs/en/skills (fetched 2026-11-24)
- https://www.anthropic.com/engineering/multi-agent-research-system (2025-06-13)
- https://claude.dev/blog/solving-code-review-at-anthropic/ (2026-10-15)

Skill triggering and adherence
- https://medium.com/@ivan.seleznov1/why-claude-code-skills-dont-activate-and-how-to-fix-it-86f679409af1 (2026)
- https://dev.to/lizechengnet/why-claude-code-skills-dont-trigger-and-how-to-fix-them-in-2026-o7h (2026-03-15)
- https://news.ycombinator.com/item?id=46809708 (HN, about early 2026, relative date)
- https://news.ycombinator.com/item?id=49139845 (HN, about 3 months old, relative date)

Skill packs
- https://github.com/anthropics/claude-code/issues/21564 (undated, Claude Code 2.1.22)
- https://mcp.directory/blog/superpowers-skill-worth-it-2026 (2026-06-12)
- https://www.pulumi.com/blog/claude-code-orchestration-frameworks/ (2026)
- https://theaiengineer.substack.com/p/superpowers-vs-gsd-vs-compound-engineering (2026-08-01)
- https://www.mindstudio.ai/blog/gsd-framework-claude-code-clean-context-phases (2026-03-24)

Pipelines, reviewers, completion
- https://github.com/BishalSunuwar202/claude-review-loop (undated, 2026)
- https://dev.to/execute25/i-built-a-multi-agent-loop-where-an-adversarial-claude-reviewer-reads-your-actual-codebase-before-2d8n (June 25, 2026)
- https://hamy.xyz/blog/2026-02_code-reviews-claude-subagents (2026-02-20)
- https://lukaszblania.com/blog/subagent-review-loop-budget-limit/ (2026-08-06)
- https://dev.to/yureki_lab/how-i-stopped-my-ai-coding-agent-from-claiming-done-too-early-ln8 (2026)
- https://claudelab.net/en/articles/claude-code/claude-code-task-abandonment-prompt-verification-loop (2026)
- https://mer.vin/news/why-claude-code-subagents-hand-back-before-the-job-finishes/ (2026-09-23)
- https://arxiv.org/html/2607.21656v1 (2026-07-22)
- https://dev.to/gabrielanhaia/dont-let-claude-review-claudes-code-models-that-think-alike-make-the-same-mistakes-55bp (Nov 5, 2026)

Cost
- https://www.meritforgeai.com/ai-coding/claude-code-subagent-token-cost-when-worth-it-may-2026/ (2026-05-07)
- https://tokenade.net/en/articles/claude-code-subagents-token-usage (2026-09-17, updated 2026-10-07)

Gaps: I could not retrieve Reddit threads directly (search returned mostly blogs and Hacker News); Reddit-specific sentiment is therefore not represented. Several sources are single-author blogs with no data.
