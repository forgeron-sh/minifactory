# How production AI code reviewers keep comments useful

Research date: 2026-12-04. Scope: Cursor Bugbot, GitHub Copilot code review, OpenAI Codex review, Google (AutoCommenter, ML-resolved comments, Sashiko), Meta (MetaMateCR), Uber (uReview), Atlassian (Rovo Dev), ByteDance (BitsAI-CR), Microsoft, Mozilla and Ubisoft (RevMate), Ericsson.

Conventions:
- "Vendor" marks numbers a company reports about its own system. Nearly every number here is of that kind. "Independent" marks numbers from a party with no stake.
- "Unverified" marks claims that came only from a search summary or a secondary source, not from the primary page.
- Pages were read through a summarising fetch tool. Numbers were taken from those summaries; where the summary pointed out an internal inconsistency in the source, it is kept.

---

## 1. Cursor Bugbot

Note: by December 2026 Cursor's docs redirect to docs.grok.com and call the product "Grok Build"; Bugbot keeps its name and `@cursor` commands still work until a stated switch to `@build` on Dec 7 (https://docs.grok.com/build/agents-window/bugbot). Treat the product identity as in flux.

### Pipeline
- Launch version (July 2025): eight bug-finding passes in parallel, each given the diff in a different random order so the model reasons along different paths; similar findings bucketed; majority vote drops findings seen in only one pass; each bucket merged into one description; unwanted categories filtered (compiler warnings, documentation errors); a validator model removes false positives; findings deduplicated against earlier runs on the same PR (https://cursor.com/blog/building-bugbot).
- Fall 2025: moved to a fully agentic design. The agent reasons over the diff, calls tools and decides where to dig. More context moved from static prompt to dynamic, fetched at runtime. Small changes to the tool set had an outsized effect on outcomes (https://cursor.com/blog/building-bugbot).
- Code execution to verify bug reports was listed as future work in January 2026, not as shipped (https://cursor.com/blog/building-bugbot).
- Reads existing PR comments to avoid duplicating them; skips PRs above a size limit and asks to split; skips `linguist-generated` files and credential-like files; incremental review of new changes only by default; drafts skipped by default (https://docs.grok.com/build/agents-window/bugbot).

### What gets posted
- Majority vote across passes, category exclusions, validator model, dedup against prior runs (https://cursor.com/blog/building-bugbot).
- Repository rules in `.cursor/BUGBOT.md` (nested allowed), team rules, learned rules and manual rules, loaded in that order; each rule truncated at 30,000 characters, all rules capped at 100,000 (https://docs.grok.com/build/agents-window/bugbot).
- Effort levels Low, Default, High, Smart; severity values such as high and medium appear in the API, rules can distinguish blocking from non-blocking, but no severity scale is documented (https://docs.grok.com/build/agents-window/bugbot).
- CI check is `neutral` by default when findings exist; teams can make unresolved findings fail the check (https://docs.grok.com/build/agents-window/bugbot).

### Numbers (vendor)
- Resolution rate: share of flagged bugs that an LLM judge decides, at merge time, the author fixed in the final code. Spot checks with PR authors found the judge right on "nearly all" examples (no number given) (https://cursor.com/blog/building-bugbot).
- 52% at launch (July 2025) to over 70% by January 2026, over 40 major experiments; bugs flagged per run 0.4 to 0.7; resolved bugs per PR about 0.2 to about 0.5; more than two million PRs reviewed per month (https://cursor.com/blog/building-bugbot).
- April 2026: 78.13% ("nearing 80%") on 50,310 public-repo PRs, measured by Cursor's LLM judge. Same method applied by Cursor to competitors on public repos: Greptile 63.49%, CodeRabbit 48.96%, Copilot 46.69%, Codex 45.07%, Gemini Code Assist 30.93%. Learned rules: 110,000+ repos enabled, 44,000+ rules generated (https://cursor.com/blog/bugbot-learning). This comparison is vendor-run on a vendor-defined metric.
- Third-party, vendor-run: Augment's benchmark gave Bugbot 60% precision, 41% recall, 49% F-score (from a search summary; unverified against the page) (https://www.augmentcode.com/blog/we-benchmarked-7-ai-code-review-tools-on-real-world-prs-here-are-the-results).

### What did not work
- Many changes regressed the metric, and many early qualitative judgments were wrong when measured (https://cursor.com/blog/building-bugbot).
- Early versions needed restraint against false positives; the agentic version had the opposite problem, too cautious, and needed aggressive prompts that push it to investigate (https://cursor.com/blog/building-bugbot).
- Reactions and anecdotes were replaced as the main signal by resolution rate (https://cursor.com/blog/building-bugbot).

### Learning from feedback
- Signals: downvotes, replies explaining what was wrong, and human reviewer comments that point to misses. These become candidate rules, which are tested on incoming PRs, promoted to active as signal accumulates, and disabled if they draw consistent negative signal. Users can edit or delete rules. No thresholds are published, and the effect of learned rules is not separated from other changes (https://cursor.com/blog/bugbot-learning).
- `@cursor remember [fact]` adds a fact by hand (https://docs.grok.com/build/agents-window/bugbot).

---

## 2. GitHub Copilot code review

### Pipeline
- March 2026: moved to an agentic tool-calling design that pulls related code, directory structure and references on demand; runs on GitHub Actions, and falls back to a limited mode when hosted runners are disabled (https://github.blog/changelog/2026-03-05-copilot-code-review-now-runs-on-an-agentic-architecture/).
- The agent records findings as it reads rather than at the end (earlier agents "forgot" early discoveries), writes an explicit plan for long PRs, reads linked issues and PRs, keeps memory across reviews, attaches comments to multi-line ranges, and clusters repeated patterns into one comment (https://blog.github.com/ai-and-ml/github-copilot/60-million-copilot-code-reviews-and-counting/).
- September 2026: the review agent got the full Copilot SDK shell tools behind the agent firewall, so it can build, run tests and run scripts. Experiments showed more positive feedback, more high-severity findings and fewer nits (no numbers). The Lite tier became an ensemble of agents merged into one review (https://blog.github.com/changelog/2026-09-11-auto-resolution-and-analysis-updates-in-copilot-code-review/).
- November 2026: three tiers built from several independent reviewers plus aggregation. Lite: 4 reviewers of one model, voting. Balanced: 3 reviewers, agentic aggregation by another model. Max: 8 reviewers across three models, agentic aggregation. Same tools and prompt in all tiers (https://blog.github.com/ai-and-ml/github-copilot/more-agents-fewer-blind-spots-inside-github-copilot-code-review/). The model names in that post are as given there.

### What gets posted
- Stated principle: "silence is better than noise". 71% of reviews carry actionable feedback, 29% post nothing; about 5.1 comments per review on average (https://blog.github.com/ai-and-ml/github-copilot/60-million-copilot-code-reviews-and-counting/).
- Voting aggregation: deduplicate, count votes, drop findings below a vote threshold. In their worked example threshold 1 gave 67% precision and 100% recall, threshold 2 gave 100% and 100%, threshold 3 dropped a real bug (recall 50%). They say the right threshold varies by PR and is the hard part. Agentic aggregation reconciles and verifies each finding; it costs more but gave better findings in their experiments (https://blog.github.com/ai-and-ml/github-copilot/more-agents-fewer-blind-spots-inside-github-copilot-code-review/).
- Severity: critical, moderate, low, assigned by a separate rubric-based agent; critical means a concrete problem to fix before merge (same URL).
- Comments resolve themselves on re-review once a later commit addresses them (https://blog.github.com/changelog/2026-09-11-auto-resolution-and-analysis-updates-in-copilot-code-review/).

### Numbers (vendor)
- 60 million reviews; more than one in five code reviews on GitHub; 12,000+ organisations review every PR automatically; agentic redesign gave an initial 8.1% increase in positive feedback; one reasoning-model change gave +6% positive feedback for +16% latency (https://blog.github.com/ai-and-ml/github-copilot/60-million-copilot-code-reviews-and-counting/).
- Online, per tier (1.4M PRs Sep 16 to Oct 7 for Lite and Balanced; 30K internal reviews for Max): precision 69 / 75 / 73%, recall 57 / 61 / 67%, findings per review 1.24 / 1.14 / 2.01, median cost $0.19 / $1.18 / $7.90, median time 4 / 4 / 12 min. Critical findings addressed 59.9 / 70.0 / 76.3%. Recall is estimated against findings from other agents or humans. Offline, mixing models at $3 per PR raised critical bugs caught from 61.3% to 66.2%; same-model repetition showed diminishing returns after the third run (https://blog.github.com/ai-and-ml/github-copilot/more-agents-fewer-blind-spots-inside-github-copilot-code-review/).
- Lite ensemble: addressed comments per review +47% high severity, +31% medium, +11% low; review cost about 8% lower (https://blog.github.com/changelog/2026-09-11-auto-resolution-and-analysis-updates-in-copilot-code-review/).
- Independent-ish: Cursor's measurement put Copilot at 46.69% resolution on public repos (competitor-run) (https://cursor.com/blog/bugbot-learning). Martian's Code Review Bench reportedly ranked Copilot 4th online and 5th offline as of October 2026 (search summary only; the leaderboard at https://codereview.withmartian.com/ did not render; unverified). A third-party guide's figure of 56.5% precision has no visible method (https://www.morphllm.com/copilot-code-review; unverified).

### What did not work
- Optimising for thoroughness or volume; finalising findings only at the end; single-line anchors; one comment per instance of a repeated pattern (https://blog.github.com/ai-and-ml/github-copilot/60-million-copilot-code-reviews-and-counting/).
- Repeating the same model plateaus after about three runs; vote thresholds trade recall for precision; the most expensive tier leaves about two findings per review to read (https://blog.github.com/ai-and-ml/github-copilot/more-agents-fewer-blind-spots-inside-github-copilot-code-review/).

### Learning from feedback
- Thumbs up/down, survey answers, and whether flagged issues are resolved before merge feed a continuous evaluation loop with internal tests on known issues. Learning a team's unwritten preferences is roadmap, not shipped (https://blog.github.com/ai-and-ml/github-copilot/60-million-copilot-code-reviews-and-counting/).

---

## 3. OpenAI Codex code review

### Pipeline
- A dedicated reviewer trained separately from the generator (same base model, different task and training), with repository-wide tool access and code execution. Diff-only review was faster but missed codebase context and raised more false alarms. Every internal PR is reviewed; `/review` in the CLI runs it locally (https://openai.com/safety-alignment/scaling-code-verification/, Dec 1, 2025).
- Steerable along a precision/recall frontier by task instructions and `AGENTS.md` (same URL).
- The open-source rubric now lives at `codex-rs/prompts/templates/review/rubric.md` in openai/codex (checked at commit 91819e3, 2026-12-04; https://github.com/openai/codex/blob/main/codex-rs/prompts/templates/review/rubric.md). A sample `review-agent` skill sits at `codex-rs/skills/src/assets/samples/review-agent/SKILL.md` (https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/review-agent/SKILL.md).

### What gets posted (the rubric, paraphrased)
Flag an issue only if all hold:
1. It meaningfully affects accuracy, performance, security or maintainability.
2. It is discrete and actionable, not a general complaint about the codebase or a bundle of issues.
3. The fix does not demand more rigor than the rest of the codebase shows.
4. It was introduced by this change; pre-existing bugs are not flagged.
5. The author would likely fix it if told.
6. It does not rest on unstated assumptions about the codebase or intent.
7. Speculation that something elsewhere may break is not enough; the affected code must be identified.
8. It is clearly not an intentional change.

Comment form: say why it is a bug; do not overstate severity; one paragraph at most; no code chunk over 3 lines; state the inputs or environments needed to trigger it, up front; matter-of-fact tone, no flattery; readable at a glance; line range as short as possible (avoid over 5 to 10 lines) and overlapping the diff. Ignore trivial style unless it obscures meaning or breaks documented standards; one comment per distinct issue. Volume: list every finding the author would fix, do not stop at the first, and if none is something the author would definitely want, return none.

Priority tags P0 (drop everything, only for issues that hold regardless of input assumptions), P1 (urgent), P2 (normal), P3 (nice to have). Output is JSON with per-finding `confidence_score` (0 to 1) and `priority`, plus an overall verdict ("patch is correct" or not, ignoring non-blocking issues) and an overall confidence. A newer section requires that findings supported by `AGENTS.md` rules cite the smallest supporting line range of that file, and forbids inventing findings because a rule file exists (rubric URL above).

The sample review agent adds: check tests and call sites to confirm each finding; the scenario must be demonstrable from the code; diff against the merge base, not the branch tip; say "No findings." rather than invent one (SKILL.md URL above).

### Decision rule
The post frames each finding as expected value: probability correct times cost saved, minus human verification cost, minus probability wrong times false-alarm cost. Correct but minor nits can have negative value. They chose "modestly reduced recall in exchange for high signal quality and developer trust", signal-to-noise first, then recall (https://openai.com/safety-alignment/scaling-code-verification/).

### Numbers (vendor)
- 36% of fully Codex-generated PRs get a comment; 46% of those comments lead to a code change, against 53% on human PRs; 52.7% of comments overall lead to a code change; 100k+ external PRs reviewed per day (October 2025); over 80% of reactions positive, sample size not given (https://openai.com/safety-alignment/scaling-code-verification/).
- Budget study: even a small fraction of the generator's tokens caught a large share of known high-severity issues; more budget mostly improved calibration and cut false alarms (same URL).
- Competitor-run: 45.07% resolution on public repos by Cursor's method (https://cursor.com/blog/bugbot-learning).

### What did not work
- Diff-only review. Reusing a training reward model as the human-facing reviewer: training verifiers are over-sensitive and one verifier for both jobs "risks failure in both". The eval set only holds bugs humans already found, so new findings cannot be graded. Over-reliance on a clean review is named a serious risk (https://openai.com/safety-alignment/scaling-code-verification/).

### Learning from feedback
- Reactions and code-change rates are tracked; no automatic rule learning is described. Repo guidance is through `AGENTS.md` (same URL).

---

## 4. Google

### 4a. AutoCommenter (best-practice violations, arXiv 2405.13565, AIware 2024)
- Pipeline: a T5-family multi-task model reads one file and emits a location, a best-practice URL and a confidence. Trained on human review comments that cite a best-practice URL. Beam search (n=4) in code review, greedy in the IDE for latency (https://arxiv.org/html/2405.13565v1).
- Posting: per-URL confidence thresholds from a validation set (per-language thresholds did not work); drop comments on unchanged lines; suppress non-actionable URLs and outdated rules by regex (same URL).
- Numbers (vendor): useful ratio (positive over all explicit feedback) plateaued at about 54%, rose to 66% after suppressing 17 URLs, then reached the 80% target after further changes. Only about 10% of review comments got explicit feedback. Estimated resolution about 40% (50% of 6,000 snapshot pairs lost the comment, 80% of a 40-pair sample were real fixes). 66% of the top 50 practices are beyond traditional static analysis. A/B test: no significant change in review duration or iterations. Tens of thousands of daily users (same URL).
- Did not work: one high threshold (at 0.98, about 80% of predictions below it were still correct); greedy decoding (80% of comments on unmodified lines, low diversity); multi-topic URLs, subjective rules, low-value comments such as a missing period (same URL).
- Feedback: suppression of URLs by feedback and rater studies, preferred over retraining because it deploys immediately; frequently posted summaries rewritten by hand (same URL).

### 4b. ML-suggested edits for reviewer comments (Google Research blog, May 2023)
- Shows a suggested fix only when the model is confident and extra heuristics pass. Tuned to 50% precision on the eval set, which addresses 52% of comments offline. 40 to 50% of previewed edits are applied; preview rate rose from about 20% to about 40% after a more visible button (https://research.google/blog/resolving-code-review-comments-with-ml/). Vendor.
- Did not work: low discoverability; edits that no longer applied because code moved (fixed with a 3-way merge in the IDE). "Not helpful" feedback revealed failure patterns that were then filtered at serving time (same URL).

### 4c. Sashiko (agentic review for Linux kernel patches, Nov 19, 2026)
- Pipeline: gather context (modified functions, structs, callers, subsystem guides) and plan which specialist passes to run; up to seven parallel specialists (intent, implementation match, control flow, lifetimes, locking, security, hardware), about 100 tool calls per review; each emits both claimed bugs and ruled-out candidates with evidence; a lead verifier triages both lists; contested claims and weak dismissals get a dedicated verification agent each. Symmetric bar: neither a bug claim nor a dismissal stands without concrete code proof across all call sites. Only lists whose maintainers opt in receive reviews (https://cloud.google.com/blog/products/application-development/lessons-from-building-sashiko-an-agentic-code-review-system).
- Numbers (vendor, observational): 241,000 reviews since March 2026; 60-day post-merge fix rate fell from 3.4% to 2.2% across kernel releases (not solely attributable); patches with a clean review needed a fix within 60 days 0.9% of the time, those merged despite a critical warning 7.6% (6.3x after size adjustment); 75.8% of a 1,000-bug set of bugs that passed human review caught in benchmark. False-positive rate not given (same URL).
- Lessons: benchmark of real missed bugs over intuition; many reasonable-looking ideas failed on the benchmark (not listed); LLMs cut corners, dismiss concerns without checking, anchor on one obvious issue or on commit-message text (same URL).

---

## 5. Meta: MetaMateCR (fixes for reviewer comments, arXiv 2507.13499, FSE 2026 industry)
Not a comment generator, but the clearest controlled result on how AI output in review affects people.
- Pipeline: an actionability classifier filters reviewer comments; a fine-tuned Llama generates a patch; patches are shown only if build, lint and tests pass or a reviewer approves (https://arxiv.org/html/2507.13499v1).
- Numbers (vendor, randomized): showing AI patches to reviewers raised time in review by 5.5% and time spent by 6.7% (abstract: "over 5%"); rolled back. Showing them only to authors (collapsed for reviewers) removed the regression. Production ActionableToApplied 19.75% for the fine-tuned model vs 10.53% for GPT-4o (same URL).
- Lesson: reviewers felt responsible for checking any AI output in front of them; audience and placement matter as much as quality. Copy-paste into the IDE defeats acceptance tracking, so applied rates undercount (same URL).

---

## 6. Uber: uReview (Aug 2025)
- Pipeline: drop low-signal files (config, generated, experimental); context of surrounding functions, classes, imports; three assistants (bugs and error handling, Uber best practices from a style-rule registry, application security); then a second prompt grades each comment's confidence, with thresholds per assistant, language and category tuned on feedback; semantic dedup; a category classifier suppresses categories with historically low value. Runs on every commit in CI, median 4 minutes. Best pair: Claude 4 Sonnet generating, o4-mini-high grading (https://www.uber.com/blog/ureview/).
- Excluded: readability and style, minor logging tweaks, low-impact performance tweaks (same URL).
- Numbers (vendor): over 75% of rated comments marked useful; about 65% addressed, measured by re-running the reviewer five times on the final commit and counting a comment addressed if no re-run reproduces it; internal audit found only 51% of human comments were treated as bugs and addressed in the same change; about 1,500 hours saved weekly by an estimate of 10 minutes per commit. Diff volumes in the post are inconsistent (65,000 weekly vs monthly) (same URL).
- Did not work: single-shot prompting (hallucinations, duplicates, inconsistent quality); early volume eroded trust; third-party tools gave many false positives and low-value true positives; LLMs cannot judge system design from code alone; linters still beat LLMs on simple syntactic rules (same URL).
- Feedback: Useful/Not useful per comment plus note, streamed to a warehouse; daily automated addressed-rate checks; phased rollout with dashboards let them kill noisy style suggestions within a day (same URL).

---

## 7. Atlassian: Rovo Dev code reviewer
- Pipeline (paper, arXiv 2601.01129, ICSE-SEIP 2026): context is diff, PR title and description, linked Jira issue; zero-shot generation with persona, task, chain of thought, review guidelines; then an LLM judge for factual correctness (binary); then a fine-tuned ModernBERT "actionability" gate trained on about 50,000 past comments labeled by whether they led to a code change. About 2.1 comments per PR; no cap stated (https://arxiv.org/html/2601.01129v2).
- Numbers (vendor, observational over a year, 1,900+ repos): code resolution rate 38.70% vs 44.45% for human comments; median PR cycle time 14.35 h with vs 20.73 h without (about 31%); human comments per PR down about 36%. Not randomized (same URL).
- Ablations: the actionability gate raised alignment with human comments by about 15 to 20 points; the factual-correctness judge added little at high cost; review guidelines mattered (about 5 points), persona, chain of thought, PR and Jira info only 1 to 3 points (same URL).
- Comment types (arXiv 2510.05450, 4,000 comments, mid 2025): resolution 43.3% readability, 41.9% bugs, 36.2% maintainability, 28.6% design; 60 to 70% of LLM comments unresolved overall (https://arxiv.org/html/2510.05450v1).
- Similar-issue context (blog, June 2026): adding diffs and review discussion from similar past PRs in the same repo raised resolution from 31.92% (control, 7,777 runs) to 41.90% (875 runs), no significance test; cross-repo retrieval added coverage but no quality gain and was dropped (https://www.atlassian.com/blog/development/improving-code-reviewer-with-pr-context).
- Feedback: thumbs were rarely used; free text was analysed thematically; the only learning loop is the resolution-labeled training of the gate (https://arxiv.org/html/2601.01129v2).

---

## 8. ByteDance: BitsAI-CR (arXiv 2501.15134)
- Pipeline: diff hunks expanded to function boundaries; RuleChecker (fine-tuned LLM) checks against a taxonomy of 219 rules in four dimensions; ReviewFilter (second fine-tuned LLM) keeps or drops each comment; embedding-based aggregation keeps one comment per cluster; a category blocker disables categories without retraining (https://arxiv.org/html/2501.15134).
- Filter format: verdict-first then rationale gave 77.1% precision at 1.7 s, vs reasoning-first 65.8% at 31 s and verdict-only 63.3% (same URL).
- Metric "Outdated Rate": share of seen comments whose flagged lines change later; it does not prove causation (same URL).
- Numbers (vendor): offline precision 57% before filter, 65.6% after, vs about 8 to 11% for off-the-shelf models and 31% without the taxonomy; online precision rose to a peak of 75% over 18 weeks; Go outdated rate 26.7% vs 35 to 46% for human comments; survey 74.5% of 137 found it valuable, complaints split between incorrect (10.9%) and correct but unnecessary (12.4%); 12k weekly users, 61.6% second-week retention (same URL). The paper reports overall precision inconsistently (65.59, 67.12, 75%).
- Rule lifecycle: rules reviewed weekly; a rule with good precision but persistently low outdated rate can be retired; target about 25% outdated rate and about 65% precision over 14 days. Up to 10% of daily output is human-annotated, oversampling low-precision rules; likes/dislikes are sparse and secondary (same URL).
- Did not work: fine-tuning alone could not remove hallucinations; correct but superfluous comments (a "magic number 100") were disliked (same URL).

---

## 9. Microsoft (internal AI reviewer, July 2025)
- Inline comments with a category (e.g. exception handling, null check, sensitive data), suggested edits the author must apply, PR summaries, Q&A; repo-specific guidelines. Over 90% of PRs, 600K+ PRs a month, 10 to 20% median PR completion time improvement across 5,000 onboarded repos (baseline not defined). No acceptance, precision or failure data; filtering not described. Learnings fed GitHub's product (https://devblogs.microsoft.com/engineering-at-microsoft/enhancing-code-quality-at-scale-with-ai-powered-code-reviews/). Vendor.

---

## 10. Mozilla and Ubisoft: RevMate (arXiv 2411.07091)
- Pipeline: patch summary, RAG of code or of past comment examples, few-shot generation, then a memoryless LLM judge that removes descriptive, praising, off-patch or non-change comments (https://arxiv.org/html/2411.07091v1).
- Numbers (academic-industry user study, 59 reviewers, 587 reviews, 1.6k comments, 6 weeks): accepted 8.1% (Mozilla), 7.2% (Ubisoft); further 14.6% and 20.5% rejected but rated useful as tips; refactoring comments accepted about 18% vs functional about 5%; accepted comments led to revisions as often as human ones (73.9% vs 73.2%); about 24 of 37 surveyed reviewers felt it slowed them; median 43 s per patch (same URL).
- Did not work: many comments trivial or generic; wordiness (shortening was the most common edit); code context did not raise acceptance (same URL).

---

## 11. Ericsson (arXiv 2507.19115, ICSME 2025 industry)
- Tree-sitter extracts the enclosing method of changed Java lines as context; open models with prompting only; output constrained short, no generated code; human validation loop recalibrates prompts (https://arxiv.org/html/2507.19115v2).
- Small survey (8 to 9 experts): of 24 comments 6 positive, 8 neutral, 10 negative; main complaints: comments explain code instead of critiquing it, factual errors, irrelevant areas, verbosity (same URL). Preliminary.

---

## 12. Independent measurement
- Martian Code Review Bench: offline set of 50 PRs with human-verified issues, and an online track over 200,000+ public PRs tracking which comments developers act on; open source methodology (https://blog.kilo.ai/p/martians-independent-benchmark-tested). I could not read the leaderboard (https://codereview.withmartian.com/ renders client-side); standings quoted by vendors (Qodo, CodeRabbit, Greptile, Copilot) are unverified.
- No independent study compares Bugbot, Copilot and Codex on the same method with published numbers that I could verify. Cursor's cross-vendor resolution table is competitor-run. Golden-set benchmarks undercount real issues missing from the answer key, which biases precision down (noted by Augment, https://www.augmentcode.com/blog/we-benchmarked-7-ai-code-review-tools-on-real-world-prs-here-are-the-results).

---

## Cross-cutting lessons

1. **Measure by what the author did, not by thumbs.** Explicit feedback is sparse (about 10% of comments at Google, "rarely used" at Atlassian, "sparse" at ByteDance). The working metric everywhere is a behavioural proxy: did the flagged code change before merge (Bugbot resolution rate, Copilot "addressed", Codex "led to code change", Rovo Dev CRR, ByteDance outdated rate, Uber re-run addressed rate). All are proxies; ByteDance and Google state that a change does not prove causation. Sources: https://arxiv.org/html/2405.13565v1, https://arxiv.org/html/2601.01129v2, https://arxiv.org/html/2501.15134, https://cursor.com/blog/building-bugbot.

2. **Human comments are not at 100% either.** Same-proxy baselines for human comments: 51% (Uber), 44.45% (Atlassian), 35 to 46% (ByteDance), 53% on human PRs for Codex comments. A system near or above these is at parity on that proxy. Sources: https://www.uber.com/blog/ureview/, https://arxiv.org/html/2601.01129v2, https://arxiv.org/html/2501.15134, https://openai.com/safety-alignment/scaling-code-verification/.

3. **Generate, then filter with a separate stage.** Every system with good numbers separates finding from deciding to post: validator model (Bugbot), vote or agentic aggregation (Copilot), grader prompt with fine-grained thresholds (Uber), trained actionability gate (Atlassian), fine-tuned keep/drop filter (ByteDance), lead verifier with per-bug checks (Sashiko). But not every filter earns its cost: Atlassian's factual-correctness judge added little, while the gate trained on past resolution added 15 to 20 points.

4. **Independent runs plus agreement buy precision.** Bugbot's 8 shuffled passes with majority vote, Copilot's ensembles (diminishing returns after about three same-model runs, mixed models better), Uber's five re-runs used as a measurement. A vote threshold trades recall for precision and the best value varies by PR. Sources: https://cursor.com/blog/building-bugbot, https://blog.github.com/ai-and-ml/github-copilot/more-agents-fewer-blind-spots-inside-github-copilot-code-review/.

5. **Demand evidence, both ways.** Codex's rubric requires identifying the affected code rather than speculating, no unstated assumptions, introduced by this change; Sashiko holds dismissals to the same proof standard as claims, so lazy dismissals do not hide bugs. Tool access and code execution raised both precision and recall at OpenAI and GitHub. Sources: https://github.com/openai/codex/blob/main/codex-rs/prompts/templates/review/rubric.md, https://cloud.google.com/blog/products/application-development/lessons-from-building-sashiko-an-agentic-code-review-system, https://openai.com/safety-alignment/scaling-code-verification/.

6. **Exclude categories with low value, by data.** Style and readability nits (Uber, Codex, Copilot "fewer nits"), compiler warnings and doc errors (Bugbot), pre-existing bugs (Codex), comments on unchanged lines (Google). Suppression of a category or rule is faster than retraining (Google, ByteDance category blocker). Note the counterpoint: Atlassian found readability comments the most resolved (43.3%) and design the least (28.6%), so the right exclusions are local. Sources: https://www.uber.com/blog/ureview/, https://arxiv.org/html/2405.13565v1, https://arxiv.org/html/2510.05450v1.

7. **Silence is a valid output.** Copilot posts nothing on 29% of reviews; Codex's rubric prefers no findings over weak ones and its agent says "No findings."; Codex comments on 36% of agent-written PRs. Sources: https://blog.github.com/ai-and-ml/github-copilot/60-million-copilot-code-reviews-and-counting/, https://openai.com/safety-alignment/scaling-code-verification/.

8. **Correct is not enough; the author must want it.** "Correct but unnecessary" was the largest complaint at ByteDance (12.4% vs 10.9% incorrect); Codex treats correct nits as possibly negative value; RevMate saw many accurate but trivial comments. The Codex test "would the author fix it if told" is the operational form. Sources: https://arxiv.org/html/2501.15134, https://openai.com/safety-alignment/scaling-code-verification/, https://arxiv.org/html/2411.07091v1.

9. **Form matters.** One paragraph, trigger conditions first, honest severity, short line range, no long code, no flattery (Codex rubric); cluster repeated patterns into one comment and use multi-line anchors (Copilot); wordiness was the main edit to accepted RevMate comments. Severity labels are assigned by a separate agent at GitHub.

10. **Audience and placement change cost.** Meta's randomized trial: AI patches shown to reviewers slowed reviews by over 5%; showing them to authors only removed the regression. RevMate: most reviewers felt slowed. Google: visibility of a suggestion doubled its preview rate. Sources: https://arxiv.org/html/2507.13499v1, https://arxiv.org/html/2411.07091v1, https://research.google/blog/resolving-code-review-comments-with-ml/.

11. **Learn rules from feedback, and retire them.** Bugbot promotes candidate rules on accumulated signal and disables them on consistent negative signal; ByteDance retires rules weekly against precision and outdated-rate targets; Google suppresses best-practice URLs with poor feedback; Uber tunes thresholds per category. None publishes thresholds for promotion or demotion except ByteDance. Sources: https://cursor.com/blog/bugbot-learning, https://arxiv.org/html/2501.15134, https://arxiv.org/html/2405.13565v1.

12. **Recall is the unmeasured half.** Offline sets only contain bugs humans already found (OpenAI); golden sets miss real issues (Augment); GitHub estimates recall against other agents. Expect precision numbers to be firmer than recall numbers.

13. **What did not work, across systems.** Single-shot prompts (Uber, Ericsson); diff-only context (OpenAI); fine-tuning alone against hallucination (ByteDance); one global confidence threshold or per-language thresholds (Google); reusing a training reward model as a reviewer (OpenAI); optimising for volume or thoroughness (GitHub, Uber); trusting intuition over a metric (Cursor, Sashiko); cross-repo retrieval (Atlassian); agentic reviewers that become too cautious (Cursor).

14. **Caveat on the evidence.** Almost all numbers are vendor self-reports with vendor-defined metrics, often observational (Atlassian cycle time, Sashiko fix rates, Microsoft completion time). The only randomized results found are Meta's review-time trial and Google's AutoCommenter A/B test (no significant change in review duration). Cross-vendor tables (Cursor) are competitor-run; the one independent benchmark (Martian) could not be read directly.
