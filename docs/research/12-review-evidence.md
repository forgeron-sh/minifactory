# D. Academic and empirical evidence on LLM and agentic code review

Researched 2026-12-04. Sources are arXiv abstracts and HTML full texts fetched on that date, plus company engineering posts where no paper exists. Numbers are quoted as the source gives them. "Unverified" means I saw the figure only in a secondary source or could not read the primary text. Several papers contain internal inconsistencies; they are flagged where I saw them.

## 1. Benchmarks and precision

### SWR-Bench (Zeng et al., 2025, rev. 2026)
"SWR-Bench: Assessing LLM Performance in Real-World Code Review Comment Generation", arXiv 2509.01494, https://arxiv.org/abs/2509.01494
- 1,000 manually verified GitHub PRs; LLM-based evaluation agrees with humans about 90%.
- Precision, recall and F1 are hit-based against ground-truth "change-actions". Best overall configuration (PR-Review with Gemini-2.5-Pro): P 16.65%, R 23.18%, F1 19.38%. Other tools: LLM-Review (DeepSeek-R1) P 9.79 / R 25.58 / F1 14.16; SWR-Agent P 9.93 / R 19.14 / F1 13.07; CR-Agent F1 9.98; Hybrid-Review P 2.83 / F1 4.97; CodeReviewer-style model F1 6.13. Authors name low precision as the main limit of every tool. (Table 8 lists GPT-5 at F1 20.85%, above the 19.38% named as best in the text.)
- Functional defects are found better than "evolutionary" (style, organisation) issues: best functional F1 26.26% (P 19.38, R 40.72) versus best evolutionary F1 16.45%. Logic defects: P 17.28, R 54.60. "Larger defects": P 53.31, R 18.88.
- Recall collapses as a PR holds more distinct changes: 38.35% (one change-action) to 8.88% (five or more), while precision stays 29.63% to 44.12%.
- False positive causes (100 sampled from 1,101 FPs): lack of contextual understanding 48%, over-sensitivity to modification 17%, vague and unactionable feedback 16%, lack of domain knowledge 13%, misjudged "anti-best-practice" 3%, other 3%.
- Multiple runs: "Self-Agg" (generate n reviews, then aggregate) raises F1 by up to 43.67%: Gemini-2.5-Flash n=10 F1 21.91% (recall +118.83%, to 30.44%); Gemini-2.5-Pro n=5 F1 23.84% (+23.01%); Qwen-32B n=10 +19.25%. Diminishing returns beyond n=5. Flash with n=5 (F1 20.48%) beats a single Pro run (19.38%) at lower cost. Note the gain is mostly recall, not precision.

### SWE-Review (Wang et al., 2026)
"SWE-Review: Closing the Loop on Issue Resolution with Agentic Code Review", arXiv 2607.06065, https://arxiv.org/abs/2607.06065
- Measures review as a gate on agent patches: decision accuracy (DA) and resolve rate after revision (RRR), not comment precision.
- Claude Opus 4.6 as agentic reviewer: DA 75.6% / 80.5% / 89.4% on patches from GLM-5 / Qwen3-Coder-30B / Qwen3-30B; RRR gains +3.0 / +16.4 / +25.1 points over no review. Review helps weak writers far more than strong ones.
- Agentic (tool-using, executes code) beats single-turn fixed-context review: on Qwen3-30B, RRR 52.6% versus 44.1% for the best single-turn setting. Gap widens on harder tasks; DA falls 86.7% (easy) to 76.8% (hard).
- Errors (Opus, 272): 167 false approvals, 105 false rejections. False-approval causes: subtle logic bug 37.7%, insufficient reproducer 32.1%, cross-file reasoning gap 29.0%. False-rejection causes: misread code 44.3%, "non-standard but correct" 25.8%.
- 82% of false-approval reports contain "pass"; 62% of falsely approved patches include AI-written test files (see section 5). 42% of false rejections cite "fail", attributed to flaws in the reviewer's own tests.
- Incorrect decisions came with more tool calls than correct ones (p < 0.001): long investigations signal uncertainty.
- At equal sample budget (K=16), a reviewer used for gating beat a verifier and a critic: 32.3% vs 25.6% vs 18.8% (Qwen3-30B).

### CodeReviewBench (Zhang et al., 2026)
"CodeReviewBench: An Automated Benchmark for Evaluating the Software Factory", arXiv 2611.26942, https://arxiv.org/abs/2611.26942
- 500K+ judged PRs across 18 tools, labels from revealed developer behaviour: a bot suggestion is a true positive if a later commit in the PR addresses it (LLM judge matches suggestion to action).
- Table 5 (Mar 20 to Apr 20, 2026): precision ranges 0.554 (CodeRabbit) to 0.761 (Cubic); recall 0.302 (Devin) to 0.499 (CodeRabbit); F1 0.412 to 0.580. Medians over 11 tools: precision about 0.65, recall about 0.39, F1 about 0.49. Claude: P 0.591, R 0.458.
- Human audit of 150 comments: 60.7% identified real issues; 71.3% rated useful. Human accuracy and automated precision correlate (Spearman 0.688, p = 0.019).
- Commenting more aggressively raises coverage but adds low-confidence comments developers ignore (qualitative). Review speed does not predict quality (rho 0.38, p = 0.06).

### PROBE (Paina et al., 2026)
"PROBE: Frontier Coding Agents Find Different Bugs Than Maintainers Fix", arXiv 2610.35987, https://arxiv.org/abs/2610.35987
- 2,457 maintainer-fixed bugs in 20 repos. All frontier agents: recall below 21%, precision below 9% against what maintainers later fixed. Stronger models raise recall from about 8% to 17%; precision does not improve. Yet LLM and human evaluators judge 85% of findings valid. Lesson: "valid" and "worth fixing now" diverge; precision measured against what humans act on is far lower than precision measured as "is it a real issue".

### Synthetic versus real defects (Kumar et al., 2026)
"Bigger Isn't Always Better: A Comparative Evaluation of LLMs for Automated Code Review", arXiv 2606.15689, https://arxiv.org/abs/2606.15689
- Best model F1 0.847 on mutation-injected bugs, 0.066 on real PRs (92% drop). F1 0.657 on diffs under 10 lines, 0.043 over 150 lines. Haiku 4.5 F1 0.365 vs Sonnet 4.6 0.343 at 3.2x lower cost.

### c-CRAB, Code Review Agent Benchmark (Zhang et al., 2026)
arXiv 2603.23448, https://arxiv.org/abs/2603.23448
- Human review comments turned into executable tests (fail before, pass after the fix). Only 234 of 1,313 initial comments (about 18%) survived as tests: most review content is not executable.
- Share of human-identified issues each agent's review leads to fixing: Claude Code 32.1%, Devin 24.8%, PR-Agent 23.1%, Codex 20.1%; union of four tools 41.5%. Claude Code posted 1,336 comments for 234 targets (volume, not precision).

### ContextCRBench (Hu et al., 2025)
"Benchmarking LLMs for Fine-Grained Code Review with Enriched Context in Practice", arXiv 2511.07017, https://arxiv.org/abs/2511.07017
- 67,910 entries with issue and PR description plus surrounding function/class. Textual context (issue and PR description) yields larger gains than code context alone. At ByteDance it served as reward signal, 61.98% relative improvement (0.2375 to 0.3847). Per-model numbers not extracted.

### AACR-Bench and OpenCodeReview (Li et al., 2026)
"OpenCodeReview: Determinism over Non-Determinism for Cost-Effective Agent-Based Code Review", arXiv 2608.09290, https://arxiv.org/abs/2608.09290
- AACR-Bench: 200 real PRs, 10 languages, 1,505 expert-verified comments. OpenCodeReview SEM-F1 25.10% vs 11.57% for Claude Code / Codex used as reviewers (2.17x), with 5 to 15x fewer tokens. Uses rule-guided dispatch, bounded tools, and an independent "falsification-first" reflector that sees only the diff. Precision effect of the reflector claimed, no number in the abstract.

### CodeReviewer and its dataset
- Li et al., "Automating Code Review Activities by Large-Scale Pre-training", ESEC/FSE 2022, arXiv 2203.09095, https://arxiv.org/abs/2203.09095. Commonly cited figures (quality estimation F1 about 70%, comment generation BLEU about 5.3): unverified, I could not read the full text.
- Liu, Lin, Thongtanunam, "Too Noisy To Learn: Enhancing Data Quality for Code Review Comment Generation", 2025, arXiv 2502.02757, https://arxiv.org/abs/2502.02757: valid comments in the CodeReviewer data rise from 64% to 85% after LLM cleaning; cleaner detection precision 66 to 85%. About a third of the benchmark's reference comments are noise, so BLEU-based results on it say little about usefulness.

### Determinism
- "Measuring Determinism in Large Language Models for Software Code Review", 2025, arXiv 2502.20747, https://arxiv.org/abs/2502.20747: at temperature 0 with fresh context, five repeats of the same review prompt still differ; GPT-4o and 4o-mini least consistent, Llama most. Exact table values not extracted.

## 2. Industrial studies

| Study | Resolution / acceptance | Cycle time | Other |
|---|---|---|---|
| Beko, Qodo PR-Agent (Cihan et al.) | 73.8% resolved | +42% PR closure time | 22-person survey |
| Atlassian RovoDev | 38.70% (humans 44.45%) | median -30.8% | human comments -35.6% |
| Uber uReview | >65% addressed, 75% "useful" | not given | humans 51% |
| ByteDance BitsAI-CR | precision 75%, outdated rate 26.7% (humans 35-46%) | not given | 74.5% users positive |
| Google AutoCommenter | useful 54% then 66% then >80%; resolution about 40% | not given | threshold 0.98 at start |
| Google ML comment resolution | 7.5% of all reviewer comments addressed by ML edit | not given | |
| Meta MetaMateCR | 19.7% ActionableToApplied | +5% review time in first UX, fixed | |
| Microsoft (blog) | not given | 10-20% median reduction | 600K PRs/month |

- Cihan et al., "Automated Code Review In Practice", ICSE SEIP 2025, arXiv 2412.18531, https://arxiv.org/abs/2412.18531. Beko, Qodo PR-Agent (GPT-4). 1,408 bot comments on merged PRs: 73.8% "Resolved", 21.3% "Won't Fix"; per project 55% to 90%. Mean PR closure 5h52m to 8h20m (p < 0.001), but per project: +65%, -49%, +51%. Bot posted 3.65 comments per PR versus 0.31 human. Survey: 14 of 22 saw minor quality improvement; per-PR rating 3.46/5 (SD 1.79), by project 4.04, 2.72, 3.00. Cost about $0.48 per PR. (The paper's conclusion misstates the closure times.) Main lesson: a high "resolved" rate can coexist with slower PRs; authors spend time on bot comments.
- Tantithamthavorn et al., "RovoDev Code Reviewer: A Large-Scale Online Evaluation of LLM-based Code Review Automation at Atlassian", ICSE SEIP 2026, arXiv 2601.01129, https://arxiv.org/abs/2601.01129. Year-long, 1,900+ repos. Resolution 38.70% versus 44.45% for human comments; median PR cycle time -30.8%; human comments -35.6%. Quality gates: an LLM-as-judge for factual correctness (effect described as "minimal") and a ModernBERT actionability classifier trained on 50,000+ comments labelled by whether they led to a code change (+15 to +20 points alignment with human comments). Engineers rarely used thumbs up/down. Atlassian blogs claim 45% and 32% cycle-time cuts under different setups; prefer the paper's 30.8%.
- Goldman et al., "What Types of Code Review Comments Do Developers Most Frequently Resolve?", ASE 2025, arXiv 2510.05450, https://arxiv.org/abs/2510.05450: readability, bug and maintainability comments resolve more than design comments (Atlassian blog: 36% to 43% for the former). Exact per-type numbers not extracted. A separate Atlassian post reports resolution 31.92% to 41.90% when PR context (description and linked ticket) is added: unverified, blog only (https://www.atlassian.com/blog/development/improving-code-reviewer-with-pr-context).
- Uber, "uReview" engineering blog, 2025-08, https://www.uber.com/blog/ureview/. Over 90% of about 65,000 weekly diffs. Pipeline: generate (per-category assistants), grade each comment with a second model for quality and confidence, per-category thresholds, semantic dedup, suppress categories with historically low value. "Addressed" measured by re-running the reviewer five times on the final commit: addressed if no run reproduces the comment. Over 65% addressed; 75% marked useful; humans' comparable figure 51%. Low-value categories pruned: readability, minor logging, low-impact performance, style. Valued: correctness bugs, missing error handling, best-practice violations. Best generator/grader pair: Claude 4 Sonnet with o4-mini-high. Company self-report, not peer reviewed.
- Sun et al., "BitsAI-CR: Automated Code Review via LLM in Practice", FSE Industry 2025, arXiv 2501.15134, https://arxiv.org/abs/2501.15134. ByteDance, 12,000+ weekly users. Two stages: RuleChecker over a 219-rule taxonomy, then ReviewFilter validation model. Offline precision 57.03% to 65.59% with the filter, recall 45.50% to 39.77%. Code defect category 53.88% to 68.92%. Online precision peaked at 75%. Asking the filter to state its conclusion first then justify: 77.09% precision versus 65.80% reasoning-first. Outdated rate (flagged lines later modified) 26.7% for Go versus 35 to 46% for human comments. Rules kept only if outdated rate about 25% and precision about 65%; underperforming rules removed. 74.5% of 137 surveyed users positive; second-week retention 61.64%, about 48% by week 8. (Text and tables disagree on some precision values.)
- Vijayvergiya et al., "AI-Assisted Assessment of Coding Practices in Modern Code Review" (AutoCommenter), Google, 2024, arXiv 2405.13565, https://arxiv.org/abs/2405.13565. Confidence threshold started at 0.98 (80% of predictions below it were still correct). Developer "useful" ratio plateaued at 54%, rose to 66% after suppressing non-actionable best-practice links, and later exceeded the 80% target. Independent raters: 60% to 74%. Resolution about 40% (50% of comments absent from submitted code; 80% of those were real fixes on manual check). Comments restricted to changed lines: 6% of files flagged down to 1.3%.
- Frömmgen et al., "Resolving Code Review Comments with Machine Learning", ICSE SEIP 2024, https://research.google/pubs/resolving-code-review-comments-with-machine-learning/: authors address 7.5% of all reviewer comments by applying an ML-suggested edit. Funnel figures (63% of predictions accepted by reviewers, 70% of previewed edits applied) from a secondary summary: unverified.
- Meta, "AI-Assisted Fixes to Code Review Comments at Scale", FSE Industry 2026, arXiv 2507.13499, https://arxiv.org/abs/2507.13499. Fine-tuned Llama: 68% exact-match patches offline (GPT-4o +9 points lower); online ActionableToApplied 19.7%. First rollout made reviewers over 5% slower; showing AI patches only to authors removed the regression. UX placement matters as much as model quality.
- Ramesh et al., "Automated Code Review Using Large Language Models at Ericsson: An Experience Report", ICSME 2025, arXiv 2507.19115, https://arxiv.org/abs/2507.19115. Small: 8 experts, 9 developers over 15 days. Static analysis (Tree-Sitter) extracts the enclosing method as context; naive prompts without it "worked poorly" (no ablation). Complaints: reviews mostly explained the code (4 of 9), factually wrong (2), irrelevant areas (3). Only 4 of 9 felt time saved.
- Microsoft engineering blog, 2025-07, https://devblogs.microsoft.com/engineering-at-microsoft/enhancing-code-quality-at-scale-with-ai-powered-code-reviews/: over 90% of PRs, 600K+ per month; 10 to 20% median PR completion time reduction across 5,000 repos. No precision data. Suggestions never auto-committed.
- DeputyDev, "Intuition to Evidence: Measuring AI's True Impact on Developer Productivity", 2025, arXiv 2509.19708, https://arxiv.org/abs/2509.19708: 300 engineers, 31.8% PR review cycle time reduction, 85% satisfaction (search summary, not read in full).

## 3. What makes a review comment useful

- Bacchelli and Bird, "Expectations, Outcomes, and Challenges of Modern Code Review", ICSE 2013, DOI 10.1109/ICSE.2013.6606617, https://www.microsoft.com/en-us/research/publication/expectations-outcomes-and-challenges-of-modern-code-review/. Read in full. Finding defects is the first motivation for 44% of 873 developers and 44% of managers, but in 570 classified comments defects are only the fourth category: 78 comments (14%), of which 65 are small logical issues, 6 high-level, 5 security, 3 exception handling. Code improvements are first: 165 (29%). Understanding (clarification questions) is second. Conclusion: "context and change understanding is the key of any review"; tools did not meet understanding needs.
- Czerwonka, Greiler, Tilford, "Code Reviews Do Not Find Bugs: How the Current Code Review Best Practice Slows Us Down", ICSE SEIP 2015, https://www.microsoft.com/en-us/research/publication/code-reviews-do-not-find-bugs/. Read in full. About 15% of reviewer comments indicate a possible defect, "much less a blocking defect"; at least 50% concern long-term maintainability. Reviewers new to a part of the code: only 33% of their comments judged useful by the author; third review of the same area: about 67%. Usefulness drops with review size, noticeable from 20 or more changed files.
- Bosu, Greiler, Bird, "Characteristics of Useful Code Reviews: An Empirical Study at Microsoft", MSR 2015, https://www.microsoft.com/en-us/research/publication/characteristics-of-useful-code-reviews-an-empirical-study-at-microsoft/. Interviews with 7 engineers, classifier applied to about 1.5 million comments in five projects. Confirmed from the abstract: useful share rises in the reviewer's first year then plateaus; more files in a change means a lower share of useful comments. Commonly cited: 34.5% of comments not useful, useful comments are those that trigger a change (functional defects, validation, alternative solutions) while questions, praise and false positives are not useful. Unverified: I could not read the full text.
- Rahman, Roy, Kula, "Predicting Usefulness of Code Review Comments using Textual Features and Developer Experience", MSR 2017, arXiv 1807.04485, https://arxiv.org/abs/1807.04485: useful comments share vocabulary with the changed code, name concrete code elements, and come from more experienced reviewers; model accuracy about 66%.
- Sadowski et al., "Modern Code Review: A Case Study at Google", ICSE SEIP 2018, DOI 10.1145/3183519.3183525, https://research.google/pubs/modern-code-review-a-case-study-at-google/. Read in full. Expectations: education, maintaining norms, gatekeeping, accident prevention; "defect finding is welcomed but not the only focus". Median change 24 lines; over 35% touch one file; over 80% of changes have at most one reviewer; median review latency under 4 hours. On analysis tools in review: reviewers can click "Please fix", anyone can click "Not useful"; "Analyzers with high 'Not useful' click rates are fixed or disabled. We found that this feedback loop is critical for maintaining developer trust."
- Tricorder (Sadowski et al., ICSE 2015) and "Lessons from Building Static Analysis Tools at Google" (CACM 2018), https://cacm.acm.org/research/lessons-from-building-static-analysis-tools-at-google/: an "effective false positive" is any finding the developer did not act on, whatever its technical truth. The 10% effective false positive ceiling for analyzers is widely attributed to Tricorder; I saw it only in secondary sources: unverified.
- LLM-era replications: Goldman et al. 2025 (above) find the same ordering for LLM comments: readability, bug and maintainability comments get resolved, design comments less so. Uber and BitsAI-CR independently pruned the categories developers ignored. CodeReviewBench and PROBE show that "valid" is not "acted on": 85% valid versus under 9% matching maintainer fixes (PROBE); 60.7% real issues versus 71.3% useful (CodeReviewBench). Ericsson users rejected comments that only explained the code.

## 4. Techniques measured to improve precision

| Technique | Evidence | Measured effect |
|---|---|---|
| Separate validation / filter model | BitsAI-CR | precision 57.03% to 65.59% offline, 75% online peak; recall 45.50% to 39.77% |
| Grader + per-category thresholds + category suppression | Uber uReview | 75% useful, >65% addressed (no ablation) |
| Confidence threshold + suppress non-actionable categories | Google AutoCommenter | useful 54% to 66%, later >80% |
| Actionability classifier trained on resolution history | Atlassian RovoDev | +15 to +20 points alignment with humans |
| LLM-as-judge for factual correctness | Atlassian RovoDev | "minimal" effect |
| Validator after multi-reviewer, defect-focused | Lu et al. 2505.17928 | false alarm 87.81% to 75.37%, key bug inclusion 31.11% to 20.00% |
| Causal intervention verifier | CIVER 2610.36010 | FP/PR 2.14 to 1.65, precision 0.72 to 0.77, recall 0.58 to 0.57 |
| Self-reflection | CIVER baseline | FP/PR 2.39 (worse than none) |
| Self-aggregation of n runs | SWR-Bench | F1 up to +43.67%, mostly recall |
| Executable proof per finding | AnyPoC 2604.11950 | rejects 9.7x more false bug reports than Claude Code / Codex |
| Adversarial refute gates | Refute-or-Promote 2604.19049 | 79% of 171 candidates killed |
| Multi-agent vs single agent | 2611.23283 | single agent comparable or better at 10 to 20x fewer tokens |
| Richer context (data-flow slices, PR description) | Lu et al.; ContextCRBench | key bug inclusion 23.70% diff only to 39.26% full flow |
| Retrieval of past comments | RAG-Reviewer 2506.11591 | +1.67% exact match, +4.25% BLEU |
| Static analysis | Jaoua et al. 2502.06633; Ericsson | no usable numbers |

Details:
- Verifier stages trade recall for precision every time they are measured. BitsAI-CR: "Conclusion-First" prompting of the filter gave 77.09% precision versus 65.80% for reasoning-first.
- Lu et al., "Towards Practical Defect-Focused Automated Code Review", 2025, arXiv 2505.17928, https://arxiv.org/abs/2505.17928. Real company, merge requests linked to known incidents. Even the best configuration has false alarm rates of 75 to 88% per comment. Ablation: all comments FAR 94.36%, key bug inclusion 37.04%; top-k truncation lowers recall faster than it raises precision; meta-reviewer (merge and rank) helps; validator cuts false alarms most. Data-flow slicing beats diff-only: key bug inclusion 23.70% (diff) to 37.04% (left flow) to 39.26% (full flow), single reviewer.
- Song et al., "CIVER: Causal Intervention Verification for Reliable Code Review", 2026, arXiv 2610.36010, https://arxiv.org/abs/2610.36010. On AACR-Bench: frozen reviewer P 0.72 / R 0.58, 7.6 comments per PR; CIVER P 0.77 / R 0.57, 6.0 comments per PR. LLM verifier baseline FP/PR 1.92, P 0.73, R 0.55. On SWE-PRBench subsets, LLM-as-a-judge precision 0.32 and 0.31 versus CIVER 0.48 and 0.41. Baselines are the authors' reimplementations.
- Executable confirmation: AnyPoC, "Universal Proof-of-Concept Test Generation for Scalable LLM-Based Bug Detection", 2026, arXiv 2604.11950, https://arxiv.org/abs/2604.11950: 37% more valid PoCs for true bugs and 9.7x more false reports rejected than vanilla agents; vanilla agents "game" the task with plausible PoCs lacking evidence. Numbers from search summary, abstract not opened: partly unverified. SWE-Review shows the limit: reviewer-written reproducers cause 42% of false rejections when the reviewer's own test is wrong.
- Multiple runs: SWR-Bench Self-Agg (above); Uber uses five re-runs to measure, not to filter. No paper found that measures majority-vote filtering (keep a finding only if k of n runs produce it) on review comments.
- Multi-agent debate: Li, Dam, Ahmed, "When Single Agent Is Enough: Rethinking Multi-Agent Systems for Automated Code Review", 2026, arXiv 2611.23283, https://arxiv.org/abs/2611.23283: single-agent ReAct validity 97.8% vs multi-agent 79.6%; accuracy 63.6% vs 74.9% "accurate" (multi-agent better here); tokens 3,667 vs 35,031 per instance. Debate wins mostly in vulnerability detection against weak baselines (VulTrial, arXiv 2505.10961: score 81 vs 40/44, author-reported).
- Retrieval: Hong and Baik, "Retrieval-Augmented Code Review Comment Generation", 2025, arXiv 2506.11591, https://arxiv.org/abs/2506.11591 (+1.67% EM, +4.25% BLEU on the Tufano benchmark); a later version of arXiv 2511.05302 is titled "When More Retrieval Hurts" (findings not read). Gains are measured on similarity metrics, not precision.
- Static analysis as hints: no study with a usable precision number. Uses observed: context slicing (Lu et al., Ericsson), grounding (2510.10290), rewards (CRScore++, 2506.00296).
- Determinism as a precision lever: OpenCodeReview's fixed dispatch and bounded tools doubled SEM-F1 over free-form coding agents at a fraction of the tokens.

## 5. Risks

- Reviewers that break correct code. Xiang et al., "Cross-Model LLM Code Review: Should you use Claude to review Codex or vice versa?", Agentic SE @ KDD 2026, arXiv 2607.21656, https://arxiv.org/abs/2607.21656. 116 LiveCodeBench tasks, reviewer sees problem and draft, cannot run tests, always emits a final program. Claude reviewing Codex: 71.6% to 89.7% (26 fixes, 5 regressions). Codex self-review: 84.5% (21 fixes, 6 regressions). Codex reviewing Claude: 91.4% to 82.8% (3 fixes, 13 regressions, p_BH = .046). Claude self-review: unchanged at 91.4% (3 fixes, 3 regressions). Regressions as a share of drafts that were correct: 12.3% (Codex on Claude), 7.2%, 6.0%, 2.8%. A weaker reviewer forced to output code damages a stronger writer's correct work. The paper did not measure rewrite frequency or sycophancy. One model pair, one benchmark.
- False rejection of correct but unusual code: 25.8% of SWE-Review false rejections were "non-standard but correct"; SWR-Bench: 17% of false positives are "over-sensitivity to modification".
- Sycophancy and manipulation. Alexopoulos et al., "When AI Agrees Too Much: Manipulating Automated Code Review via Bias Injection", ICSE 2027, arXiv 2603.18740, https://arxiv.org/abs/2603.18740: on 33 CVEs in 20 projects with Claude Code and CodeRabbit, PR-metadata framing refined by an LLM hid the vulnerability in 32 of 33 cases (97%); crude template attacks failed and could raise suspicion. Fahad et al., "Mitigating LLM Sycophancy in Code Smell Detection Using Evidence-Guided Reasoning Prompts", 2026, arXiv 2607.10411: decision flip rates up to 72% under different framings, false alignment with misleading prompts over 90%; evidence-guided prompting lowers them to as little as 12% and 21%. Kim and Khashabi, "Challenging the Evaluator: LLM Sycophancy Under User Rebuttal", EMNLP Findings 2025, arXiv 2509.16533: evaluators yield more to a follow-up rebuttal than when judging both sides at once, and more to detailed but wrong reasoning (no numbers in abstract). "Room to Reconsider", 2026, arXiv 2611.11035: with short replies pushback does not help; with long replies the model corrects 43% of its wrong answers (general QA, Qwen3-4B; search summary).
- AI reviewing AI-written code. Selvanayagam and Ghaleb, "AI-to-AI Code Reviews of GitHub Pull Requests", ESEM 2026, arXiv 2608.21311, https://arxiv.org/abs/2608.21311: 248,641 AI-authored PRs with AI reviews; same-product review (same vendor's agent reviews its own PR) far outnumbers cross-product (208,145 vs 45,269); no quality measure. SWE-Review: false approvals are highest on the strongest writer (GLM-5: 20.2%), i.e. the better the generator, the more plausible its wrong patches look to the reviewer. "These Aren't the Reviews You're Looking For", EASE 2026, arXiv 2605.02273: most AI-generated PRs get no human review (no numbers in abstract).
- Tests written with the same assumptions. Konstantinou, Degiovanni, Papadakis, "Do LLMs generate test oracles that capture the actual or the expected program behaviour?", 2024, arXiv 2410.21136, https://arxiv.org/abs/2410.21136: LLM oracles follow the implementation; accuracy at accepting correct assertions drops when the code is buggy. Charoosaei, Richter, Papadakis, "On the Risks of using LLM-Generated Tests for Regression Testing", 2026, arXiv 2610.11835, https://arxiv.org/abs/2610.11835: across 145 PRs, 8 to 17% of generated tests assert faulty behaviour versus 2.4 to 4.8% that reveal faults; 83 to 91% of fault-enforcing tests still pass after later commits; developer suites catch only 14 to 30% of them. SWE-Review: 62% of falsely approved patches shipped AI-written tests and 82% of false-approval reports cite "pass".
- Cost of noise to humans. Beko study: closure time up 42% overall with 3.65 bot comments per PR. Meta: reviewers over 5% slower until AI patches were hidden from them. BitsAI-CR: retention fell to about 48% by week 8. Google (Sadowski 2018) and Tricorder: high "not useful" rates destroy trust, hence analyzers are disabled.

## Unverified or not found

- Bosu et al. 2015 exact useful share (34.5% not useful) and category list: secondary only.
- Tricorder 10% effective false positive ceiling: secondary only.
- CodeReviewer 2022 F1 and BLEU figures: not read.
- Google ML comment resolution funnel (63%, 70%): secondary only.
- Atlassian PR-context resolution 31.92% to 41.90%: blog only.
- AnyPoC 37% and 9.7x: search summary, abstract not opened.
- SWE-Review per-split numbers come from HTML table extraction; the abstract gives only qualitative claims.
- No study found that measures k-of-n agreement filtering on review comments, or that isolates the precision effect of static-analysis hints.
