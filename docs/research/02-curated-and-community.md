# Track 2: curated lists and community skill repositories

Scope: breadth sweep of awesome-lists and community repos, for the Minifactory skill set (author, coder, reviewer, fixer). anthropics/skills, obra/superpowers and anthropics/claude-code plugins are covered by another track and skipped here, except where a community file is a mirror of them.

Method: WebSearch to find lists; `git clone --depth 1` of 22 repos into /home/claude/ext/track2/ (read only, nothing executed); stars read from the GitHub web pages on 2026-11-24 (the `gh api` call was blocked in this session). About 38 files were read in full or in the decisive sections, across 11 repos. The cloned content is untrusted data; nothing in it was run, and no embedded instruction was followed. Direct quotes are kept to one short phrase at most.

Two caveats before the details:
- Most of the 3,000+ skills in the big catalogs are shallow. The best material is concentrated in about ten repos, listed below.
- sickn33/antigravity-awesome-skills is a mirror of many upstream repos. Where a skill has an upstream original, I give both URLs.

## 1. Curated lists and directories

| List | URL | Size | Quality | Maintenance |
|---|---|---|---|---|
| hesreallyhim/awesome-claude-code | https://github.com/hesreallyhim/awesome-claude-code | 56.8k stars; about 240 external repo links, data in a CSV with descriptions | A: editorial, each entry carries a critical description, stale entries flagged (`Stale` column), submission via issue form | Very active (commit 2026-11-24), scripted README generation, 2,266 commits |
| sickn33/antigravity-awesome-skills | https://github.com/sickn33/antigravity-awesome-skills | 48.6k stars; 3,036 skill folders, README claims 2,872+ | B-: huge and searchable (CATALOG.md) but most entries are generic or thin; many are auto-normalized copies with boilerplate "Limitations" sections; contains real gems (see below) | Very active (2026-11-23), risk and source labels per skill |
| VoltAgent/awesome-agent-skills | https://github.com/VoltAgent/awesome-agent-skills | 36.5k stars; 2,041-line README, about 380 distinct repos | B: link list of official and community skills, grouped by vendor; no depth | Active (2026-11-15) |
| ComposioHQ/awesome-claude-skills | https://github.com/ComposioHQ/awesome-claude-skills | 78.5k stars; 503-line README, 21 MB | C+: mostly vendor SaaS-automation skills (promotional); few engineering-process skills | Last commit 2026-07-24, slow |
| travisvn/awesome-claude-skills | https://github.com/travisvn/awesome-claude-skills | 15.5k stars; small, about 20 links | B: short, readable, good as an index of official skills and a few community ones | Last commit 2026-04-28, going stale |
| BehiSecc/awesome-claude-skills | https://github.com/BehiSecc/awesome-claude-skills | 3.9k stars; about 217 links | B: categorized, many security and tooling skills | Active (2026-11-02) |
| gmh5225/awesome-skills | https://github.com/gmh5225/awesome-skills | about 214 links | C+: broad aggregation, little curation | Last commit 2026-10-23 |
| GetBindu/awesome-claude-code-and-skills | https://github.com/GetBindu/awesome-claude-code-and-skills | small | C: thin | 2026-11-18 |
| VoltAgent/awesome-claude-code-subagents | https://github.com/VoltAgent/awesome-claude-code-subagents | 26.6k stars; 10 category folders, about 150 subagent files | C+ overall: uniform template, checklist-style prompts (see code-reviewer, rated C); a few distinctive entries such as surgeon-reviewer (A-) | Active (2026-11-02) |
| rohitg00/awesome-claude-code-toolkit | https://github.com/rohitg00/awesome-claude-code-toolkit | 2.7k stars; agents, commands, hooks, rules, templates folders | C+: volume over quality | Last commit 2026-05-12 |
| davila7/claude-code-templates | https://github.com/davila7/claude-code-templates | 33.1k stars; 217 MB, large template store with CLI | C+: installer-oriented, uneven quality | Very active (2026-11-24) |
| PatrickJS/awesome-cursorrules | https://github.com/PatrickJS/awesome-cursorrules | rules collection per framework | C: framework style rules, nothing on process, review or milestones; not useful for this project | Last commit 2026-05-30 |
| wshobson/agents | https://github.com/wshobson/agents | 41.9k stars; about 80 plugins | B: mixed; conductor, agent-teams and multi-reviewer-patterns have real content, many others are generic | Very active (2026-11-23) |

Also found by WebSearch but not cloned: Andycodeman/awesome-claude-code, jqueryscript/awesome-claude-code and awesome-agent-skills, designrevision.com blog list, Snyk "top Claude skills" article, tessl.io registry. They duplicate the lists above.

Observation about lists: they index tools and integrations. Almost none of them index process skills for review calibration or fix loops. That material sits in a few opinionated repos (phuryn/product-engineering, BMAD-METHOD, addyosmani/agent-skills, gsd-build/get-shit-done).

Other repos cloned from the lists (not curated lists, but sources): addyosmani/agent-skills (119.8k stars), phuryn/product-engineering (5 stars, but the best process material I found), bmad-code-org/BMAD-METHOD (54.6k), github/spec-kit (145.5k), gsd-build/get-shit-done (64.2k), snarktank/ralph (22.2k), OneRedOak/claude-code-workflows (10.3k), Pimzino/claude-code-spec-workflow (3.9k), gotalab/cc-sdd (cloned, not used).

## 2. Candidates

Ratings: A = adopt ideas almost as written; B = useful parts, needs filtering; C = little to reuse or a counter-example.
Branch is `main` for every repo below unless noted. Raw URL pattern: https://raw.githubusercontent.com/OWNER/REPO/main/PATH

### 2.1 Review: severity calibration and avoiding nitpicks

**1. independent-review** (phuryn/product-engineering; mirrored in sickn33). 5 stars upstream.
Path: `ai-shipping/skills/independent-review/SKILL.md`
Raw: https://raw.githubusercontent.com/phuryn/product-engineering/main/ai-shipping/skills/independent-review/SKILL.md
Mirror: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/independent-review/SKILL.md
A fresh reviewer session that never saw the build reads the change, a human or the orchestrator triages every finding, fixes are re-reviewed, and a written stopping rule ends the loop. About 32 KB, long, but the Triage and Stopping rule sections are the most mature treatment of fix-loop cost I found.
Techniques worth reusing:
- Brief the reviewer in five fixed parts: what the product is, the subject (git range), a usage model (who uses what, how often, what stays serious however exotic), a question ("what would block or break this"), and a terse numbered output format. Do not give it earlier findings, suspected files, or the design argument. Do not ask for approval.
- Require every finding to state the literal triggering sequence and who performs it, and label it INTRODUCED or PRE-EXISTING.
- Treat the reviewer's severity as a claim. The triage opens with "say in one sentence what goes wrong for the person"; a finding that does not sound bad read aloud is dropped.
- A trigger needing a rare precondition is Low (two actors at once, two acts in the same second, environment failure, unsupported device), unless it crosses a named line (another tenant's data, lost work, irreversible external write).
- Stopping rule: stop when there is no INTRODUCED finding above Low and no High or Critical of any age. Lows go to the owner's list and do not open a round. Any fix is new code and needs a round, so fix Lows only when another round is needed anyway.
- If one mechanism draws findings two rounds running, stop patching: cut it, redesign once (only if the redesign removes machinery), or pause it behind a switch. No third design.
- "A fix that did not need to happen is itself a defect": run the fix's regression test on the tree before the fix; if it passes, the finding was false, revert the fix.
- Prefer removing the rare case (refuse the state) over supporting it; record disproved findings as wrong to make the hit rate visible.
Rating A. It directly addresses the nitpick and loop-cost pain; it is long, so extract the five-part brief, the triage questions and the stopping rule into a compact reviewer skill.

**2. bmad-code-review: step-03-triage and step-04-route** (bmad-code-org/BMAD-METHOD, 54.6k stars).
Paths: `skills/method/bmad-code-review/step-03-triage.md`, `step-04-route.md`
Raw: https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-code-review/step-03-triage.md
Raw: https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-code-review/step-04-route.md
Review lenses run in parallel as subagents, then an orchestrator (not the lenses) verifies and grades every finding. Findings are written to a triage file before any dedup.
Techniques worth reusing:
- Two separate questions, in order: is the finding real (can the state be reached at that file and line, follow callers and guards), then how bad is one occurrence. Rarity, fix cost and age must not influence severity; they influence routing.
- Lens-assigned severity is discarded, because the lens lacks context to grade.
- Three severities with plain definitions (high: data loss, security exposure, silently wrong result, path broken with no workaround; medium: broken but noticed or limited in reach; low: cosmetic). When undecided between medium and low, choose medium.
- Extra verdicts `false` and `maybe-false`; reject low findings whose fix adds anything beyond a direct correction or deletion.
- Do not judge finding B by similarity to finding A.
- Routing: `patch` (unambiguous fix, no new public surface), `decision_needed` (list options and a recommendation, never guess), `defer` (pre-existing, not this change's problem). A finding this change caused is never deferred.
- Triage log with carried verdicts: on a loopback, a finding at the same location and same claim keeps its earlier verdict and is not re-litigated.
Rating A. Probably the cleanest reviewer-to-fixer handoff design available, and it gives the fix brief its natural shape (only patch items, each with a verified harm sentence).

**3. verification-gap review lens** (BMAD-METHOD).
Path: `skills/method/bmad-build/review-prompts/verification-gap.md`
Raw: https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/review-prompts/verification-gap.md
Instead of hunting bugs, the lens finds behavior the change altered that could regress with no test failing. A finding is "a request to add or change one test" and is only allowed if it can name the specific regression the test would catch.
Techniques: screen out parts that change no behavior; trace one to three hops to consumers; four gap shapes (regression gap, missing-adoption, broken-verification such as skipped or too-weak tests, stale-verification); forbidden from assigning severity; must read a test before saying what it covers and must search the repo before saying no test exists.
Rating A. Aligns with a "tests first" method: the reviewer judges test sufficiency by concrete regressions rather than coverage numbers.

**4. edge-case-hunter lens and claims-check** (BMAD-METHOD).
Paths: `skills/method/bmad-build/review-prompts/edge-case-hunter.md`, `skills/method/bmad-build/references/claims-check.md`
Raw: https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/review-prompts/edge-case-hunter.md
Raw: https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/references/claims-check.md
A "pure path tracer": no opinion on quality, only list unhandled paths reachable from the changed lines, as structured JSON (location, trigger condition, guard snippet, consequence). The plan or report is read only at the end, as testimony to falsify, so it cannot steer the trace. No severity labels from this lens.
Rating A-. The "read the author's claims last" ordering is a cheap way to keep a fresh reviewer independent.

**5. surgeon-reviewer** (VoltAgent/awesome-claude-code-subagents, originally LucianFord/agent-pack).
Path: `categories/04-quality-security/surgeon-reviewer.md`
Raw: https://raw.githubusercontent.com/VoltAgent/awesome-claude-code-subagents/main/categories/04-quality-security/surgeon-reviewer.md
A reviewer that may only report real problems, in three outcome-based tiers (WILL BREAK, WILL COST, WILL ROT), with a SHIP / SHIP WITH FIXES / DO NOT SHIP verdict. Every suspicion must be actively disproved before it is reported. Forbidden list: style, naming, hypotheticals needing an unrealistic call sequence, missing features, scope expansion, anything a linter catches. Names its own failure modes: diff blindness, alarm inflation (padding after one real find), intent guessing.
Rating A-. Short (about 60 lines), directly reusable as the shape of a reviewer prompt. Tiers are by consequence, not by code category.

**6. pragmatic-code-review + review-triage** (OneRedOak/claude-code-workflows, 10.3k stars).
Paths: `code-review/pragmatic-code-review-subagent.md`, `guides/orchestration-layer/templates/review-triage.md`
Raw: https://raw.githubusercontent.com/OneRedOak/claude-code-workflows/main/code-review/pragmatic-code-review-subagent.md
Raw: https://raw.githubusercontent.com/OneRedOak/claude-code-workflows/main/guides/orchestration-layer/templates/review-triage.md
The reviewer is told the goal is net improvement of code health, not perfection, and must prefix optional polish with "Nit". Output has Critical, Improvement, Nit groups. The triage template is the more valuable file: source-dependent starting confidence (human high, bot low), three decisions (act, skip with a reply, skip silently), a manifest of every decision including skips, written before any fix is applied.
Rating B. The reviewer prompt itself still lists seven categories including "style" and is nitpick-prone; the triage manifest idea is good.

**7. five-axis-code-review** (alapha888/agent-skills-en via sickn33).
Path: `skills/five-axis-code-review/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/five-axis-code-review/SKILL.md
Short (5 KB) review with fixed comment format `[axis] file:line problem -> fix`, two tiers (Must fix: correctness and security; Should fix: does not block the merge, say so), rule that every comment must cite a concrete line, and "no data-free performance speculation". Style left to linters.
Rating B+. A good compact template for review output format.

**8. code-review-and-quality** (addyosmani/agent-skills, 119.8k stars; also mirrored).
Path: `skills/code-review-and-quality/SKILL.md`
Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/code-review-and-quality/SKILL.md
Five axes; the approval standard is "approve when the change improves overall code health even if imperfect". Adds design-smell checks (a conditional bolted onto an unrelated flow; "does this refactor reduce complexity or just relocate it?"). 22 KB, long.
Rating B. Good approval standard, but the axes list invites breadth; trim.

**9. gsd-code-reviewer and gsd-verifier** (gsd-build/get-shit-done, 64.2k stars).
Paths: `agents/gsd-code-reviewer.md`, `agents/gsd-verifier.md`
Raw: https://raw.githubusercontent.com/gsd-build/get-shit-done/main/agents/gsd-code-reviewer.md
Raw: https://raw.githubusercontent.com/gsd-build/get-shit-done/main/agents/gsd-verifier.md
The reviewer is explicitly adversarial ("assume every implementation contains defects", warned against downgrading BLOCKER to WARNING to seem less harsh) with two severities (BLOCKER, WARNING) and depth modes (quick, standard, deep). This is the opposite design to the calibrated reviewers above and is the style most likely to cause nitpick loops; keep as a counter-example for the reviewer. The verifier is much more useful: goal-backward verification ("task completion is not goal achievement"): what must be TRUE, what must EXIST, what must be WIRED, plus a data-flow trace level, a stub check, a deferred-items filter (a gap covered by a later phase is not reported), and a strict status decision tree (gaps_found, then human_needed, then passed). Gaps are emitted as YAML for the next planning step.
Rating: reviewer C (counter-example), verifier A-.

### 2.2 Fix briefs and handling review feedback

**10. gsd-code-fixer** (get-shit-done).
Path: `agents/gsd-code-fixer.md`
Raw: https://raw.githubusercontent.com/gsd-build/get-shit-done/main/agents/gsd-code-fixer.md
The reviewer's suggestion is treated as guidance, not a patch: read the cited line plus context, adapt, apply. Per-finding atomic commit, per-finding rollback with `git checkout --` on files touched, a three-tier verification (re-read, syntax check, tests) and skip with a reason when the code no longer matches the review. 32 KB, verbose.
Rating B. The per-finding independence, skip-with-reason and rollback ideas are good; the length is not.

**11. break-ai-fix-loops** (twoicewoo via sickn33).
Path: `skills/break-ai-fix-loops/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/break-ai-fix-loops/SKILL.md
A bounded repair protocol: at most three repair attempts per acceptance claim; each attempt must record a hypothesis, a prediction that would distinguish it from the previous hypothesis, the change, the check and a decision (ADVANCE, SHIFT_CAUSE, PROVEN, STOP). A failure fingerprint (command, input digest, exit code, failure class, stable excerpt) detects "same failure, different patch". Budget does not reset on restart. If the defect cannot be reproduced, stop and report INCONCLUSIVE.
Rating B+. The fingerprint script is more machinery than a fixer skill needs, but the three-attempt budget and the "different hypothesis each time" rule are directly reusable.

**12. fix-review** (Trail of Bits skill via sickn33).
Path: `skills/fix-review/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/fix-review/SKILL.md
Verify a fix addresses the finding at the root cause, covers the fixed scenario with a test, introduces no new defect, and search for the same root cause elsewhere. Evidence record bound to the exact head SHA; a test that cannot run is unverified, not passing.
Rating B-. Thin, but the "bind the review to a SHA and treat unrunnable checks as unverified" line is useful.

**13. ai-code-review-triage** (laulauraluo via sickn33).
Path: `skills/ai-code-review-triage/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/ai-code-review-triage/SKILL.md
Splits review into defect finding (independent reviewer), context checks, and a scoped sign-off. Separates confirmed defects, plausible risks, context gaps and optional preferences into different report sections; says a self-review is not independent and must be reported as "not run".
Rating B. Good report structure for the reviewer's output.

**14. doubt-driven-development** (addyosmani/agent-skills).
Path: `skills/doubt-driven-development/SKILL.md`
Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/doubt-driven-development/SKILL.md
A five-step bounded loop: claim, extract (artifact plus contract, strip the reasoning), doubt (fresh reviewer, adversarial prompt, do not pass the claim), reconcile, stop. Reconcile has a precedence order: contract misread, valid and actionable, valid trade-off (document it), noise. Stop on trivial findings or after three cycles, then escalate. Names "doubt theater" (two cycles with substantive findings and none actionable) as a red flag. Rationalization table. Advice that a reviewer prompt constrained to "issues that would make this fail under the contract" avoids nitpicks.
Rating A-. Compact reconcile taxonomy for the orchestrator; note the conflict with GSD's adversarial stance: here the adversarial prompt is scoped to the contract.

**15. delegation** (phuryn/product-engineering).
Path: `agent-teams/skills/delegation/SKILL.md`
Raw: https://raw.githubusercontent.com/phuryn/product-engineering/main/agent-teams/skills/delegation/SKILL.md
How to brief a subagent: the goal and the decision it feeds, the binding constraints and traps, the proof expected. Rules: brief the goal, not the steps; compress evidence, not context; the orchestrator keeps final verification and the judgement of whether a stage is done; if the brief would be as long as the diff, write the diff; long briefs go in a file; name ranges, not SHAs; ask the delegate to exercise every existing function the stage touches. Handoff template requests what was built, choices where the brief was silent, spec corrections, blockers, validation run.
Rating A. Directly relevant to the author-to-coder brief and the reviewer-to-fixer fix brief.

### 2.3 Specs, plans, tasks, milestones and acceptance criteria

**16. bmad-build plan-template and step-02-plan / step-03-implement** (BMAD-METHOD).
Paths: `skills/method/bmad-build/plan-template.md`, `step-02-plan.md`, `step-03-implement.md`
Raw: https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/plan-template.md
Raw: https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/step-03-implement.md
A single plan file with frontmatter state machine (draft, ready-for-dev, in-progress, in-review, built, done, blocked, dropped), a `<frozen-after-approval>` block that the human owns (Intent, Always/Never boundaries, I/O and edge-case matrix), then agent-owned Code Map, tasks, Given/When/Then acceptance criteria, append-only implementation notes and plan change log. Token target for the plan is 900 to 1,300 tokens (above 1,600 means context rot). The implement step: capture a baseline revision, run the plan's Verification commands (a failing command is unfinished work), do a "matrix test audit" (every matrix row must have a covering test that actually ran and passed; a skipped test counts as missing; never edit the expectation to match the code). Subagent dispatch carries only the plan path, nothing else.
Rating A. Best single model for the mission format: a frozen human-approved intent plus agent-owned sections, and a completion check tied to commands.

**17. planning-and-task-breakdown** (addyosmani/agent-skills).
Path: `skills/planning-and-task-breakdown/SKILL.md`
Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/planning-and-task-breakdown/SKILL.md
Read-only planning; dependency graph; vertical slices; a task template (description, acceptance criteria, verification commands, dependencies, files likely touched, size); XS to XL sizing where XL must be split; checkpoints every two or three tasks; high-risk tasks early; "writing 'and' in a task title means two tasks"; never overwrite an incomplete plan.
Rating A-.

**18. spec-driven-development** (addyosmani/agent-skills).
Path: `skills/spec-driven-development/SKILL.md`
Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/spec-driven-development/SKILL.md
Gated workflow specify, plan, tasks, implement with a human review at each gate; spec template with Objective, Commands, Boundaries, Success Criteria, Out of Scope (Deferred), Open Questions; a phase 0 scope check when one request bundles several capabilities; delta specs for follow-up changes.
Rating B+. Standard but well executed; the delta-spec and Deferred sections are good.

**19. spec-kit templates (spec, tasks, analyze, checklist, implement)** (github/spec-kit, 145.5k stars).
Paths: `templates/spec-template.md`, `templates/tasks-template.md`, `templates/commands/analyze.md`, `templates/commands/checklist.md`, `templates/commands/implement.md`
Raw: https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/analyze.md
Raw: https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/checklist.md
Raw: https://raw.githubusercontent.com/github/spec-kit/main/templates/spec-template.md
Raw: https://raw.githubusercontent.com/github/spec-kit/main/templates/tasks-template.md
Techniques: user stories with priority and an "Independent Test" each, so any one story is a viable increment; Given/When/Then scenarios; `[NEEDS CLARIFICATION]` markers instead of guessing; stable IDs (FR-001, SC-001, T001) so coverage is checkable; `analyze` is a read-only cross-artifact consistency pass (spec vs plan vs tasks) with four severities and a hard cap of 50 findings with an overflow summary (token economy); checklist as "unit tests for requirements" (checks the quality of the requirement text, not the code); implement refuses to continue past unchecked checklists without asking.
Rating A- for templates and analyze; the command files are padded with extension-hook boilerplate (roughly a third of each file), which is a token anti-pattern.

**20. spec-task-validator and spec-task-executor** (Pimzino/claude-code-spec-workflow, 3.9k stars; last commit 2025-09).
Paths: `src/markdown/agents/spec-task-validator.md`, `spec-task-executor.md`, `src/markdown/templates/tasks-template.md`
Raw: https://raw.githubusercontent.com/Pimzino/claude-code-spec-workflow/main/src/markdown/agents/spec-task-validator.md
Raw: https://raw.githubusercontent.com/Pimzino/claude-code-spec-workflow/main/src/markdown/agents/spec-task-executor.md
Task atomicity rules (1 to 3 files, 15 to 30 minutes, one testable outcome, exact paths, `_Requirements:_` and `_Leverage:_` references, no broad words like "system" or "complete" in titles) and a validator subagent that checks the task list against requirements and design coverage before the human sees it. The executor does exactly one task, marks it done with a CLI call, and stops.
Rating B. Useful atomicity checklist for an author-side self-check; the time-boxing is arbitrary and the executor is minimal. The executor's "stop after one task" is the opposite of what Minifactory needs from its coder inside a milestone.

**21. concise-planning** (sickn33, community).
Path: `skills/concise-planning/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/concise-planning/SKILL.md
Ask at most one or two questions, only if truly blocking; plan template with Approach, Scope In/Out, atomic verb-first actions, validation, at most three open questions.
Rating B-. Short and clear, little depth.

**22. derive-tests** (phuryn/product-engineering).
Path: `ai-shipping/skills/derive-tests/SKILL.md`
Raw: https://raw.githubusercontent.com/phuryn/product-engineering/main/ai-shipping/skills/derive-tests/SKILL.md
Derives a coverage map from documented intent: rule, expected behavior including the negative case, evidence source, test type, status (existing, proposed, none). Extract only rules whose violation crosses a consequential boundary; skip cosmetic behavior; mark coverage "existing" only when a repository test asserts it today; inventory existing assertions first.
Rating B+. Good for the author when writing the tests part of a milestone and for deciding what a milestone must test.

### 2.4 Autonomous implementation, TDD, self-verification, not stopping early

**23. ralph (prompt.md and skills/ralph/SKILL.md)** (snarktank/ralph, 22.2k stars).
Paths: `prompt.md`, `skills/ralph/SKILL.md`
Raw: https://raw.githubusercontent.com/snarktank/ralph/main/prompt.md
Raw: https://raw.githubusercontent.com/snarktank/ralph/main/skills/ralph/SKILL.md
The "fresh context per iteration" loop: pick the highest-priority story with `passes: false`, implement, run checks, commit, set `passes: true`, append learnings to a progress log with a "Codebase Patterns" section at the top, finish with a completion token only when all stories pass. Story-size rule: each story must fit in one context window; "if you cannot describe the change in 2-3 sentences, it is too big". Acceptance criteria must be verifiable ("Typecheck passes" is always the last one; UI stories add a browser check); vague criteria such as "works correctly" or "handles edge cases" are listed as bad. Completion is a machine-readable flag, not the agent's feeling.
Rating A-. The best answer to "the coder stops before the mission is done": an external, boolean done-state per milestone and a single stop condition. Its weakness: it commits only after checks pass, with no independent review.

**24. gsd-executor** (get-shit-done).
Path: `agents/gsd-executor.md`
Raw: https://raw.githubusercontent.com/gsd-build/get-shit-done/main/agents/gsd-executor.md
Deviation rules: auto-fix bugs, missing critical functionality and blockers caused by the current task without asking; stop and ask only for architectural change (new table, new service, switching framework). Scope boundary: only fix what the current task caused; log everything else to a deferred file and do not fix it. Fix attempt limit: three auto-fix attempts per task, then document and continue. Analysis-paralysis guard: five consecutive reads with no write means state why and act or report blocked. TDD: RED must fail (if it passes unexpectedly, stop and investigate), GREEN minimal, then refactor; verify RED/GREEN/REFACTOR commits in the git log. Self-check at the end: confirm created files and commits really exist before declaring done.
Rating A-. The deviation-rules block is the best compact "when may I stop and when must I not stop" policy I found. File is 36 KB, extract the rules only.

**25. gsd-plan-checker and gsd-planner (context budget)** (get-shit-done).
Paths: `agents/gsd-plan-checker.md`, `agents/gsd-planner.md`
Raw: https://raw.githubusercontent.com/gsd-build/get-shit-done/main/agents/gsd-plan-checker.md
Raw: https://raw.githubusercontent.com/gsd-build/get-shit-done/main/agents/gsd-planner.md
Plan checker is a read-only agent that validates plans before execution along about twelve dimensions (requirement coverage, task completeness, dependencies, key links planned, scope sanity, verification derivation, user-decision compliance, scope-reduction detection such as "v1" or "static for now" replacing a decided feature). Planner: plans complete within about 50 percent of context, two to three tasks per plan, with a quality-degradation curve by context fill. Related: `get-shit-done/workflows/plan-review-convergence.md` caps plan-review loops at three cycles with stall detection and escalation.
Rating B+ for the checker dimensions (use a short subset: coverage, completeness, scope sanity, decision compliance, scope reduction); the file is long, adversarial in stance, and carries heavy tool plumbing.

**26. incremental-implementation and test-driven-development** (addyosmani/agent-skills).
Paths: `skills/incremental-implementation/SKILL.md`, `skills/test-driven-development/SKILL.md`
Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/incremental-implementation/SKILL.md
Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/test-driven-development/SKILL.md
Implement, test, verify, commit per thin vertical slice; "stack discovery first" (use the repo's own focused-test and full-suite commands, never assume `npm test`); the Prove-It pattern for bugs (failing test first); test state not interactions; prefer real implementations over mocks; rationalization tables ("I'll add tests later") and red-flag lists at the end of each skill; each skill ends with a Verification checklist.
Rating B+. Solid and standard; the rationalization table plus verification checklist is a reusable skill structure.

**27. closed-loop-delivery** (community via sickn33).
Path: `skills/closed-loop-delivery/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/closed-loop-delivery/SKILL.md
"Deliver against the definition of done, not against diff size"; a task is incomplete until acceptance criteria are verified in evidence; output contract on completion (criteria checklist with pass/fail, commands run, runtime evidence); stop only for a verified external blocker, and the escalation report states what passed, what failed, the evidence, and the smallest decision needed. Polls review comments in batched windows instead of rapid polling (token economy).
Rating B. Good completion contract; explicitly says two failed iterations alone are not a reason to stop.

**28. dos-verify-done-claims** (anthony-chaudhary/dos-kernel via sickn33).
Path: `skills/dos-verify-done-claims/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/dos-verify-done-claims/SKILL.md
Principle: a "done" claim is a claim, not a fact; verify the claimed effect from git ancestry and the commit's diff, not from the agent's narration (a commit titled `fix:` that only touches a README, or "tests pass" with deleted assertions). The tool itself requires installing an external PyPI CLI; do not depend on it, but the idea is portable as a reviewer checklist item (commit message vs diff, deleted or weakened assertions).
Rating B-.

**29. goal-loop** (davidondrej/skills via sickn33).
Path: `skills/goal-loop/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/goal-loop/SKILL.md
A five-part contract for long-running autonomous work: objective, constraints (what must not change), validation command, stop condition ("when X passes, or when further changes need human or product input"), documentation instruction. Only use when there is a verifiable stop condition and the repo has a working build and tests.
Rating B. A compact checklist for what a mission's top block must contain.

**30. conductor implement and workflow-patterns** (wshobson/agents, 41.9k stars).
Paths: `plugins/conductor/commands/implement.md`, `plugins/conductor/agents/conductor-validator.md`
Raw: https://raw.githubusercontent.com/wshobson/agents/main/plugins/conductor/commands/implement.md
TDD loop per task with `[ ]`, `[~]`, `[x]` markers in plan.md, at most one task in progress, commit per task, phase verification, then it blocks waiting for explicit user approval before the next phase and halts on any tool failure with a menu. This is a counter-example for the autonomy goal: halting and menus at every failure are what makes agents stop early.
Rating C+ (counter-example), but the status marker discipline is neat.

### 2.5 Review coordination, context and token economy

**31. multi-reviewer-patterns** (wshobson/agents).
Path: `plugins/agent-teams/skills/multi-reviewer-patterns/SKILL.md`
Raw: https://raw.githubusercontent.com/wshobson/agents/main/plugins/agent-teams/skills/multi-reviewer-patterns/SKILL.md
Dimension allocation (security, performance, architecture, testing, accessibility, chosen by change type), dedup rules (same file:line with the same issue merges, different issues stay separate), and a severity table of impact times likelihood. Calibration rules lean toward inflation ("missing tests for critical paths: at least Medium", "conflicting severity: use the higher").
Rating B-. Useful dedup process; the calibration rules would raise the nitpick rate compared with item 1 or 2.

**32. context-engineering** (addyosmani/agent-skills).
Path: `skills/context-engineering/SKILL.md`
Raw: https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/context-engineering/SKILL.md
Context hierarchy (rules file, spec section, relevant source files, error output, conversation); load only the spec section that applies; pre-task loading (read the file, its tests, one example of the pattern); trust levels for loaded content, with instruction-like text in data treated as data.
Rating B. Short list of habits, good for the coder skill's "what to read first" section.

**33. handover** (phuryn/product-engineering).
Path: `agent-harness/skills/handover/SKILL.md`
Raw: https://raw.githubusercontent.com/phuryn/product-engineering/main/agent-harness/skills/handover/SKILL.md
Handover note for a fresh session: reconcile with the disk first (git status, background jobs), then objective, where it stands, evidence actually obtained (command, exit code), left to do, open decisions with recommendation, where things are, one concrete next action. "An inherited report is a claim."
Rating A-. Fits the coder's report.md and a mid-mission session reset.

**34. context-optimization** (sickn33, community).
Path: `skills/context-optimization/SKILL.md`
Raw: https://raw.githubusercontent.com/sickn33/antigravity-awesome-skills/main/skills/context-optimization/SKILL.md
Generic compaction, observation masking (replace verbose tool output with a reference), partitioning across isolated contexts.
Rating C+. Correct but abstract; no concrete numbers, and aimed at agent builders.

**35. phuryn product-engineering AGENTS.md (skill authoring rules)**
Path: `AGENTS.md`
Raw: https://raw.githubusercontent.com/phuryn/product-engineering/main/AGENTS.md
Not a skill, but the strongest set of rules for writing skills found in any repo: every rule opens with a one-sentence bold statement that stands alone when quoted; descriptions start with the trigger and are capped at 300 characters (measured cost: 5,576 characters of descriptions cost 2,423 tokens per turn); a skill grows only by a cut or an owner's raise (size caps enforced by a validator); every skill has a "How you can tell it worked" section; rules that came from incidents keep their receipts in a separate file; a rule a script can enforce gets a script; a rewrite for compression was A/B tested on 15 tasks and still lost meaning that only a review round found.
Rating A. Directly applicable to the Minifactory skill set's own maintenance and token budget.

**36. code-reviewer subagent** (VoltAgent/awesome-claude-code-subagents).
Path: `categories/04-quality-security/code-reviewer.md`
Raw: https://raw.githubusercontent.com/VoltAgent/awesome-claude-code-subagents/main/categories/04-quality-security/code-reviewer.md
A long list of review categories (quality, security, performance, patterns, tests, docs, dependencies, tech debt, language specifics), fixed thresholds such as coverage over 80 percent and complexity under 10, and a JSON "context manager" protocol that does not exist outside the repo. No severity guidance, no triage, no stopping rule.
Rating C. The type of prompt that produces nitpicks and token-heavy reviews; useful only as a counter-example.

**37. PatrickJS/awesome-cursorrules (sampled)**: per-framework style rules; nothing on process. Rating C, no reuse.

## 3. Top 15 files a skill author should read

1. https://raw.githubusercontent.com/phuryn/product-engineering/main/ai-shipping/skills/independent-review/SKILL.md (Triage and Stopping rule sections)
2. https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-code-review/step-03-triage.md
3. https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-code-review/step-04-route.md
4. https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/plan-template.md
5. https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/step-03-implement.md
6. https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/skills/method/bmad-build/review-prompts/verification-gap.md
7. https://raw.githubusercontent.com/VoltAgent/awesome-claude-code-subagents/main/categories/04-quality-security/surgeon-reviewer.md
8. https://raw.githubusercontent.com/phuryn/product-engineering/main/agent-teams/skills/delegation/SKILL.md
9. https://raw.githubusercontent.com/gsd-build/get-shit-done/main/agents/gsd-executor.md (deviation rules, scope boundary, attempt limit, self-check)
10. https://raw.githubusercontent.com/gsd-build/get-shit-done/main/agents/gsd-verifier.md (goal-backward verification, status decision tree)
11. https://raw.githubusercontent.com/snarktank/ralph/main/skills/ralph/SKILL.md (story size and verifiable acceptance criteria)
12. https://raw.githubusercontent.com/snarktank/ralph/main/prompt.md (done flag, progress log, one story per iteration)
13. https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/doubt-driven-development/SKILL.md (reconcile taxonomy, bounded loop)
14. https://raw.githubusercontent.com/addyosmani/agent-skills/main/skills/planning-and-task-breakdown/SKILL.md
15. https://raw.githubusercontent.com/phuryn/product-engineering/main/AGENTS.md (rules for authoring and budgeting skills)

Next in line: github/spec-kit `templates/commands/analyze.md`, sickn33 `break-ai-fix-loops`, `five-axis-code-review`, `handover`, `gsd-code-fixer`, `OneRedOak review-triage.md`.

## 4. Patterns seen repeatedly

- **Fresh reviewer, separate from the builder.** Nearly every serious review skill (independent-review, doubt-driven, ai-code-review-triage, BMAD lenses) insists on a context that never saw the build, and says a self-review does not count.
- **Reviewer output is a claim; the orchestrator triages.** independent-review, BMAD, review-triage, doubt-driven all discard or re-check the reviewer's own severity before anything is fixed.
- **Three-level severity with a plain definition, outcome-based.** High means data loss, security, silently wrong result; low means cosmetic. Reviewers that rate by code category (style, naming) produce inflation.
- **A bounded loop with a hard cap.** Three attempts or three cycles appears in break-ai-fix-loops, gsd-executor, doubt-driven, plan-review-convergence, with escalation after the cap.
- **Verifiable acceptance criteria and a machine-checkable done state.** ralph (`passes` flag, typecheck always last), BMAD (Verification commands in the plan), closed-loop-delivery (criteria checklist with evidence), goal-loop (validation command and stop condition).
- **Small units sized to the context.** ralph (one context window, "two or three sentences"), gsd-planner (about 50 percent context, two to three tasks), Pimzino (one to three files), addy (XL must be split), BMAD (plan of 900 to 1,300 tokens).
- **Tests first, RED must fail.** gsd-executor, conductor, addy TDD, with a stop if a new test passes before the implementation exists.
- **Scope fence with a deferred list.** gsd-executor and BMAD route what the current change did not cause to a deferred file instead of fixing it.
- **Rationalization tables and red-flag lists at the end of a skill.** addy and phuryn skills; they target typical agent excuses.
- **Boilerplate bloat in catalogs.** Many mirrored skills carry a generic "Limitations" footer and long preambles; spec-kit command files carry extension-hook text. This is the token-economy anti-pattern to avoid.

## 5. Rare but good ideas

- **Read the author's claims last** (BMAD edge-case hunter): the reviewer traces paths first and only then falsifies the plan's stated claims, so the plan cannot steer it.
- **Frozen-after-approval block** (BMAD plan): the human-approved intent is read-only for the coder; deviations go to an append-only change log.
- **Matrix test audit** (BMAD): every row of the I/O and edge-case matrix must have a covering test that actually ran; a skipped test counts as missing; never edit an expectation to match code.
- **Verification-gap lens** (BMAD): findings may only be "add or change this test" and must name the regression it would catch.
- **Carried verdicts** (BMAD triage log): a repeated finding keeps its earlier verdict, which stops re-litigation across rounds.
- **"A fix that did not need to happen is itself a defect"** (independent-review): run the regression test before the fix; if it already passes, revert.
- **Stopping rule by introduced severity**, with lows going to an owner list instead of a loop (independent-review).
- **Redesign once or cut, no third design** when one mechanism draws findings two rounds running (independent-review).
- **Reviewer brief without steering**: no earlier findings, no suspected files, no request for approval (independent-review).
- **Forbidden-findings list plus self-disproof** (surgeon-reviewer): the reviewer must try to disprove each suspicion before reporting and is told its own failure modes by name.
- **Analysis-paralysis guard** (gsd-executor): five reads in a row with no write forces an explanation and action.
- **Self-check of claimed artifacts** (gsd-executor): confirm that created files and commits exist before the summary says so.
- **Deferred-gap filter** (gsd-verifier): a gap that a later phase already covers is not reported as failed.
- **Scope-reduction detection** (gsd-plan-checker): flag plans that quietly downgrade a decided feature to "v1" or "static for now". A direct fit for an author-output check against decisions.
- **Read-only cross-artifact analyze with a cap of 50 findings** (spec-kit): capped output as a token control.
- **Checklist as unit tests for requirements** (spec-kit): validate the wording of the spec, not the code.
- **Skill authoring budget** (phuryn AGENTS.md): descriptions that start with the trigger and have a character cap, measured token cost per turn, size caps that only an owner can raise, and a validator script enforcing them.
- **Done-claim verification against git** (dos-verify-done-claims): compare a commit's claimed effect with its actual diff, to catch deleted or weakened assertions.

## 6. Notes for the Minifactory design

- Pain point "coder stops early": the strongest levers seen are an external boolean done-state per milestone (ralph), a plan-level Verification command list where any failure means unfinished work (BMAD), an explicit list of what does and does not justify stopping (gsd-executor deviation rules, closed-loop-delivery), and a self-check of claimed artifacts. Counter-examples that cause early stops: approval gates after each phase and halt-with-menu on any failure (conductor), one-task-then-stop executors (Pimzino).
- Pain point "reviewer nitpicks and expensive fix loops": adopt outcome-based severities, a forbidden list, self-disproof, orchestrator-side triage with the "what goes wrong for whom, how often" question, a stopping rule that excludes Lows, carried verdicts, and a fix brief that contains only verified patch items. Avoid the adversarial "assume every file has bugs" stance of gsd-code-reviewer unless it is paired with that triage.
- Pain point "token cost": plan length targets (BMAD 900 to 1,300 tokens), subagent dispatch by path only, findings caps with overflow summary (spec-kit), description caps (phuryn), no boilerplate footers, and keep reviewer briefs to five fixed parts.
- Items worth a second look by other tracks: phuryn/product-engineering `receipts.md` files beside skills (rules with their origin stories) and `tools/validate.py` (automated skill linting); BMAD `skills/core-tools/bmad-review` lens files.
