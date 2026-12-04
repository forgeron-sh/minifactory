# How CodeRabbit, Greptile and Graphite keep AI review comments useful

Research date: 2026-12-04. Sources were read through WebFetch/WebSearch. All numbers are vendor self-reported unless they sit under "Independent" headings. "Unverified" means I saw the claim only in a search snippet or a secondary page, not in the primary source.

Legend: [V] vendor self-reported, [I] independent (academic or third party with no product in the race), [C] competitor-reported (a vendor measuring rivals).

---

## 1. CodeRabbit

### 1.1 Pipeline and architecture

- Each review runs in a sandbox with the full repository cloned, not only the diff. Webhook, queue (Cloud Tasks), then a Cloud Run execution service; one review typically takes 10 to 20 minutes. Steps: clone, install dependencies, run 20+ linters and security scanners, then the agent writes and runs shell and Python scripts (cat, grep, ast-grep) to navigate the code, and can run curl against Jira, Linear, Slack. Sandboxing: microVM plus Jailkit plus cgroups, minimal IAM. (Google Cloud blog, 2025-04-22: https://cloud.google.com/blog/products/ai-machine-learning/how-coderabbit-built-its-ai-code-review-agent-with-google-cloud-run)
- Current docs list 50+ static analyzers, linters and SAST tools, "agentic exploration", a "living memory" fed by feedback, PRs, issues and guidelines, and parallel specialised agents: Review, Verification, Chat, Pre-Merge Checks, Finishing Touches. The docs do not describe stage order, models, filtering or dedupe. (https://docs.coderabbit.ai/overview/architecture.md)
- Context sources named by CodeRabbit (blog, 2025-07-16): PR title, description, commit range, incremental diff since last review; path filtering to drop generated files and dependencies; a code graph of definitions and references; a vector store of past review feedback and preferences; linked issues for intent; coding standards, including guideline files imported from coding agents. Prompts and models are chosen by file complexity. Claimed average ratio of code to context in prompts: about 1:1. A final "context selection" pass prunes the assembled context before the review model sees it. (https://www.coderabbit.ai/blog/the-art-and-science-of-context-engineering)
- Codegraph mines commit history for files that change together, and a semantic index holds embeddings of functions, tests and prior PRs, used to find parallel implementations and past fixes. Comments on code outside the diff are listed in the summary. (CodeRabbit on DEV, 2025-09-14: https://dev.to/coderabbitai/how-coderabbit-delivers-accurate-ai-code-reviews-on-massive-codebases-46eo)
- Verification: a verification agent checks each candidate comment for accuracy, relevance and usefulness before posting, and generates verification scripts in the sandbox to collect evidence; low-value feedback is dropped. Linter output is also passed through the verification agent "to cut down on the noise". CodeRabbit credits this step for its precision. (Same DEV post; search snippets of https://coderabbit.ai/blog/how-coderabbits-agentic-code-validation-helps-with-code-reviews , the full text of that page was not retrievable, so the exact wording is partly unverified.)
- CodeRabbit's own model evaluation (2026-07-24) states that posted comments are "post-pipeline outputs" that have gone through verification, deduplication and "assertive filtering". So the production pipeline has at least: generate, verify, dedupe, severity/profile filter. (https://coderabbit.ai/blog/opus-5-model-review)
- Does it run tests? The review itself runs linters and generated scripts, not the project's tests. Custom pre-merge checks explicitly cannot run tests or execute repository code (https://docs.coderabbit.ai/pr-reviews/custom-checks). Running the application is a separate product, CodeRabbit Verify, which runs the app in a sandbox (https://coderabbit.ai/blog/introducing-coderabbit-verify , seen in search snippet only).

### 1.2 Noise control

- Review profiles (`reviews.profile`): `quiet`, `chill` (default), `assertive`. Per the docs, quiet posts inline only critical and major findings "worth the effort to fix" and folds the rest into collapsed sections of the summary; chill posts critical, major and minor inline, and above 20 inline findings it can move lower-priority ones to collapsed sections (not a hard cap); assertive posts every severity including trivial and informational. Severity scale named: critical, major, minor, trivial, informational. (https://docs.coderabbit.ai/pr-reviews/review-style.md)
- Quiet mode keeps the review identical and changes only what is published inline; the summary states that quiet is on so people do not think the bot missed things. (Blog: https://www.coderabbit.ai/blog/what-happens-to-explainability-after-trust-is-earned , wording seen in search snippets; release note: https://releases.sh/release/rel_pn02z3lyCbd8MZ3df-M_J-quiet-review-profile-keeps-pr-inline-comments-to-critical-issues-only)
- The profile also changes tool strictness: only assertive selects the stricter fallback linter rule sets; under chill and quiet, security tools still run at high-severity/high-confidence levels (Opengrep error-level high-confidence rules, Trivy CRITICAL/HIGH, OSV high/critical, Checkov MEDIUM+, Ruff bandit rules). (https://docs.coderabbit.ai/pr-reviews/review-style.md)
- Official "reduce noise" guide, in order: lower the profile to quiet; exclude files with `path_filters`; add a catch-all `path_instructions` entry on `**/*` that limits comments to bugs, security and data loss; turn off built-in tools that duplicate your own linters; review fewer pushes (`auto_pause_after_reviewed_commits`, default 5; disable `auto_incremental_review`; `@coderabbitai pause`); trim summary sections; then compare inline comment counts on recent PRs and raise the profile one step if useful comments vanish. It notes `tone_instructions` changes wording, not volume. (https://docs.coderabbit.ai/configuration/guides/reduce-noise.md)
- Learnings: preferences captured from chat replies on PRs, stored per organisation, applied to later reviews; scope `local`/`global`/`auto`; optional admin approval gate (`approval_delay`, pending approvals tab); editable and deletable in a dashboard. CodeRabbit's example is a learning that stops a repeated false positive about Prisma migrations. (https://docs.coderabbit.ai/knowledge-base/learnings.md via search; https://docs.coderabbit.ai/reference/configuration ; DEV post above)
- Dashboard reports how often learnings, path instructions and MCP context were applied to PRs (search snippet of the docs dashboard page, unverified in full).

### 1.3 Measured numbers

Vendor [V]:
- Opus 5 evaluation (2026-07-24): about 100 "error patterns" from verified issues in real open-source PRs, three runs per configuration. Production baseline: 61.1% of known issues caught, 35.2% actionable precision, 32.8% full-stream precision, 23 nitpicks. Opus 5 x-high: 55.2% caught, 39.3% actionable precision, 28.6% full-stream precision, 92 nitpicks. Precision here means share of comments that hit a target issue; the post does not say who judged. The post warns that comparisons across its reports used different issue counts, judges, prompts and pipeline versions. (https://coderabbit.ai/blog/opus-5-model-review)
- Same post, as quoted in search snippets: a GPT model caught 69.7% of known issues but "only 31.6% of its comments were worth keeping". (Snippet only, unverified in full text.)
- Martian Code Review Bench: CodeRabbit claims top F1 at 51.2% on January to February 2026 data, attributed to high recall (https://www.coderabbit.ai/blog/coderabbit-tops-martian-code-review-benchmark ; the fetched page returned the blog index, so this figure is from a search snippet, unverified).
- "50% faster merges and 50% fewer bugs" (Google Cloud blog above). No methodology.

Competitor [C]:
- Greptile benchmark, July 2025: 50 real bugs from 50 PRs in 5 OSS repos, default settings; a catch requires a line-level comment that names the faulty code and its impact; false positives not scored. CodeRabbit 22/50 (44%). (https://www.greptile.com/benchmarks.md)
- Greptile-published Martian snapshot ("last month", as of 2026-12-01): CodeRabbit F1 60.8%, precision 66.8%, recall 55.8%. (https://www.greptile.com/content-library/greptile-martian-code-review-benchmark)

Independent [I]:
- Lin, Liang, Tantithamthavorn, Thongtanunam, "Is Agentic Code Review Helpful? Mining Developers' Feedback to CodeRabbit Reviews in the Wild" (arXiv 2607.03316, v2 2026-07-23). 31,073 CodeRabbit review/feedback pairs, 10,191 PRs, 239 public GitHub repos. Accepted 36.4%, triggered discussion 7.3%, rejected 56.3%. Of rejections: invalid suggestion 58.0% (false positive 43.3%, out of scope 10.0%, redundant 4.7%), misalignment with practices 42.0% (intended design trade-off 23.7%, developer preference 18.3%). Functional and evolvability comments accepted at nearly the same rate (36.5% vs 35.8%). Acceptance rose about 0.5 points per month over the study period. A lightweight classifier predicted rejection at up to 76% F1. Method: 297 reviews coded by hand, the rest labelled by GPT-5.1 (Cohen's kappa 0.74 against humans). Only reviews with an explicit developer reply were included, so silent fixes and silent ignores are both missing. The paper does not record each repo's CodeRabbit profile. (https://arxiv.org/abs/2607.03316 ; https://arxiv.org/html/2607.03316v2)
  - Derived, my arithmetic: false positives are about 24% of all replied-to comments (0.563 x 0.433).

### 1.4 What failed or was abandoned (own words)

- Opus 5 evaluation: higher actionable precision came with lower coverage and four times the nitpicks, so CodeRabbit did not adopt it as the sole reviewer; it recommends pairing a precision-oriented reviewer with a recall-oriented one. Weak on logic errors, race conditions, API misuse. (https://coderabbit.ai/blog/opus-5-model-review)
- Fable 5 post: keep the current baseline as default until Fable 5 improves on precision and comment volume (https://coderabbit.ai/blog/fable-5-model-review , snippet only).
- I found no CodeRabbit post describing an abandoned noise technique (no equivalent of Greptile's "what failed" list). Unverified gap.

### 1.5 Configuration surface

- `.coderabbit.yaml` (V2; V3 schema in limited preview with `.coderabbit/instructions/` documents): `reviews.profile`, `path_filters` (globs, `!` excludes), `path_instructions` (per glob, up to 20,000 characters each), `tools.<name>.enabled` per linter, `auto_review` triggers (drafts, labels, base branches, ignored users, title keywords), summary/walkthrough toggles, `knowledge_base.learnings.scope`, `knowledge_base.code_guidelines` with `filePatterns` (guideline files, also from other org repos). (https://docs.coderabbit.ai/reference/configuration)
- Pre-merge checks: built-in title, description, issue assessment (`mode`: off/warning/error) plus `custom_checks` written in natural language, or as Markdown files in `.coderabbit/pre-merge-checks/` with YAML front matter, body up to 10,000 characters. A check gathers evidence in a read-only sandbox and returns Passed, Failed or Inconclusive with reasoning; Inconclusive when evidence is missing. Results go to a GitHub Check Run or the walkthrough. Cannot run tests or code, cannot post inline comments. (https://docs.coderabbit.ai/pr-reviews/custom-checks ; https://docs.coderabbit.ai/reference/configuration)

---

## 2. Greptile

### 2.1 Pipeline and architecture, by version

- v2 (through 2025): fixed pipeline, diff and metadata, then codebase context, then external context, then comments. Dropped because fixed steps could not follow what search uncovered (for example a call into a third file it had not been routed to). (v3 post, 2025-11-26: https://www.greptile.com/blog/greptile-v3-agentic-code-review)
- v3 (2025-11-26): an agent loop with tools for codebase search, learned rules and (by example) git history, running many inference and tool iterations to follow multi-hop call chains. About 3x more context tokens than v2. No explicit filter pass is described: the agent is pushed to challenge its own hypotheses, which raises its confidence bar and removes low-confidence comments. (Same URL.) Built on the Claude Agent SDK; custom tools for context retrieval, semantic function search, git history (trace a commit to its PR); a memory sub-agent pulls coding standards, learned conventions, docs, CLAUDE.md and Cursor rules; hooks guarantee every file in the PR is examined; about 90% prompt cache hit rate. (Anthropic case study, undated, 2026: https://claude.com/customers/greptile)
- v4 (2026-03-05): described only as better at tricky bugs with fewer false positives; no mechanism given. (https://www.greptile.com/blog/greptile-v4)
- v5 (2026-08-05): rebuilt around "agents perform better when their task is narrowly scoped": a swarm of parallel agents, each exploring one hypothesis about a possible bug. (https://www.greptile.com/blog/greptile-v5)
- TREX (2026-06-15/17): code execution. The main reviewer acts as orchestrator, picks behaviours worth testing, and spawns one TREX sub-agent per issue in parallel, each in a fresh disposable sandbox (base images, per-repo snapshots, rotated credentials). Each finding carries artifacts: logs, screenshots, API traces, scripts, video. A bug found by execution becomes a PR comment; a feature that runs and works goes in the summary as evidence. Claimed about 20% more bugs caught than review alone (own evals). (https://www.greptile.com/blog/trex ; https://greptile.com/blog/trex-code-execution) The post does not say whether execution is used to drop a static finding.
- "How to build a code review agent" (2026-10-09, from an AIE NYC talk): production setup adds a repo wiki maintained by crawler agents, recorded reverts and incidents, an MCP gateway to Jira/Linear/docs, a cheap model that pre-filters which files the frontier model reads, and model routing so the reviewer comes from a different model family than the author (claimed about 10% higher bug catch rate). (https://www.greptile.com/blog/how-to-build-a-code-review-agent)

### 2.2 Noise control

- Embedding filter (2024-12-18): per team, embed past comments in a vector store labelled by outcome (addressed/upvoted vs downvoted). A new comment is blocked if it is similar, above a threshold, to at least 3 distinct downvoted comments; passes if similar to 3 upvoted ones; passes if neither or both. The numeric similarity threshold is not published. (https://www.greptile.com/blog/make-llms-shut-up)
- Current docs ("nitpicks" and "memory and learning"): Greptile compares the first and last commit of each PR to see which comments were addressed; comment types repeatedly ignored (a flowchart says 3+ times) are suppressed unless critical; security, memory leaks, infinite loops, null dereferences and missing input validation are never suppressed; style, import order, naming and non-critical docs are suppressible. Thumbs up/down and replies also train it; docs say allow 2 to 3 weeks. Rules are also inferred from human reviewers' recurring comments, and docs advise checking auto-created rules. The page does not say whether the 2024 embedding filter is still the mechanism. (https://www.greptile.com/docs/how-greptile-works/nitpicks.md ; https://www.greptile.com/docs/how-greptile-works/memory-and-learning.md ; https://www.greptile.com/docs/code-review-bot/best-practices via search)
  - The docs also show "80% reduction in ignored comments" and "3x higher suggestion adoption" with no method: treat as marketing.
- Team-facing levers: `strictness` 1 to 3 (1 everything, 2 default, 3 critical only), `commentTypes` (logic, syntax, style; listing replaces defaults), `ignorePatterns`, `autoReview` triggers (open/push/rebase or manual only), author and branch exclusions; per-directory overrides in monorepos. No documented cap on comment count. (https://www.greptile.com/docs/code-review/controlling-nitpickiness.md)
- Design-level: v3 self-challenge of hypotheses; v5 narrow per-hypothesis agents; TREX evidence artifacts; prompt the agent to look for specific bug classes and avoid nitpicks as "cheapest first step", but reduce false positives mainly through codebase context. (Posts above.)
- Positioning: reviewer independent from the coding agent ("an agent that wrote code should not approve it"); a Claude Code plugin loops the coding agent over review comments until none remain. (2026-01-24: https://www.greptile.com/blog/ai-code-review-bubble)

### 2.3 Measured numbers

Vendor [V]:
- 2024-12-18: audit of existing comments, about 19% good, 2% incorrect, 79% nits (true but unwanted). Quality metric: share of comments the author addressed in later commits. Embedding filter: address rate for existing users rose from about 19% to over 55% within two weeks. Confirmed on the primary page. (https://www.greptile.com/blog/make-llms-shut-up) Note: 19% is used both as the "good" share and the baseline address rate.
- v3 vs v2 (2025-11-26): upvote/downvote ratio 1.44 to 5.13; upvotes per 10K comments 109 to 183; action rate (comments acted on) 34.75% to 59.24%. Definitions of the ratio and upvote metrics not given. (https://www.greptile.com/blog/greptile-v3-agentic-code-review)
- v4 vs v3 (2026-03-05), A/B test about one month, "hundreds of thousands of PRs": addressed comments per PR 0.92 to 1.60; % comments addressed 30% to 43%; positive replies per PR 0.31 to 0.52; upvotes per PR 0.05 to 0.08. "Addressed" is judged by an LLM. No per-arm sizes or significance. (https://www.greptile.com/blog/greptile-v4)
- v5 vs v4 (2026-08-05), A/B about one month, over a million PRs: % comments addressed 52% to 66%; positive replies per PR 0.266 to 0.342; median review time 5:04 to 2:25. (https://www.greptile.com/blog/greptile-v5)
  - Inconsistency: v4 is 43% addressed in its own launch post but 52% as the v5 baseline, and v3's "action rate" 59.24% exceeds v4's 43%. The metrics are evidently not the same definition or window across posts; do not chain them into a trend.
- TREX: about 20% more bugs caught than review alone, own evals, no dataset size published. (https://www.greptile.com/blog/trex)
- July 2025 own benchmark: Greptile 41/50 (82%), Bugbot 58%, Copilot 52%, CodeRabbit 44%, Graphite 6%. Noise "measured" but not reported. (https://www.greptile.com/benchmarks.md) This is also [C] for the rivals.
- Martian Code Review Bench as reported by Greptile: 2026-07-30 snapshot, F1 60.8%, precision 76.2%, recall 50.6% (search snippet); 2026-12-01 "last month" view, F1 65.1%, precision 84.3%, recall 53.0%. (https://www.greptile.com/content-library/greptile-martian-code-review-benchmark) I could not open the Martian leaderboard itself; unverified against the source.

Independent [I]:
- Martian Code Review Bench (launched about late February 2026) is described as open-source, with an offline set of 50 curated PRs with human-verified issues, and an online set tracking which bot comments developers fix across 200,000+ public PRs. Online precision = share of bot suggestions matching later developer changes; recall = share of later developer fixes the bot had flagged. (Kilo, a competing vendor, 2026-03-05: https://blog.kilo.ai/p/martians-independent-benchmark-tested ; Greptile page above.) Critics note these are proxies (acted-on is not ground truth; no denominator of all bugs) (search snippet citing https://thenewstack.io/github-reviewbench-code-review/ , unverified in full). A New Stack snapshot had Cubic first at 64.9% F1, ahead of Greptile and CodeRabbit (same source, snippet). Rankings move between snapshots.

### 2.4 What failed or was abandoned (own words, paraphrased)

From "How to make LLMs shut up" (https://www.greptile.com/blog/make-llms-shut-up):
- Prompting to be less nitpicky: could not cut nits without also cutting critical comments.
- Few-shot examples of good and bad comments: made things worse; the model copied surface features.
- LLM-as-judge severity score 1 to 10, drop below 7: scores were close to random, and the extra call added latency.
- Fine-tuning: rejected for cost, speed and loss of model portability.
From later posts:
- v2's fixed linear pipeline, replaced by an agent loop (v3).
- TREX: a standalone test-writing agent produced irrelevant tests, noise and missed edge cases; separate agents re-explored the same code; one merged agent overloaded its context; an early version claimed to have tested things it had not, which led to mandatory artifacts. (https://greptile.com/blog/trex-code-execution)
- Basic DIY agent: missed bugs invisibly, lacked cross-repo understanding, $3 to $20 per run, nitpicky, and surfaced new bugs on each re-run instead of all at once (no fix described). (https://www.greptile.com/blog/how-to-build-a-code-review-agent)
- Greptile itself argues benchmark scores are "ephemeral and subjective" and recommends trials. (https://www.greptile.com/blog/ai-code-review-bubble)

### 2.5 Configuration surface

- `.greptile/config.json` (root or any subdirectory, recommended) or `greptile.json`; dashboard settings at org and team level with inheritance. Keys: `strictness`, `commentTypes`, `ignorePatterns`, `autoReview`, plus custom rules and context files (scoped rules since May 2025). Learned rules from reactions and team comments, visible for review. (https://www.greptile.com/docs/code-review/controlling-nitpickiness.md ; https://www.greptile.com/docs/code-review/greptile-config-reference ; blog index entry "Greptile's Biggest Update Yet", 2025-05-30, long-term memory and scoped rules: https://www.greptile.com/blog?format=markdown) The docs disagree on precedence when both config files exist (search snippet).

---

## 3. Graphite (Graphite Reviewer, then Diamond, then Graphite Agent)

Timeline: Graphite Reviewer launched October 2024; renamed Diamond March 2025 (https://devclass.com/2025/03/19/graphite-debuts-diamond-ai-code-reviewer-insists-ai-will-never-replace-human-code-review/); Diamond merged with Graphite Chat into "Graphite Agent" around 2025-10-07/08 (search snippets of https://graphite.com/blog/introducing-graphite-agent-and-pricing , which returned 404 to me); Cursor announced the acquisition of Graphite on 2025-12-19, Graphite to keep running as a standalone product (https://techcrunch.com/2025/12/19/cursor-continues-acquisition-spree-with-graphite-deal ; https://cursor.com/blog/graphite). Many graphite.com blog URLs returned 404 to my fetcher, so several Graphite points rest on snippets and are marked.

### 3.1 Pipeline and architecture

- Analysis is split into discrete narrow steps, each handled by Claude; validation layers using voting, chain-of-reasoning and self-critique filter comments before they reach developers; scope deliberately limited to objective bugs, not subjective style. Targets: parameter-order errors, copy-paste mistakes, security, logic inconsistencies, best-practice violations. One-click fixes. Early 2023 experiments failed because models hallucinated problems; Claude 3.5 Sonnet was the turning point. (Anthropic case study, undated: https://claude.com/customers/graphite)
- Context: codebase-aware, RAG over the full repository, history, style guides, explicit rules. (https://graphite.com/guides/ai-code-review-false-positives ; Reimers talk below) No public detail on tools run, linters, or code execution; I found no evidence Graphite executes code or tests in review. Unverified gap.
- Comment categories in docs: logic bugs, edge cases, security, performance, accidentally committed code (debug statements, test data, commented-out code). PRs over 200,000 characters are not reviewed. (https://graphite.com/docs/ai-review-comments.md)
- Experimental pipelines: some comments come from experimental pipelines; feedback on them (thumbs, a popup asking why on downvote) is reviewed by the team. (https://graphite.com/docs/diamond-experimental-comments)

### 3.2 Noise control

- Product principle from the talk "AI-powered entomology: lessons from millions of AI code reviews" (Tomas Reimers, AI Engineer World's Fair 2025): they categorised 10,000 human and bot review comments (bugs, accidentally committed code, performance, security, doc mismatches, style). Models readily produce "best practice" advice (add tests, extract a function) that developers often do not want, and cannot recover tribal knowledge. Fix: prompt the reviewer to produce only comments that are both within model capability and wanted by developers. Measure: emoji up/down votes to detect overreach (a downvote spike led to narrowing), and the share of comments followed by the described change; inspect the distribution of comment types after every model or prompt change. (https://ai.engineer/talks/ai-powered-entomology-lessons-from-millions-of-ai-code-reviews)
- Precision over coverage: "favors actionable comments, trading off some coverage". Feedback used to refine over time. (https://graphite.com/guides/ai-code-review-false-positives)
- Exclusions (natural-language "do not comment" filters), scoped as tightly as possible: e.g. restrict a performance exclusion to `/scripts`, exclude missing `return` in Kotlin single-expression functions; `linguist-generated=true` in `.gitattributes` skips generated files. Marketing examples: "Don't leave comments about naming changes that could be considered nits." (https://graphite.com/docs/ai-review-customization.md ; https://graphite.com/diamond)
- Per-rule and per-exclusion analytics: each custom rule shows issues found, accepted issues, acceptance rate, up/downvote rates, so low performers can be removed; exclusions show issues caught. Dashboard shows acceptance rate and downvote rate per category over time. (https://graphite.com/docs/ai-review-customization.md ; https://graphite.com/docs/ai-review-comments.md)
- Eval practice: dogfood on internal PRs; build balanced datasets of thumbs-up/down and accepted/unaccepted comments; scorers: line-range intersection, semantic similarity against prior outputs (regression check), binary feedback; acceptance rate is "the most important metric". (Braintrust, undated: https://www.braintrust.dev/blog/graphite)

### 3.3 Measured numbers (all [V], and mutually inconsistent)

- Under 3% false-positive rate "across tens of thousands of code changes" (Reviewer launch, from search snippet of https://graphite.dev/blog/graphite-reviewer-launch ; the page 404s now, unverified).
- 5 to 8% false-positive rate "depending on codebase complexity and language", against an unsourced industry range of 5 to 15%; no method. (https://graphite.com/guides/ai-code-review-false-positives)
- Under 5% negative comment rate; a stats panel shows 3.5% comments downvoted, 1,482 PRs, 281 issues led to fixes. (https://graphite.com/diamond)
- Reimers talk: downvote rate below 4% (denominator not stated); 52% of Diamond comments lead to a change in the same PR as of March 2025, vs about 50% for human comments (sample not given). (https://ai.engineer/talks/ai-powered-entomology-lessons-from-millions-of-ai-code-reviews)
- Anthropic case study: 96% positive feedback on AI comments, 67% implementation rate, actionable feedback on 1 in 5 PRs; 500-PR eval set mixing synthetic and real known bugs. (https://claude.com/customers/graphite)
- Browser Company case study: 95% positive feedback over 2,000+ PRs (search snippet of https://graphite.com/customer/the-browser-company-reviewer , unverified).
- Braintrust: "90%+ target acceptance rate" (a target, not a result); 5% reduction in negative rules generated by custom-rule detection. (https://www.braintrust.dev/blog/graphite)
- A DEV comparison reports under 3% unhelpful comments and 55% vs 49% human change rate; source not traceable (search snippet, unverified).

Competitor [C]: Greptile July 2025 benchmark, Graphite 3/50 (6%) bugs caught (https://www.greptile.com/benchmarks.md). A DEV write-up of an offline Martian-style set reports Graphite precision 75.0%, recall 8.8%, F1 15.7% (https://dev.to/pickuma/ai-code-review-tools-compared-coderabbit-greptile-and-diamond-in-2026-h74 via search snippet, unverified). Both are consistent with a tool tuned for very high precision at the cost of recall.

Independent [I]: none found.

### 3.4 What failed or was abandoned

- Early experiments (Greg Foster, "The practical and philosophical challenges of AI code review", Jan 2024): signal-to-noise "just not good enough", errors largely from missing codebase context; the post itself later carries an edit saying the findings came from much older experiments. (https://graphite.com/blog/problems-with-ai-code-review , seen in search snippets; the page 404s to my fetcher.)
- Finding real bugs did not by itself make the reviewer useful; comments developers did not want had to be removed by scoping prompts to capability and demand. (Reimers talk.)
- Eval tooling: spreadsheet annotation, ad-hoc definitions of "good", an in-house eval tool, all abandoned for structured datasets in Braintrust. (https://www.braintrust.dev/blog/graphite)
- Docs advise against "don't comment on" statements inside custom rules (they belong in exclusions) and against non-prescriptive verbs like "flag" or "comment on". (https://graphite.com/docs/ai-review-customization.md)

### 3.5 Configuration surface

- Custom rules: "custom prompts" in the UI (recommended; one concern per rule; structure rule, bad example, good example, reasoning; 2 to 3 contrasting examples; prescriptive language; test on recent PRs) and templates (language style guides, security, accessibility); or file-based rules by glob (`CONTRIBUTING.md`, `docs/architecture/*.md`, `.github/rules/*.md`), to be used sparingly since large files are truncated and too many files degrade review. (https://graphite.com/docs/ai-review-customization.md)
- Exclusions (natural language, scoped), file exclusions, PR-level filters, repo/directory skips; admin-only. (Same page.)

---

## 4. Cross-cutting lessons

1. Measure by outcome, not by opinion. All three converge on "was the comment acted on in the same PR" as the primary metric: Greptile's addressed rate (later LLM-judged), Graphite's acceptance rate, Martian's online precision, and the independent CodeRabbit study's accepted share. Up/down votes are a secondary, sparse signal (Greptile v4: 0.08 upvotes per PR). Sources in sections 2.3, 3.2, 1.3.
2. Self-reported numbers are not comparable across vendors or even across one vendor's posts. Greptile's v4 is 43% addressed in one post and 52% in the next; Graphite's false-positive claims range from under 3% to 5 to 8%; denominators are rarely given. The only large independent measurement found (CodeRabbit in the wild, arXiv 2607.03316) puts acceptance at 36.4% and rejection at 56.3%, with false positives the largest single rejection reason (43.3% of rejections). Vendor "precision" numbers in the 60 to 85% range come from benchmarks with narrower definitions.
3. Asking the model to judge its own comments did not work at Greptile (1 to 10 severity scores near random; prompting and few-shot also failed). What worked there was a learned, per-team filter from historical outcomes (embedding similarity to past downvoted comments), which moved addressed rate from about 19% to 55%+ (https://www.greptile.com/blog/make-llms-shut-up). CodeRabbit and Graphite do use LLM verification/self-critique passes, but verification there is grounded in evidence (sandbox scripts, voting), not a bare severity score.
4. Grounding beats prompting. The common direction is to make a comment earn its place with evidence: CodeRabbit's verification scripts in a sandbox, Greptile's agent challenging its own hypotheses (v3), per-hypothesis agents (v5) and TREX artifacts, Graphite's voting and self-critique. Greptile learned that an agent will claim to have tested what it did not, so it now requires artifacts.
5. Separate "what the review found" from "what is published inline". CodeRabbit's quiet profile keeps the full review and folds lower severities into a collapsed summary, with a soft limit of 20 inline findings under chill; Greptile strictness 3 shows only critical issues; Graphite does not post style at all. Nits are not deleted, they are demoted.
6. Some categories must be immune to suppression. Greptile never suppresses security, leaks, infinite loops, null dereferences, input validation; CodeRabbit keeps high-severity security tools active even in quiet/chill. A noise filter needs a protected class or it will learn to hide real bugs that people ignore.
7. Precision and recall trade off visibly. CodeRabbit's model study: the more precise configuration caught fewer known issues and produced 4x the nitpicks; Graphite looks very high precision, very low recall on competitor benchmarks. CodeRabbit's stated answer is to pair a precision reviewer with a recall reviewer.
8. Team memory is the main per-repo noise lever: CodeRabbit learnings from chat replies with an optional approval gate; Greptile rules inferred from reactions, addressed status and human reviewers' comments (2 to 3 weeks to adapt); Graphite per-rule acceptance analytics to prune rules. Both CodeRabbit and Greptile advise humans to review auto-learned rules.
9. Exclusions are a distinct primitive from rules, and should be narrow. Graphite keeps "do not comment" out of rules and asks for path- or language-scoped exclusions; CodeRabbit uses `path_filters` plus a catch-all path instruction; Greptile uses `commentTypes` and `ignorePatterns`.
10. Independence of reviewer from author matters. Greptile reports about 10% more bugs caught when the reviewer is from a different model family than the code author, and argues the coding agent should never approve its own work (https://www.greptile.com/blog/how-to-build-a-code-review-agent ; https://www.greptile.com/blog/ai-code-review-bubble). Vendor claim, no independent replication found.
11. Rejection is partly learnable from the comment itself: a lightweight classifier predicted CodeRabbit comment rejection at up to 76% F1 (arXiv 2607.03316), which supports Greptile's approach of filtering on learned history.
12. Re-runs are a noise source: Greptile notes a naive agent reports different bugs on each run, and its TREX post defines precision partly as run-to-run consistency (https://greptile.com/blog/trex-code-execution). CodeRabbit offers pausing after N reviewed commits.

## 5. Not verified / gaps

- Martian leaderboard figures were seen only through vendor pages and news snippets, not on the leaderboard itself.
- CodeRabbit's Martian claim (51.2% F1), "31.6% worth keeping", the Quiet mode blog text, and the agentic validation post were seen only in search snippets.
- Graphite's "<3% false positive" launch claim, the Graphite Agent announcement, Foster's 2024 post, and the Browser Company case study returned 404 or were only seen in snippets.
- No public description of Graphite's tool use, code execution, or dedupe; no public CodeRabbit account of abandoned noise techniques; Greptile's current docs do not say whether the 2024 embedding filter is still in production.
- The Graphite-Cursor relationship after acquisition and whether Graphite Agent's reviewer now shares Cursor Bugbot's pipeline: not established.
