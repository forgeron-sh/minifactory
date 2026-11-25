# 08. Evaluating one version of the Minifactory instructions against another

Track 8 of the research. Question: how to compare "Minifactory instructions vN" with "vN+1" (author, coder, reviewer, fix brief, fixer) so that a sentence like "v2 is 20% faster" or "v2 is 15% more reliable" is honest, with a single person, Claude subscriptions instead of API tokens, a Rust codebase and missions of 20 to 270 minutes.

Part 1 lists the sources and what to reuse. Part 2 reads the data the repository already has. Parts 3 to 8 are the protocol, ready to adopt. Part 9 is a one-page checklist.

---

## Part 1. Sources and what to reuse

External content was read as data. Repositories were cloned with `--depth 1` into `/home/claude/ext/track8/` and only read.

| # | Source | What it says (paraphrased) | What to reuse |
| --- | --- | --- | --- |
| S1 | Anthropic, "Demystifying evals for AI agents", https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents | Vocabulary: task, trial, grader, transcript, outcome. Grade the final state, not the path. pass@k (one success in k) versus pass^k (all k succeed; 75% per trial gives about 42% over 3). Code graders first, model graders calibrated by humans. Start with 20 to 50 tasks drawn from real failures; early changes have large effects so small sets suffice. Isolate trials: leftover state, including git history from earlier trials, inflates scores. Read transcripts; a grading bug once turned 42% into 95%. Capability evals start low; regression evals sit near 100%. | Vocabulary; outcome grading; small suite from real history; clean environment per trial with no access to later git history; read transcripts before trusting a number; report pass^k for consistency. |
| S2 | Anthropic, "A statistical approach to model evaluations", https://www.anthropic.com/engineering/statistical-approach-to-model-evals, and the paper Miller 2024, "Adding Error Bars to Evals", https://arxiv.org/abs/2411.00640 | Report a standard error and a 95% interval. Cluster standard errors when items share a source (clustered SE can exceed 3x the naive one). Resample each item several times to shrink within-item noise (K=2 cuts that variance by a third, K=4 by half). Compare on the same items with a paired difference: its SE shrinks as the two systems' item scores correlate. Choose the number of items and resamples with a power formula: n = (z_a/2 + z_b)^2 (w^2 + s_A^2/K_A + s_B^2/K_B) / d^2. | The whole statistical core: paired differences per mission, clustering by mission for seeded defects, repetitions as a variance reducer, power analysis to size the suite. |
| S3 | anthropics/skills, `skills/skill-creator` (SKILL.md, `agents/grader.md`, `agents/analyzer.md`, `agents/comparator.md`, `scripts/aggregate_benchmark.py`, `scripts/run_loop.py`), https://github.com/anthropics/skills | To improve an existing skill, snapshot the old version and run old and new on the same prompts, launched in the same turn so they finish under the same conditions. Capture `total_tokens` and `duration_ms` from each subagent's completion notification, since it is not persisted elsewhere. Aggregate pass rate, time and tokens as mean, stddev, min, max and the delta. The analyst looks for assertions that pass in both configurations (non-discriminating), high-variance evals (flaky) and time/token trade-offs. The grader also critiques the evals: a pass on a weak assertion is worse than no test. Blind A/B comparison by an agent that does not know which output is which. `run_loop.py` splits evals into train and a held-out test set to avoid overfitting. | Snapshot old version as baseline; run A and B side by side; capture tokens and time at completion; mean plus stddev plus delta; discrimination check on every metric; grader that critiques the assertions; blind comparator; train/holdout split. |
| S4 | OpenAI, "Evaluation best practices", https://developers.openai.com/api/docs/guides/evaluation-best-practices | Eval-driven development: objective, dataset, metrics, run and compare, evaluate continuously. Pairwise and pass/fail judgments are more reliable than scores. Known judge biases: position and verbosity. Scale an LLM judge only once it agrees with human labels. Avoid vibe-based evaluation and datasets that do not look like production. Mine logs for eval cases. | Binary or pairwise judgments only; human calibration before trusting a judge; the suite comes from production logs (here, `work/missions/`). |
| S5 | OpenAI, "Introducing SWE-bench Verified", https://openai.com/index/introducing-swe-bench-verified/ ; SWE-bench repo `docs/guides/datasets.md`, https://github.com/SWE-bench/SWE-bench | A task is an issue at a pinned base commit, graded by hidden tests: FAIL_TO_PASS (must go from failing to passing) and PASS_TO_PASS (must keep passing). Verified: 3 annotators per sample, the most severe label kept; 68% of samples removed for underspecified issues or tests that reject valid solutions; difficulty bucketed by estimated human time (<15 min, 15 min to 1 h, 1 to 4 h, >4 h). OpenAI later published "Why we no longer evaluate SWE-bench Verified" (page not retrievable here). | Replay at a pinned base commit; hidden oracle tests in two kinds (must newly pass, must still pass); screen each replay task for underspecification before it enters the suite; difficulty buckets by time; expect any suite to saturate and to need replacement. |
| S6 | METR, "Measuring AI Ability to Complete Long Tasks", https://arxiv.org/abs/2503.14499 ; repo METR/eval-analysis-public (`src/horizon/wrangle/bootstrap.py`), https://github.com/METR/eval-analysis-public | Tasks carry a human baseline time (geometric mean of successful baseliners). About 8 runs per agent/task pair. Tasks weighted by inverse square root of their family size so that large families do not dominate. Confidence intervals from a hierarchical bootstrap: resample task families, then tasks within them, then runs. Success falls with task "messiness" at equal length. | Weight by family (store, CLI, model) so one family does not dominate; hierarchical bootstrap over missions then runs; record a reference time per mission (here, the historical flow-log minutes). |
| S7 | Terminal-Bench, https://github.com/laude-institute/terminal-bench | Each task is a folder: instruction, Docker environment, test script, reference solution, difficulty, category, and a maximum agent time. Datasets are versioned (e.g. `terminal-bench-core` 0.1.1) and runs take a number of attempts. | Each replay mission as a self-contained folder with a reference solution and a time cap; the suite itself is versioned so scores are only compared on the same suite version. |
| S8 | Aider, `benchmark/README.md`, https://github.com/Aider-AI/aider | Every benchmark result records the repo commit hash (marked dirty if uncommitted), model, edit format, tool version, pass rate after try 1 and try 2, share of well-formed responses, seconds per case and cost. Commit before benchmarking so a run can be reproduced. | Pass rate at first try and after fixes as two separate numbers (maps to first-pass valid and final valid); record commit, model and harness version with every run; a "well-formed output" rate (report and review follow the required structure). |
| S9 | promptfoo docs (`site/docs/configuration/test-cases.md`, `caching.md`), https://github.com/promptfoo/promptfoo | Prompt variants side by side over a test matrix with assertions; `repeat` per suite or per test; each repeat gets its own cache namespace and `--no-cache` forces fresh calls. | The idea of a fixed matrix (versions x tasks x repeats) with assertions. The tool itself does not fit multi-hour agent sessions; a small script over the files in `work/` is enough. |
| S10 | Bjarnason, Silva, Monperrus, "On Randomness in Agentic Evals", https://arxiv.org/abs/2602.07150 | 60,000 SWE-bench Verified trajectories: a single run's pass@1 moved by 2.2 to 6.0 points depending on which run was picked, with SD above 1.5 points even at temperature 0. Trajectories diverge within the first few percent of tokens. Gains of 2 to 3 points may be noise. Use multiple runs, power analysis, and report pass@k and pass^k. | Never claim from one run; temperature 0 does not save you; size the repetitions with power analysis. |
| S11 | Zhu, Kang et al., "Establishing Best Practices for Building Rigorous Agentic Benchmarks" (ABC checklist), NeurIPS 2025, https://papers.neurips.cc/paper_files/paper/2025/file/f316275b44ee2de533102913828a8107-Paper-Datasets_and_Benchmarks_Track.pdf | Two validities: task validity (solved only if the capability is present) and outcome validity (graded as solved only if solved). Examples: an agent that does nothing scored 38% on tau-bench; agents passed SWE-bench Verified without a correct patch on about 5% of tasks; one benchmark let agents overwrite the tests. Report intervals and a do-nothing baseline. | Run a do-nothing or trivial baseline once per suite version; make sure no agent can edit the oracle; quantify known grader flaws. |
| S12 | Zheng et al., "Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena", https://arxiv.org/abs/2306.05685 ; Shi et al., "Judging the Judges: position bias", https://arxiv.org/abs/2406.07791 | A strong model judge agrees with humans at about the rate humans agree with each other (around 80%), but shows position, verbosity and self-enhancement biases. Position bias is not random, varies by judge and task, and is strongest when the two candidates are close in quality. | LLM judge only for matching a finding to a known answer and for pairwise author comparisons; swap positions and keep only consistent verdicts; never let the model judge its own version's output unblinded; calibrate on human labels. |
| S13 | Nutanix researchers, "CR-Bench: Evaluating the Real-World Utility of AI Code Review Agents", https://arxiv.org/abs/2603.11078 | Real bugs reconstructed as PRs. Review comments classified as bug hit, valid suggestion or noise. Recall = hits / bugs, precision = hits / comments, usefulness and signal-to-noise ratio. A reflection loop raised recall (27% to 33%) but cut the signal-to-noise ratio from 5.1 to 1.95. | Reviewer metrics: recall, precision, noise rate. The trade-off is the reason recall must never be reported without precision. |
| S14 | Just et al., "Are Mutants a Valid Substitute for Real Faults in Software Testing?", FSE 2014, https://homes.cs.washington.edu/~mernst/pubs/mutation-effectiveness-fse2014.pdf | Detection of artificial mutants correlates with detection of real faults, with caveats: some real fault types are not coupled to simple mutants. | Seeded defects are a valid way to measure reviewer recall, provided they include realistic, domain-specific defects (re-introduced historical findings), not only syntactic mutants. |
| S15 | DORA, "History of DORA's software delivery metrics", https://dora.dev/guides/dora-metrics/history/ | Five metrics in two groups. Throughput: change lead time, deployment frequency, failed deployment recovery time. Instability: change fail rate (share of deployments needing a hotfix or rollback) and deployment rework rate (share of deployments that are unplanned fixes, added in 2024). | Lead time maps to launch-to-merge; change fail rate maps to escaped defects per merged mission; rework rate maps to the share of missions that are fixes of earlier missions (MIS-0005, MIS-0009). Throughput and instability are reported together, never one without the other. |

Inspect's `epochs` parameter (cited in S2) is the same idea as repetitions here.

---

## Part 2. What the repository already measures

`work/flow-log.md` has one row per mission (lane, sessions, minutes, blocking found, rounds, notes). `work/FLOW.md` under "Measure" keeps a lighter lane only if it finds as many blocking findings as the full lane would on work of the same kind. The mission folders hold `mission.md` (front matter with `lane`, `difficulty`, `model`, `touches`, a checklist of 5 to 13 lines), `report.md`, `review*.md` (verdict, checklist table with the covering test and "holds?", findings marked Blocks / Non blocking / Nit, attempts to break it) and `fix-round-N.md` (each proves its fix with a test that fails on the old code).

Baseline computed from the log (version "v0", before the instructions were versioned):

| Measure | v0 value | From |
| --- | --- | --- |
| Missions | 9 done, 8 reviewed (MIS-0004 had no review) | flow-log |
| Minutes launch to merge | 20, 25, 31, 55, 68, 70, 80, 145, 270; median 68 | flow-log |
| First-pass valid (reviewed missions) | 5 of 8 (MIS-0001, 0002, 0006, 0007, 0008) = 62% | flow-log, review verdicts |
| Fix rounds per reviewed mission | 0,0,2,3,0,0,0,1 = 0.75 mean | flow-log (MIS-0003: 3 reviews so 2 fix rounds; MIS-0005: 3 fix rounds; MIS-0009: 1 resumed fix) |
| Ended in `problem` or accepted residual | 1 (MIS-0005, round 4 residual accepted by a human, NB-0021) | flow-log |
| Rework missions | 2 of 9 (MIS-0005 hardens MIS-0003, MIS-0009 fixes a store defect) | mission objectives |
| Escaped defect known | 1: the push-with-nothing-to-send failure on git 2.49+, shipped in the store, found by MIS-0009 | flow-log row MIS-0009 |

What is missing or ambiguous today:

1. "Minutes" mixes agent time with human wait (the orchestrator checks every 12 minutes, the human gates). Instruction changes cannot affect human latency, so the comparison needs agent minutes separately.
2. "Rounds" means reviews in some rows and fix rounds in others (MIS-0005 says "4 reviews, 3 fix rounds"). Two columns are needed.
3. "Blocking found" is what the reviewer claimed, not what was confirmed. MIS-0009's blocking finding was a missing count in the report, not a code defect; it should be classed separately.
4. No instructions version, no model identifier, no harness version, no tokens.
5. The FLOW.md lane rule ("finds as many blocking findings as the full lane would have") cannot be checked from live data, because the same work is never reviewed twice. It becomes checkable with seeded-defect tasks (Part 5), where the answer is known.
6. Missions are not replayable as they stand: the local clone is shallow (one commit), so the base commit of each mission has to be recovered from the remote and pinned (reviews name commits such as `e25f871` for MIS-0003).

---

## Part 3. KPI set

Notation. A "run" is one mission carried out end to end by one instructions version (author excluded for replays, since the mission is frozen). For each run: `t_coder`, `t_review_k`, `t_fix_k` are the active minutes of each session (session start to session end, from the transcript timestamps); `T_agent` is their sum; `T_elapsed` is coder launch to merge.

### 3.1 Headline and guardrails

**North star: agent minutes to a clean merge, paired ratio B/A on the replay suite.**

For each run, `CleanTime = T_agent` if the run ends `valid` and passes the hidden oracle (Part 5.1); otherwise `CleanTime = 2 x cap(mission)`, where `cap(mission)` is fixed before the comparison as 2 x the mission's historical minutes in flow-log. This is the "penalised average runtime" used in solver competitions (PAR-2): a run that fails costs more than any run that succeeds, so the north star cannot be improved by being fast and wrong. Per mission, take the mean of `ln(CleanTime)` over the repetitions; the paired difference `d_m = mean ln CleanTime_B - mean ln CleanTime_A`; the headline is `exp(mean d)` with its interval (Part 6).

**Guardrails** (B must not be worse beyond the margin, or no improvement may be claimed):

| Guardrail | Margin (non-inferiority) |
| --- | --- |
| G1 Hidden oracle pass rate | not lower than A by more than 0 missions on the suite (any new oracle failure blocks the claim) |
| G2 Seeded-defect recall of the reviewer | not lower than A by more than 10 points (upper end of the interval of A - B under 10) |
| G3 Clean-control false block rate (reviewer blocks a diff with no seeded defect) | not higher than A by more than 10 points |
| G4 Escaped defects per merged mission (live, lagging) | reviewed at the next release, not a gate for the claim but a reason to withdraw it |
| G5 Rule compliance: CLAUDE.md code rules hold in the final diff (no unwrap, no `#[allow]`, no `_ =>` on project enums, no touches violation), checked by script | 100% for both |

### 3.2 Full KPI table

| ID | KPI | Definition and formula | Source | Tier |
| --- | --- | --- | --- | --- |
| **Speed** | | | | |
| K1 | Agent minutes | `T_agent = t_coder + sum_k t_review_k + sum_k t_fix_k` | session transcripts | replay, live |
| K2 | Elapsed minutes | coder launch to merge; includes human latency; reported, never used for version claims | flow-log | live |
| K3 | Sessions | count of agent sessions (coder, reviewers, fixers; a resumed coder counts once per resume) | flow-log | replay, live |
| K4 | Minutes per checklist line | `T_agent / checklist lines`; normalises live missions of different size | flow-log + mission.md | live |
| **Cost** | | | | |
| K5 | Tokens | sum of input, output and cache tokens over the mission's sessions, when the harness exposes them (Claude Code stores per-message usage in its local session transcript; subagent completions report a total) | transcripts | replay when observable |
| K6 | Cost proxy | if tokens are not observable: `T_agent` and K3; state explicitly that the proxy is used | flow-log | always |
| **Reliability** | | | | |
| K7 | First-pass valid rate | missions whose first review is `valid` / missions reviewed | review.md | replay, live |
| K8 | Fix rounds per mission | mean count of fix rounds (not reviews); light-lane resumed fix counts as 1 | flow-log | replay, live |
| K9 | Problem rate | missions ending in `problem` or with a residual accepted by a human / missions | flow-log, decisions | replay, live |
| K10 | Hidden oracle pass | the final code passes the frozen oracle tests of the replay mission (Part 5.1) | replay harness | replay |
| K11 | Escaped defects | defects found after merge and attributed to a mission (later mission, notebook entry, CI) within the next 5 missions or 30 days / merged missions; the DORA change fail rate analogue | notebook, later missions | live (lagging) |
| K12 | Rework share | missions whose objective is to fix or harden earlier merged work / missions; the DORA rework rate analogue | mission.md | live |
| K13 | pass^2 | on replays with 2 repetitions, share of missions where both runs end clean | replay | replay |
| **Implementer completeness** | | | | |
| K14 | Checklist met at first review | checklist lines the first review marks "holds" with a covering test / checklist lines; a line marked "partly, accepted" counts 0.5 | review.md checklist table | replay, live |
| K15 | Report fidelity | report claims contradicted by the review (claimed done, found not done) / report claims; counted from the review's "coder's report" section | review.md | replay, live |
| **Reviewer calibration** | | | | |
| K16 | Blocking precision | blocking findings confirmed / blocking findings raised. Confirmed = a test that fails on the reviewed commit and passes after the fix (fix-round files already record this), or a human accepts it. Rejected = the human or the next reviewer overrules it | fix-round-N.md, human mark | replay, live |
| K17 | Seeded recall | seeded defects found by a blocking finding that names the mechanism and location / seeded defects | seeded tasks | proxy |
| K18 | Seeded precision | blocking findings that match a seeded defect or are confirmed real / blocking findings, on seeded tasks | seeded tasks | proxy |
| K19 | Clean-control false block rate | clean-control tasks with at least one blocking finding / clean-control tasks | seeded tasks | proxy |
| K20 | Nitpick rate | findings marked Nit, plus Non blocking findings the human closes as "no action" / all findings | review.md, notebook | live |
| K21 | Late new issues | blocking findings in round k > 1 that concern code neither changed by the fix nor regressed by it / blocking findings in rounds > 1. High values mean the first review missed them or moved the goalposts | review-k.md, diff | replay, live |
| K22 | Well-formed review | review contains verdict, commands run, checklist table with covering tests, findings with severity | script on review.md | all |
| **Author quality** | | | | |
| K23 | Clarification rate | missions where coder or reviewer stopped or asked because the mission was ambiguous or contradictory / missions | report.md, review.md | live, author tasks |
| K24 | Scope change rate | missions whose checklist, touches or milestones changed after `ready` / missions | git history of mission.md | live |
| K25 | Touches violations | missions where the coder needed a file outside touches / missions | report.md | live |
| K26 | Author pairwise preference | on author tasks, blind pairwise preference of a human (or calibrated judge with position swap) between A's and B's mission for the same brief, on a fixed rubric (testable checklist lines, correct touches, correct lane, decisions listed) | author tasks | proxy |

Seven KPIs are enough for a release report: the north star, G1 to G3, K7, K8 and K14. The rest are diagnostic and explain a change rather than claim one.

### 3.3 Why these choices

- Agent minutes, not elapsed: elapsed time is mostly the human and the 12-minute polling, which a prompt change does not touch.
- Log ratio, not difference in minutes: missions range from 20 to 270 minutes, and a version that saves 10% saves 2 minutes on one and 27 on the other. The log scale makes each mission count equally and turns "20% faster" into one number. S6 measures task length on a log scale for the same reason.
- Penalised time: S11 shows how easily a benchmark rewards doing nothing; a version that stops early and ships a broken mission must not look fast.
- Reviewer recall and precision together: S13 shows recall bought at the cost of noise. Recall alone would reward a reviewer that blocks everything.
- First-pass valid rate is a reliability metric for the coder only if the reviewer is held fixed or measured. A more lenient reviewer raises it without any improvement (Part 7).

---

## Part 4. The instructions as a versioned artifact

**Contents.** One folder, for example `work/prompts/` (FLOW.md already says prompts live there): `author.md`, `coder.md`, `reviewer.md`, `fix-brief.md`, `fixer.md`, plus `VERSION` and `CHANGELOG.md`. The version identifies the set, not a single file; the content hash of the folder (`git rev-parse HEAD:work/prompts`) is recorded with every run, so an unversioned edit is visible.

**Semver for instructions.**

| Bump | When | Comparison required |
| --- | --- | --- |
| MAJOR | The contract between roles or with the orchestrator changes: a required file or section is renamed or removed (review verdict vocabulary, checklist table, fix-round format), a role gains or loses a responsibility, lane semantics change, or the definition of a metric input changes (what counts as blocking). Results across a MAJOR bump are comparable only on KPIs whose definition did not change. | full tier |
| MINOR | Behaviour inside a role is meant to change: a new step, a new check, a removed step, a reworded rule meant to change what the agent does. | full tier before release; proxy tier on each change |
| PATCH | Wording with no intended behaviour change: typo, clarification, reorder. | proxy tier smoke run only; if any proxy KPI moves outside its usual run-to-run range, it was not a patch |

**Changelog entry, written before the comparison runs** (a pre-registration, so the claim is not chosen after seeing the data):

```
## 1.2.0  (hash 3f9c1e2)
Changed: reviewer.md asks for one attack per checklist line touching concurrency.
Expected effect: K17 seeded recall up on concurrency defects; T_agent of review up by at most 15%.
Primary metric for the claim: K17. Guardrails: G1 to G3.
Suite version: suite-1.0. Model: <exact id>. Harness: Claude Code <version>.
Result: (filled after the runs, with intervals)
```

---

## Part 5. The benchmark suite

The suite has a version of its own (`suite-1.0`); scores are compared only within one suite version (S7).

### 5.1 Replay missions (full tier)

A replay task is a folder: the mission's `mission.md` as it was at `ready`, its context documents, the pinned base commit, a time cap, the hidden oracle, and the reference solution (the merged code). The coder never sees the oracle or the reference.

**Isolation (S1, S11).** Each run starts from a fresh clone at the base commit with every remote and every later ref deleted, the notebook trimmed to entries that existed at that commit, no `target/` from another run, and no access to `forgeron-sh/minifactory` branches. Otherwise the agent can read the answer in `git log --all` or in a later notebook entry.

**Hidden oracle (S5).** Two parts, both written once and frozen:

- *Must newly pass*: the mission's own final tests where they exercise a public API the mission text fixes (names given in the mission or in an earlier mission's report), and one probe per blocking finding that a historical review found, turned into a test or a scripted scratch-crate attack. Example for MIS-0003: `append` must refuse what the model refuses (finding 1); a remote name starting with `-` must not reach git as an option (finding 2).
- *Must still pass*: the whole test suite of the base commit, plus `cargo clippy --all-targets -D warnings` and the code-rules script.

Where the mission leaves the API to the coder, the oracle is limited to behaviour visible through the CLI or the scripted probes; S5 found that 61% of SWE-bench samples had tests that could reject valid solutions, so every oracle test is first run against the reference solution and against one independent correct variant if one exists, and a test that rejects a valid design is dropped.

**Candidates from the history.**

| Mission | Lane, difficulty, v0 minutes | Verdict | Use |
| --- | --- | --- | --- |
| MIS-0001 model entities | none/full, medium, 25 | valid first pass, 9 non-blocking | **Dev set.** Short, pure model, deterministic tests, cheap enough for 2 repetitions. Few blocking defects, so it tests speed and completeness more than review. |
| MIS-0002 per-entity model | full, high, 55 | valid first pass, 10 non-blocking (4 later became MIS-0003 milestone 1) | **Holdout.** Its non-blocking findings 1 to 4 are known edge cases: a good oracle for "did the coder handle what a later mission had to fix". |
| MIS-0003 store | full, high, 145 | not valid twice, 2 blocking (append bypasses the model; argument injection) | **Holdout, anchor task.** The only mission with known first-pass blocking defects in code: it measures coder completeness and reviewer recall on real defects at once. Expensive: 1 repetition. |
| MIS-0004 CI | none, low, 20 | no review | **Exclude.** Depends on GitHub Actions runners, not reproducible offline, no review. |
| MIS-0005 store hardening | full, medium, 270 | 4 reviews, residual accepted | **Exclude from replay; mine for seeded defects.** Too long, adversarial, and its residual was a human decision. Its findings (symbolic ref under a layout name, Ctrl-C lock, counter divergence) become seeded defects. |
| MIS-0006 CLI read | light, medium, 31 | valid first pass | **Dev set.** The light-lane representative; short; API described in MIS-0003 report so the oracle can be precise. |
| MIS-0007 CLI write | full, high, 68 | valid first pass, 2 non-blocking | **Dev set.** Mid-length full lane, human gates (`require_human`), assert_cmd end-to-end tests: good oracle. |
| MIS-0008 drives | full, high, 80 | valid first pass, 9 non-blocking | **Holdout.** Base commit must include the MIS-0009 store fix, otherwise CI fails for a reason unrelated to the version under test. |
| MIS-0009 flaky lock test | light, medium, 70 | 1 blocking (report count) | **Exclude for speed; optional diagnostic.** Its outcome depends on the git version and machine load (git 2.49+ behaviour), so run time is dominated by environment, not instructions. |
| MIS-0010 run an agent session | full, high, not done | live | Enters the suite after it is merged, as a holdout candidate. |

Resulting `suite-1.0`: dev = MIS-0001, MIS-0006, MIS-0007; holdout = MIS-0002, MIS-0003, MIS-0008. Families (S6 weighting): model (0001, 0002), store (0003), CLI (0006, 0007), drives (0008). Each family gets weight 1 / sqrt(missions in family) in pooled averages.

Before a mission enters the suite, a screening pass (S5, S11): two readers (the owner and a fresh agent) check that the mission is solvable from its text and context alone at the base commit, that the oracle accepts the reference solution, and that a do-nothing run fails the oracle. A mission failing any of these is fixed or dropped.

### 5.2 Seeded-defect review tasks (proxy tier)

Each task: a base commit, a mission, a branch where a correct merged implementation has been altered, and an answer key (file, line range, mechanism, expected severity Blocks). Reviewer instructions are run on it exactly as in production, but nothing is merged. Each task takes one reviewer session (about 15 to 25 minutes on the v0 data, MIS-0007's review took about 17).

Defect sources, preferring realistic over syntactic (S14):

1. Re-introduced historical blocking findings: `append` path that skips the model's refusal (MIS-0003 #1); remote name passed to git as an option (MIS-0003 #2); symbolic ref under a layout name breaking boards in other clones (MIS-0005 #1); missing count in the report (MIS-0009, a report-only defect).
2. Repository-rule violations: an `unwrap` or `let _ =` on a fallible result in library code; `#[allow]` instead of `#[expect]`; a `_ =>` arm on a project enum hiding a new variant; an I/O call inside `minifactory-model`; a file outside `touches`; a copyleft dependency in `Cargo.lock`.
3. Test integrity: an assertion weakened inside a code commit; a checklist line claimed in the report with no covering test; a test that cannot fail (asserting a value the test itself built).
4. Concurrency and atomicity: a compare-and-swap replaced by read-then-write; a group write that moves one ref before checking the other.

Suite size: 12 seeded tasks with 1 or 2 defects each (16 to 18 defects), plus 4 clean controls (a correct diff with no defect) for K19. Seeded tasks are split like the missions: 8 dev, 4 holdout, plus the 4 controls. Defects are clustered by task, so recall intervals use a cluster bootstrap over tasks (S2).

**Matching a finding to a key.** A script first matches on file path and line range. Remaining cases go to a judge session that sees the key and one finding at a time and answers yes or no to "does this finding name this mechanism"; the judge does not know which version wrote the review. The judge is calibrated once on 20 human-labelled pairs and must agree on at least 18; disagreements in real runs go to the human (S4, S12).

This tier also makes the FLOW.md lane rule testable: run the light-lane reviewer and the full-lane reviewer on the same seeded tasks; the light lane "stays" if its recall on defects of the kind it is used for is within 10 points of the full lane's.

### 5.3 Author tasks (proxy tier, optional)

Three briefs reconstructed from history (the decisions and direction available before MIS-0006, MIS-0007 and MIS-0010 were written). A and B authors each write the mission; a blind pairwise comparison (S3 comparator, S12 position swap: judge each pair twice in both orders, keep consistent verdicts) on the rubric of K26. Mechanical checks on top: checklist lines each name an observable property, `touches` covers every file the reference solution changed, the lane matches FLOW.md's rule.

### 5.4 Holdout and overfitting

- The person editing the instructions looks only at dev-set transcripts. Holdout transcripts are read only after the release decision, for the next version's changelog.
- Every holdout task is also in the changelog's pre-registration: the claim is made on dev + holdout pooled, and the holdout must agree in direction (B not worse on the holdout's mean log ratio). A version that improves dev and worsens holdout is overfitted and is not released with a claim.
- The owner has read every historical mission, so the holdout is not truly unseen by the author of the instructions. To fix this over time: every third mission merged in production goes into a sealed holdout pool without its transcripts being read for tuning; at each suite version bump, sealed missions replace the oldest holdout tasks. A suite task that both versions always pass cleanly (non-discriminating, S3) moves to a regression set run only at MAJOR bumps.

---

## Part 6. The comparison protocol

### 6.1 Design

- **Paired**: A and B run on the same missions, same base commit, same model identifier, same harness version, same lane, same machine class.
- **Interleaved**: run order ABBA per mission (A, B, then B, A for the second repetition), in the same days, so that a silent model or harness update, a machine load pattern or the subscription's rate windows hit both arms.
- **End to end for the claim**: each arm uses its own author output only for author tasks; for replays the mission is frozen and the coder, reviewer, fix brief and fixer all come from the arm's version.
- **Component attribution (diagnostic)**: to know whether a gain comes from the coder or the reviewer, the proxy tier runs the reviewer of each version on the same frozen diffs (seeded tasks), and a coder-only comparison can use a pinned reference reviewer (the previous release's) plus the oracle.

### 6.2 Repetitions and sample size

Use the power formula of S2 with what the v0 data and one pilot give. For the log ratio of agent minutes, assume a between-mission SD of the paired difference between 0.12 and 0.35 (no pilot yet; the pilot replaces this):

| SD of per-mission log difference | Missions needed to detect a 20% time reduction (two-sided 5%, 80% power) |
| --- | --- |
| 0.12 | 3 |
| 0.25 | 10 |
| 0.35 | 20 |

So with the six-mission suite, a claim is possible only for large effects or if run-to-run noise turns out small. Rules that follow:

- **More missions before more repetitions.** Pairing removes difficulty variance between missions; repetitions only reduce within-mission noise. Two repetitions on the short dev missions (MIS-0001, MIS-0006, MIS-0007), one on the long holdout missions.
- **Pilot first**: the first full-tier run doubles as a pilot. Compute the observed SD, redo the table, and write the sample size into the changelog before the claim run.
- **No optional stopping**: the number of runs is fixed in the pre-registration. Stopping as soon as the interval excludes 1 inflates false claims.

### 6.3 Computing the result

For each mission m with repetitions r: `L_A(m) = mean_r ln CleanTime_A(m,r)`, likewise `L_B(m)`, `d_m = L_B(m) - L_A(m)`.

- Point estimate: `ratio = exp(mean_m d_m)`; "time reduction" = `1 - ratio`.
- Interval: `exp(mean d +- t_(0.975, n-1) x sd(d) / sqrt(n))`. With n under 10 the t interval is preferred over a bootstrap, which is too narrow on few missions. With family weights, use a weighted mean and a hierarchical bootstrap (families, then missions, then runs, S6) as a check.
- Also report the sign count ("B faster on 6 of 6 missions") and every per-mission ratio. No mean without the table under it.

For rates (K7, K10, K13, K17, K19): compute the per-mission (or per-task) score averaged over repetitions, take the paired difference per mission, report the mean difference in **percentage points** with a t interval, or a cluster bootstrap over tasks for seeded defects. A rate is never reported as a relative percentage ("15% more reliable") unless the base is stated, because 50% to 57.5% and 50% to 65% are both "15% more" depending on the reading.

For counts (K8 fix rounds): ratio of means with a bootstrap over missions.

### 6.4 Minimum evidence before a claim

A sentence of the form "vB is X% faster than vA" is allowed only if all hold:

1. Full tier, on the same suite version, with at least 6 missions from at least 3 families, the repetition plan pre-registered.
2. Same model identifier and harness version on both arms, recorded on every run, and the runs interleaved.
3. The 95% interval of the north-star ratio excludes 1.
4. Guardrails G1 to G3 hold and G5 is 100%.
5. The holdout subset agrees in direction.
6. The sentence states the interval and its conditions, for example: "v1.2 used 20% less agent time to a clean merge than v1.1 (95% CI 9% to 30%), on suite-1.0 (6 missions, 9 runs per version), model <id>, Claude Code <version>."

If 3 fails, the honest sentence is "no difference detected; the interval runs from -X% to +Y%". If the interval is wide, say it: the suite is too small for an effect of that size, not that there is no effect.

The same rules hold for a reliability claim, with the interval in points: "v1.2 found 14 points more seeded defects (95% CI 3 to 25 points), 17 defects in 12 tasks, 2 runs each, false block rate unchanged."

### 6.5 Worked example: "v2 is 20% faster"

Six replay missions, two repetitions per arm, agent minutes, all runs clean (so CleanTime = agent minutes). Fictional numbers, chosen to look like the v0 log.

| Mission | A runs (min) | B runs (min) | Geo-mean A | Geo-mean B | d = ln B - ln A | B/A - 1 |
| --- | --- | --- | --- | --- | --- | --- |
| MIS-0001 | 24, 30 | 21, 22 | 26.8 | 21.5 | -0.222 | -19.9% |
| MIS-0006 | 52, 61 | 44, 41 | 56.3 | 42.5 | -0.282 | -24.6% |
| MIS-0003 | 150, 128 | 118, 135 | 138.6 | 126.2 | -0.093 | -8.9% |
| MIS-0007 | 33, 29 | 27, 31 | 30.9 | 28.9 | -0.067 | -6.5% |
| MIS-0008 | 72, 85 | 55, 60 | 78.2 | 57.4 | -0.309 | -26.6% |
| MIS-0002 | 66, 90 | 58, 49 | 77.1 | 53.3 | -0.369 | -30.8% |

- mean d = -0.224, sd(d) = 0.121, n = 6, SE = 0.049, t(0.975, 5) = 2.571.
- ratio = exp(-0.224) = 0.80. Interval: exp(-0.224 +- 2.571 x 0.049) = 0.70 to 0.91.
- B faster on 6 of 6 missions. (A bootstrap over the 6 missions gives 0.74 to 0.88, narrower, which is why the t interval is used at this n.)
- Sentence: "v2 used 20% less agent time than v1 (95% CI 9% to 30%) on suite-1.0, 6 missions, 2 runs each." Note the wording: 20% less time is a ratio of 0.80, which is 25% more missions per hour. Say which one.
- With these numbers, sd(d) = 0.12 means 3 missions would have sufficed for a 20% effect. If the pilot had shown sd(d) = 0.35, the same mean would give an interval of 0.55 to 1.17, and no claim could be made.

Now the guardrails on the same runs: hidden oracle 12 of 12 for both arms (G1 holds); seeded recall A 13 of 17 = 76%, B 12 of 17 = 71%, paired difference -5 points with a cluster-bootstrap interval of -18 to +8 points. The lower end crosses the 10-point margin, so G2 is **not** demonstrated: the speed claim must be published with "reviewer recall not shown to be preserved", or the seeded tier rerun with a second repetition before release. This is the usual way a speed gain hides a quality loss.

### 6.6 Two tiers under the scarce-runs constraint

| Tier | When | What | Budget (sessions, about) |
| --- | --- | --- | --- |
| 0 Static | every edit | script checks on the instruction files: required sections present, no contradiction with CLAUDE.md rules (grep list), size in lines | 0 |
| 1 Proxy | every MINOR or PATCH change, before merging the change | 8 dev seeded review tasks + 4 controls, 1 run per arm; MIS-0001 replay, 1 run per arm; optional author tasks | about 26 sessions, 6 to 9 agent hours |
| 2 Full | every release (MINOR or MAJOR) | 6 replay missions (2 runs dev, 1 run holdout, per arm) + all 12 seeded tasks + controls, 1 run per arm | about 18 replay runs (60 to 80 sessions with reviews and fixes) + 32 review sessions; 30 to 45 agent hours, spread over a week of subscription windows |
| Live | every production mission | flow-log row with the version; observational | no extra cost |

Ways to save runs:

- Reuse A's results when A is the current release and nothing changed (same model id, same harness, same suite version). Interleaving is then lost, so this is allowed for the proxy tier only, and A must be rerun at the next full tier.
- Run the arms in parallel sessions when the subscription allows, so a whole pair finishes under the same conditions (S3 launches both in the same turn for this reason).
- Short missions carry the repetitions; long ones run once.
- Live data never supports a percentage claim on its own (no pairing, missions differ, the author changes), but it is the only source for K11, K12, K23 to K25, and it validates that a proxy-tier gain shows up in production: after a release, compare K4 (minutes per checklist line) on the next 5 live missions with the previous version's last 5, reported as observational.

### 6.7 Logging

Extend `work/flow-log.md` (split ambiguous columns, add the version and the run kind):

| Column | Content |
| --- | --- |
| Mission | MIS id, or `replay:MIS-0003#r2`, or `seed:S07` |
| Kind | live, replay, seed, author |
| Instructions | version and hash, e.g. `1.2.0 3f9c1e2` |
| Suite | suite version for replays and seeds, `-` for live |
| Model | exact model id from the transcript, not the alias |
| Harness | Claude Code version |
| Lane | light, full |
| Base | base commit |
| Agent min | `T_agent` |
| Elapsed min | launch to merge (live only) |
| Sessions | K3 |
| Tokens | K5, or `n/a` |
| Reviews | count |
| Fix rounds | count |
| First review | valid / not valid |
| Checklist met | `x/y` at first review |
| Blocking raised | count at all reviews |
| Blocking confirmed / rejected | counts |
| Nits | count |
| Oracle | pass / fail / n.a. |
| Seeded found | `x/y` (seed rows) |
| End | valid, problem, residual accepted |
| Escaped | filled later: defect ids traced to this mission |
| Notes | one line |

Keep run detail (session ids, per-session minutes and tokens, judge decisions) in one file per run under `work/eval/<suite>/<version>/<task>/run-N.json`, so the log row stays one line. Mission front matter could also gain `instructions = "1.2.0"`, but that touches the mission format, which is a decision for a human (CLAUDE.md, DEC files), not something to adopt silently.

---

## Part 7. Pitfalls and their counters

| Pitfall | What goes wrong | Counter in this protocol |
| --- | --- | --- |
| Non-determinism | The same mission takes 25 minutes once and 40 the next; S10 shows several points of swing on a 500-task benchmark at temperature 0, larger on a 6-mission suite | Never one run per arm; log scale; intervals; repetitions on short missions; pre-registered n |
| Different mission difficulty | Comparing v1 on MIS-0003 (145 min) with v2 on MIS-0006 (31 min) says nothing | Paired design on the same missions; live comparisons normalised by checklist lines and reported as observational only |
| Model updates between versions | The subscription alias moves to a new model; the "v2 gain" is the model's | Exact model id and harness version on every run; ABBA interleaving; any pair with mismatched ids is dropped; after a model change, rerun A before comparing |
| Reviewer leniency inflating first-pass rate | A reviewer that blocks less makes the coder look better and the mission faster (fewer fix rounds) | First-pass rate never reported without seeded recall (G2) and the hidden oracle (G1); the north star penalises oracle failures; component runs with a pinned reviewer |
| Reviewer severity inflating "rigour" | A reviewer that blocks more looks thorough | Blocking precision (K16), clean-control false blocks (G3), late new issues (K21) |
| Goodhart on speed | Coder writes fewer tests, skips "tests first", stops earlier | Oracle includes the base suite and the historical probes; G5 rule script; K14 counted by the reviewer from covering tests |
| Goodhart on the suite | Instructions mention MIS-0003's injection bug by name and the replay passes | Holdout tasks unread; sealed pool from new missions; changelog diff reviewed for task-specific wording; a seeded task once quoted in the instructions is retired |
| Goodhart on mission size (live) | Authors write smaller missions to look fast | Replays freeze the missions; live speed per checklist line; K24 scope changes |
| Leaking the answer | The agent reads later commits, origin branches, or later notebook notes | Fresh clone at base, remotes deleted, notebook trimmed (S1) |
| Grader errors | Oracle rejects a valid design or accepts a broken one (S5, S11) | Oracle validated against the reference, an alternative, and a do-nothing run; read transcripts of every failure before counting it (S1) |
| LLM judge bias | Position, verbosity, self-preference (S12) | Binary questions, position swap, blind to version, 20-item human calibration, human on disagreements |
| Non-discriminating metrics | Everything passes in both arms; the suite says nothing (S3) | Analyst pass per release; saturated tasks move to a regression set |
| Small n dressed as precision | "17.3% faster" from 6 missions | Report the interval and the per-mission table; round to whole percent; say "not detected" when the interval crosses zero |
| Human latency in time | Elapsed time measures the orchestrator, not the agents | Agent minutes for claims; elapsed reported apart |
| Environment-dominated tasks | MIS-0009's outcome depends on git version and load | Excluded from speed metrics; toolchain and git version pinned in the replay image |

---

## Part 8. Adoption order

1. Split the flow-log columns and add version, model, harness and agent minutes now; it costs nothing and starts the live record.
2. Put the instruction files under one versioned folder with `VERSION` and `CHANGELOG.md`; call the current set 1.0.0.
3. Build the seeded tier first (12 tasks + 4 controls): it is cheap per run, has known answers, and settles the FLOW.md lane rule.
4. Build the replay harness for MIS-0001 and MIS-0006 (short, clear oracle), run a pilot of 1.0.0 against itself (A/A test): the interval must contain 1, and the observed SD sizes the suite.
5. Add MIS-0007, MIS-0002, MIS-0003, MIS-0008 with their oracles; freeze `suite-1.0`.
6. From then on: Tier 1 on each change, Tier 2 on each release, a claim only under 6.4.

The A/A pilot in step 4 is the single most useful check: if version 1.0.0 against itself shows a "15% difference", the protocol is measuring noise.

---

## Part 9. One-page checklist for a comparison

**Before**
- [ ] A and B are tagged versions with hashes; B's changelog states the change, the expected effect, the primary metric, the guardrails and the planned runs.
- [ ] Suite version fixed; dev and holdout lists fixed; no holdout transcript read since the last release.
- [ ] Model id and Claude Code version noted; the same for both arms.
- [ ] Replay image: toolchain from `rust-toolchain.toml`, pinned git version, fresh clone at each base commit, remotes and later refs removed, notebook trimmed.
- [ ] Oracle for each replay validated against the reference and a do-nothing run.
- [ ] Judge calibrated (at least 18 of 20 on the human-labelled set).
- [ ] Number of missions and repetitions written down (from the last pilot's SD).

**During**
- [ ] ABBA order per mission; pairs in the same day where possible.
- [ ] Each run's per-session minutes and tokens captured at completion into `run-N.json`.
- [ ] No edit to A, B, suite or oracle once runs start; any infrastructure failure is rerun, never counted as an agent failure, and noted.
- [ ] A pair is dropped if the model id differs between its two arms.

**After**
- [ ] Read the transcript of every failed or capped run before counting it.
- [ ] Compute per-mission d, the ratio and its 95% t interval; sign count; per-mission table.
- [ ] Guardrails: G1 oracle, G2 seeded recall (margin 10 points), G3 false blocks (margin 10 points), G5 rules 100%.
- [ ] Holdout agrees in direction.
- [ ] Rates in points with intervals; never a relative "% more reliable" without the base.
- [ ] Analyst pass: non-discriminating tasks, high-variance tasks, time/token trade-offs.
- [ ] Write the result into the changelog, in one sentence with interval, suite, n, model and harness; if no claim is supported, write "not detected" with the interval.
- [ ] Append the flow-log rows; schedule the escaped-defect review (K11) for 5 missions or 30 days later.
