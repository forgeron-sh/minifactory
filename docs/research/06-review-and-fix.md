# Track 6: review calibration and fix briefing

Scope: how the Minifactory `reviewer` should decide what blocks, how to prove a blocking finding, how to keep round 2+ reviews from widening, how to write the brief a fixer works from, and whether fix items should be batched in one agent, split across agents, or turned into separate missions.

All external content below is paraphrased. Clones live in `/home/claude/ext/track6/` (shallow, commit noted per source). Nothing in them was executed.

---

## 0. What the repository's own data says

Read: `work/FLOW.md`, `work/prompts/reviewer-light.md`, `work/prompts/reviewer-full.md`, `work/prompts/coder.md`, `work/decisions/DEC-0002`, `DEC-0004`, `DEC-0005`, `work/flow-log.md`, and the reviews and fix reports of MIS-0003, MIS-0005 and MIS-0009.

**The rule on paper is already narrow.** `reviewer-light.md` step 6 says only a finding that makes a checklist line false or breaks a `CLAUDE.md` rule blocks. The over-flagging does not come from that sentence. It comes from three other places:

1. **Universally quantified checklist lines plus an instruction to attack.** MIS-0005 line 3 reads "a misnamed ref, a symbolic ref and a nested name do not stop **any** board from reading". The full lane tells the reviewer to attack the invariants from a scratch crate. An "any" line has no end: each round found a new kind of symbolic ref that still breaks it.
   - Review 1: a symbolic ref travels through fetch and push. Reasonable block.
   - Review 2: a symbolic ref in `fixes/` that points at a mission, milestone or decision.
   - Review 3: a symbolic ref that points at a counter or a code branch.
   - Review 4: a commit whose `event.json` is a gitlink to a missing object, or a state that parses but does not validate. The reviewer itself calls these "crafted" and "less likely", yet blocks. A human then accepted them (NB-0021).
   Rounds 2 to 4 are the same finding, widened each time by the reviewer, not by the code. MIS-0005 took about 270 minutes, 4 reviews and 3 fix rounds.
2. **No realism test.** Nothing in the prompts asks who produces the bad input, or how. MIS-0003 review 2 blocks on a caller that implements a public trait to bypass a gate. The reviewer admits the CLI "will not do this by accident". Sealing the trait was cheap and probably right, but the reasoning given ("a guarantee that rests on future callers") would block almost anything.
3. **A bookkeeping gap treated as a code defect.** MIS-0009 was refused because the report did not yet give the 30-run count. That is a missing artefact, not a wrong program. It should be a `chore`: the orchestrator checks it, no fix round.

**What the blocks that clearly paid off look like.** MIS-0003 review 1: `append` writes states the board model refuses (a named invariant, reproduced), and a remote string reaching `git` as an option runs a shell command (security, reproduced with an observed side effect). Both pass any reasonable blocking test.

**The cost sits in the re-review, not the fix.** flow-log, MIS-0005: the resumed coder fixed in about 8 minutes per round, a fresh fixer in about 13. Out of about 270 minutes, the fixes are 25 to 40. The rest is review rounds that re-ran full attack campaigns (review 3 has a section "Re-running review 2's cases, and more").

**The adversarial work missed the realistic defect.** MIS-0008 passed a full-lane review at the first round. Its CI then failed on a push bug triggered by git 2.49 and later, which MIS-0009 found with CI as the reproduction. So the full lane found crafted-object variants but missed a defect that ordinary users would hit. Effort went to the unlikely cases.

**The flow's own metric rewards over-flagging.** FLOW.md "Measure": a lighter lane stays only if it finds as many blocking findings as the full one. A count of blocks with no check on whether they were worth it pushes reviewers to block more. Better measures: rounds per mission, blocks a human later overturned or accepted as is (false-block rate), and defects that escaped to CI or a later mission.

---

## 1. Sources

### 1.1 Google engineering practices, code review
- URL: https://google.github.io/eng-practices/review/reviewer/standard.html and `.../comments.html`, `.../pushback.html`
- GitHub: `google/eng-practices` @ `3bb3ec25`. Raw: https://raw.githubusercontent.com/google/eng-practices/3bb3ec25b3b0199f4940b1aa75f0ac5c5753301c/review/reviewer/standard.md (also `comments.md`, `pushback.md`)
- Reuse:
  - The senior principle: approve a change once it definitely improves the health of the code, even if it is not perfect. There is no perfect code, only better code.
  - Severity labels on comments: `Nit:`, `Optional:`/`Consider:`, `FYI:`. Without labels, authors read every comment as mandatory. That is exactly what happens when a reviewer has no "note" lane.
  - A reviewer can always say something could be better; if it is not important, label it so the author knows it is optional.
- Avoid / tension: `pushback.md` warns that "I'll clean it up later" usually never happens, so new complexity should be cleaned up before submission. For Minifactory this means a notebook note must not be a silent discard: it needs a status, a file link and an owner who reads it (DEC-0005 already requires the first two). It does not mean blocking on rare cases. Google's rule is about complexity the change itself adds, not edge cases an adversary could build.

### 1.2 Conventional Comments
- URL: https://conventionalcomments.org/
- Reuse: one label per comment (`issue`, `suggestion`, `question`, `nitpick`, `todo`, `chore`, `thought`, `note`, `praise`) plus a decoration `(blocking)` / `(non-blocking)` / `(if-minor)`. `nitpick`, `thought` and `note` are non-blocking by nature. `question` is the label to use when you are not sure a problem exists. `chore` is a process step to complete before acceptance, which fits MIS-0009's missing count.
- Avoid: a large set of custom decorations. The site itself advises keeping the set small.

### 1.3 Severity and priority taxonomies
- OpenAI Codex review rubric (P0 to P3), see 1.6.
- Chromium bug labels: https://www.chromium.org/for-testers/bug-reporting-guidelines/chromium-bug-labels. Pri-0 is the most urgent, Pri-3 the least, and a regression of something that worked should be Pri-1. Reuse: a regression is high priority by default. Avoid: Chromium gives almost no definition per level. Labels without definitions drift.
- Pull-request tools use Critical / Major / Minor / Trivial / Info (CodeRabbit, 1.9) and Critical / Important / Minor (superpowers, pr-review-toolkit).
- Reuse for Minifactory: drop the levels from the verdict. Keep two outcomes (`blocks` / `note`) and put a likelihood and impact on the note, so a later author can rank hardening work.

### 1.4 Anthropic `code-review` plugin for Claude Code
- GitHub: `anthropics/claude-plugins-official` @ `5cec6716`, `plugins/code-review/`. (The plugins moved out of `anthropics/claude-code`; its `plugins/README.md` says so.) Raw: https://raw.githubusercontent.com/anthropics/claude-plugins-official/5cec6716767283f4675a05f5f8855b5b49c81783/plugins/code-review/commands/code-review.md
- Reuse:
  - Pipeline: two agents check CLAUDE.md compliance and two look for bugs, in parallel. Then **one validation subagent per flagged issue** confirms it is real. Issues that fail validation are dropped. The README describes a 0 to 100 confidence score with a threshold of 80.
  - High-signal list: code that will not compile; code that gives wrong results whatever the input; a CLAUDE.md violation where you can quote the rule.
  - Do-not-flag list: pre-existing issues, pedantic nitpicks a senior engineer would not raise, linter-catchable issues, general quality concerns unless CLAUDE.md requires them, **issues that depend on specific inputs or state**, and anything you are not sure is real.
- Avoid: "depends on specific inputs" is too strict for a store whose missions are about bad inputs. Keep the idea, but make it "depends on inputs no realistic actor produces".

### 1.5 Anthropic `pr-review-toolkit` and `security-review`
- `pr-review-toolkit`: same repo, `plugins/pr-review-toolkit/agents/code-reviewer.md`. Raw: https://raw.githubusercontent.com/anthropics/claude-plugins-official/5cec6716767283f4675a05f5f8855b5b49c81783/plugins/pr-review-toolkit/agents/code-reviewer.md
  - Reuse: confidence bands (0-25 likely false or pre-existing, 26-50 nit, 51-75 valid but low impact, 76-90 important, 91-100 critical or explicit rule violation). Report only 80 and above. Filter hard: quality over quantity.
  - Avoid: specialist agents (comment analyzer, type design, simplifier) run on every change. That breadth is what produces noise. Minifactory's reviewer is one seat bound to a mission.
- `security-review`: `anthropics/claude-code-security-review` @ `0c6a49f1`, `claudecode/prompts.py` and `findings_filter.py`. Raw: https://raw.githubusercontent.com/anthropics/claude-code-security-review/0c6a49f1fa56a1d472575da86a94dbc1edb78eda/claudecode/prompts.py
  - Reuse: report only when more than 80% confident of actual exploitability. Each finding carries an `exploit_scenario`. Confidence below 0.7 is not reported. Hard exclusions: denial of service, resource exhaustion, rate limiting, missing validation on non-critical fields without a proven problem. A separate false-positive filtering pass runs after the scan.
  - The `exploit_scenario` field is the shape of the realism test Minifactory needs: who, through what path, with what effect.
  - Avoid: copying the exclusion list wholesale. For a store, resource exhaustion (a stuck lock) can be a real data-availability issue. Exclusions belong to the mission's threat model, not to a global list.

### 1.6 OpenAI Codex review rubric
- GitHub: `openai/codex` @ `f64f003d`, `codex-rs/prompts/templates/review/rubric.md`. Raw: https://raw.githubusercontent.com/openai/codex/f64f003d985ae59e82b4c63b37fe8c494d203ce9/codex-rs/prompts/templates/review/rubric.md
- Reuse, the most directly portable source. A bug worth flagging:
  - has a meaningful impact on accuracy, performance, security or maintainability;
  - is discrete and actionable;
  - does not demand more rigour than the rest of the codebase shows;
  - was introduced by the change (not pre-existing);
  - is one the author would likely fix if told;
  - does not rely on unstated assumptions about the codebase or intent;
  - is not speculation: you must name the other code that is provably affected;
  - is not an obvious intentional change.
  The comment must state the inputs or environment the bug needs, and must not overstate severity. P0 is reserved for issues that "do not depend on any assumptions about the inputs". The output ends with an overall "patch is correct / incorrect" verdict that ignores non-blocking issues. If no finding is something the author would definitely want fixed, output none.
- Avoid: P1 to P3 still get reported in the same list as P0. That is fine for a pull-request comment and wrong for a gate. In Minifactory, only the gate verdict is the review's output; the rest goes to the notebook.

### 1.7 Qodo PR-Agent
- GitHub: `qodo-ai/pr-agent` @ `48edc526`, `pr_agent/settings/pr_reviewer_prompts.toml`. Raw: https://raw.githubusercontent.com/qodo-ai/pr-agent/48edc526e369bc2dc8cd70992661d66a3977621e/pr_agent/settings/pr_reviewer_prompts.toml
- Reuse: be thorough on clear bugs and security even when the trigger is narrow (a useful counterweight: rarity alone is not a reason to drop a real bug). Do not speculate about breaking other code without naming the affected path. Flag a standards violation only when a rule explicitly covers the changed code, and name the rule's file. Say upfront when an issue only arises under specific inputs or environments.
- Avoid: the docstring, type-hint and style suggestions the tool can produce in other modes.

### 1.8 superpowers (obra)
- GitHub: `obra/superpowers` @ `22f0b463`. Raw base: https://raw.githubusercontent.com/obra/superpowers/22f0b463e7a5e579904dd6211a520321035526f7/skills/
  - `requesting-code-review/SKILL.md` and `code-reviewer.md`
  - `receiving-code-review/SKILL.md`
  - `subagent-driven-development/references/fix-loop.md`, `references/final-review.md`, `references/batching.md`, `re-review-prompt.md`, `task-reviewer-prompt.md`
  - design notes: `docs/superpowers/specs/2026-06-09-sdd-task-scoped-review-dispatch-design.md`
- Reuse:
  - **Severity calibration.** Not everything is Critical. "Important" means the task cannot be trusted until it is fixed. Minor findings never enter the fix loop; they go to a ledger that the final review triages.
  - **"Declined to judge" list.** The reviewer lists every behaviour it set aside as outside the spec, one line each. Nothing is dropped silently. This is the notebook lane.
  - **Scoped re-review.** The re-reviewer gives a verdict on each previous finding (addressed / not addressed) and inspects only the fix diff for new breakage. Anything outside the fix diff goes under out-of-scope observations, does not block and does not extend the loop.
  - **Fix loop.** Rounds 1 to 3 resume the original implementer, with the open findings verbatim. Rounds 4 and 5 send a fresh implementer on a more capable model. The reasoning: a loop that survives three resumes usually means the implementer cannot see its own problem. At the cap the coordinator adjudicates each open finding: reviewer wrong, real but nothing builds on it (park with a ruling), or real and load-bearing. Every ruling is written down.
  - **Batching evidence.** `final-review.md`: send ONE fix subagent with the complete findings list, not one fixer per finding, because per-finding fixers each rebuild context and rerun the suites, and in a real session that fix wave cost more than all the tasks combined. `batching.md`: batch small same-shape edits into one dispatch; reserve one dispatch per item for work that needs its own judgement, tests or review surface. The design note's cost runs also merged two per-task reviews into one, so that one fix dispatch handled both kinds of findings, and that beat the baseline on time, tokens and judged quality.
  - **Fixer evidence.** The fixer reruns the tests covering the amended code and appends command and output; the re-review starts only when those are present.
  - **Receiving review.** Verify each item against the codebase before implementing. Push back with technical reasoning. Clarify unclear items before starting any. Implement one item at a time and test each.
- Avoid: the general reviewer template's broad checklist (architecture, scalability, documentation, "edge cases handled?") on a task-scoped gate. Superpowers' own design note says that frame licensed branch-level breadth on a one-task diff and had to be replaced with a scope budget (inspect adjacent code only for a concrete risk you can name). Also note that a later superpowers note chose to keep full re-reviews at full reading breadth; its cost control was the test budget. Minifactory's data points the other way: its cost was new attacks, so scope the re-review.

### 1.9 CodeRabbit
- URL: https://docs.coderabbit.ai/configuration/guides/reduce-noise and https://docs.coderabbit.ai/pr-reviews/review-style
- Reuse: profiles. `quiet` posts only critical and major comments; `chill` (default) caps at 20 and collapses minor ones; `assertive` posts everything. Path instructions can limit comments to blocking issues such as bugs, security and data loss. The docs say instructions guide the model but do not enforce, so pair them with a structural control.
- Avoid: relying on prompt wording alone to suppress noise.

### 1.10 Greptile
- URL: https://greptile.com/blog/make-llms-shut-up
- Reuse, with numbers: at the start, about 19% of comments were good, 2% wrong and 79% nits (true but unimportant). Prompting reduced nits only by also reducing critical comments. Few-shot examples made things worse. An LLM-as-judge severity score from 1 to 10 was close to random. What worked was a team-specific filter: embed past comments, labelled by whether developers acted on them, and drop a new comment that resembles several rejected ones. The share of comments addressed rose from 19% to over 55%.
- Lesson for Minifactory: severity self-rating by the same model is weak. Use **structural** gates (evidence required, realistic-actor statement, scope) instead of asking the reviewer how severe it thinks its own finding is. The notebook, with statuses, is a crude version of Greptile's memory: a human-accepted risk (NB-0021) should prevent the same variant from blocking again.

### 1.11 Graphite (Diamond)
- URL: https://graphite.com/blog/problems-with-ai-code-review
- Reuse: when the model is asked to always produce a review, it invents concerns on clean code. Letting it report a concern only when warranted (function calling) cut the false-concern rate from about 9:1 to 1:1. The post marks these as older experiments.
- Lesson: "no blocking finding" must be an easy, legitimate output. The light prompt's "try to break the riskiest invariant" step is fine, but a failed attempt must be recorded as a positive result, not a prompt to keep looking.

### 1.12 Cursor Bugbot
- URL: https://cursor.com/blog/bugbot-learning, https://cursor.com/blog/bugbot-autofix
- Reuse: the metric. Resolution rate = share of flagged issues fixed before merge, judged by an LLM on public repositories. Bugbot went from 52% at launch to about 78%. In Cursor's own table, other tools range from about 31% to 63%. Bugbot learns rules from downvotes, replies and missed issues, and disables a rule that keeps drawing negative signal. Autofix spawns cloud agents; over 35% of its changes get merged.
- Lesson: the measure of a reviewer is the share of its findings that were worth acting on. Minifactory can compute the same: blocks that led to a fix the human kept, versus blocks the human accepted as is or that were reversed.
- Avoid: vendor tables are self-reported and measured by an LLM judge.

### 1.13 Studies
- **Automated Code Review In Practice** (ICSE SEIP 2025), https://arxiv.org/abs/2412.18531. Qodo PR-Agent deployed in an industrial setting. 73.8% of comments resolved, but average pull-request closure time rose from about 5h52 to 8h20. Developers cited faulty reviews, unnecessary corrections and irrelevant comments. Lesson: even a mostly-useful reviewer adds cycle time; every extra round must earn its cost.
- **SWR-Bench** (2025), https://arxiv.org/abs/2509.01494. On real pull requests, the best LLM review setups reach an F1 around 19 to 21%, and precision is the main limit (often under 17%). Of 100 analysed false positives, 48% came from missing context, 17% from over-sensitivity to changes, 16% from vague feedback. Tools find functional issues better than structural ones. Running the review several times and merging the results raised F1 by up to about 44%. Lesson: an unverified LLM finding is more likely wrong than right; require evidence.
- **SWE-Review** (2026), https://arxiv.org/abs/2607.06065. An agentic reviewer (Opus 4.6) on 1,384 PRs: 81.8% decision accuracy. Of false rejections, 44% came from misreading code and 26% from rejecting "non-standard but correct" solutions. Feedback quality matters: after one revision, resolve rate was 3% with no review, 8% with a bare decision, 21% with a diagnosis, 32% with an oracle review. Weak reviewers lowered results. Of false approvals, 82% mentioned passing tests, often AI-written tests that check the same assumptions as the patch. Lesson: a block must carry a diagnosis and a reproduction (that is what the fix brief is for), and a reviewer's "tests pass" is not proof either way.
- **How Many Tries Does It Take? Iterative self-repair** (2026), https://arxiv.org/abs/2604.10508. Two repair rounds capture 76 to 95% of the achievable gain. The first round gives the biggest jump. Several models gained nothing from round 4. Logic errors benefit least from extra rounds (about 45% repaired versus 77% for name errors). Lesson: the cap of 3 is generous; a logic defect still open after 2 rounds needs a different approach (fresh fixer, stronger model, or a human), not round 3 of the same.
- **Cross-model code review** (2026), https://arxiv.org/abs/2607.21656. Exploratory, 116 tasks, one review pass. A review helped weaker drafts. On strong drafts it gained nothing (same model) or caused regressions (other model, 11% of tasks broken). Lesson: review is not free even when it changes code; a reviewer that pushes changes onto correct work can make it worse.
- **What makes a good bug report?** (Bettenburg, Zimmermann et al., FSE 2008), https://www.st.cs.uni-saarland.de/softevo/bugreports.php. Survey of 156 developers: steps to reproduce and stack traces are what they want most. Inaccurate steps and incomplete information are the biggest hurdles. Lesson: every fix item carries a reproduction that the fixer can rerun.
- Google AutoCommenter (2024), https://arxiv.org/abs/2405.13565. Deployed to tens of thousands of developers for best-practice comments. The abstract gives no precision figures; I could not read the full lessons section. Cited only as evidence that large deployments restrict automated comments to a narrow, curated set of rules.

### 1.14 Triage vocabulary and risk acceptance
- Mozilla Bugzilla statuses: https://wiki.mozilla.org/BMO/UserGuide/BugStatuses. FIXED; INVALID (not a bug); WONTFIX (a real defect that will not be fixed); DUPLICATE; WORKSFORME (cannot reproduce); INCOMPLETE (too vague, no reproduction steps).
  - Reuse: the reviewer's own findings should land in the same buckets. A claim the reviewer could not reproduce is WORKSFORME / INCOMPLETE and must not block. A real defect the human chooses not to fix is WONTFIX, which is what NB-0021 is.
- OWASP Risk Rating: https://wiki.owasp.org/index.php/OWASP_Risk_Rating. Risk = likelihood times impact, each rated low / medium / high, combined in a 3x3 matrix (high-high is critical, low-low is a note). Not every risk is worth a control: the page's example is spending 100,000 to prevent 2,000 a year of fraud. Indirect costs (reputation) count.
  - Reuse: put likelihood and impact on notebook notes, and allow "accepted" with a named human and a reason.
- Risk acceptance records in vulnerability management (e.g. https://docs.sysdig.com/en/sysdig-secure/vulnerabilities/accepted-risk/) add an owner, a reason and an expiry or review date. Reuse: "accepted until X changes" (for example "until the store accepts refs from untrusted remotes").

### 1.15 Agent orchestration practice
- Addy Osmani, "The Code Agent Orchestra": https://addyosmani.com/blog/code-agent-orchestra/. One concern and one file owner per agent; small bounded tasks with pass/fail criteria; hard limits on iterations, time and tokens; an agent stuck three times on the same error is killed and the task reassigned to a fresh one; parallel agents on the same files conflict, so each gets its own worktree and files. Lesson: parallel per-fix agents only make sense when fixes touch disjoint files.

---

## 2. Synthesis

### 2.1 The blocking test

A finding **blocks** only if it passes all four gates. Otherwise it is a note.

**Gate 1, category.** It is one of:
- **B1, mission line.** It makes a line of the mission false: objective, a milestone's stated result, a checklist line, or `touches`. Quote the line.
- **B2, project rule.** It breaks a rule of `CLAUDE.md` or of an accepted decision the mission lists. Quote the rule.
- **B3, wrong result.** The code returns a wrong result, panics, hangs or loses or corrupts data on an input that a realistic actor produces (gate 3).
- **B4, security.** An input that crosses a trust boundary existing today reaches a dangerous operation: command execution, path escape, secret exposure, writing what the model refuses.

A missing artefact the mission requires (a count in the report, a commit order) is a **chore**. The reviewer lists it, the coder completes it, and the orchestrator checks it. No fix round and no re-review. (MIS-0009.)

**Gate 2, evidence.** The reviewer ran something at the reviewed commit and shows the output:
- for B3 and B4: a failing test or a reproduction command, with the exact output, at the reviewed commit;
- for B1 and B2: the quoted line, the file and line of the code, and for a behavioural line, a reproduction too.
No reproduction, no block. "By reading only" findings are notes, labelled `question`. This kills invented issues: SWR-Bench and SWE-Review show that LLM findings are wrong more often than right without verification, and the Anthropic plugin uses a separate validation step for the same reason.

**Gate 3, realistic actor.** The reviewer names who produces the triggering input and through which path, in one sentence. Grade the path:
- **normal**: the CLI, the documented API or the model used as intended, a normal git operation (push, fetch, clone), a crash or Ctrl-C, a concurrent run, a supported tool version;
- **plausible misuse**: a human hand-editing a file or a ref with ordinary git commands, a typo, a configuration value the docs allow;
- **crafted**: an object built byte by byte, a gitlink to a missing object, a caller implementing a sealed-in-spirit trait, an attacker who already has write access to the repository.
Normal and plausible misuse can block. Crafted blocks **only** if the mission names that adversary (its threat model or its checklist line names the input class) or the finding is B4 across a real trust boundary. Otherwise it is a note with likelihood `low`.

**Gate 4, in scope.** The defect is introduced or touched by this mission, and the fix fits within the mission's `touches`. A pre-existing defect is a note, even when serious (and if serious, the note proposes a mission). A fix that needs files outside `touches`, or a new decision, stops the loop and goes to the human.

**Universal checklist lines.** When a checklist line says "any" or "never", the reviewer reads it over the input classes the mission names (its milestones and tests), plus normal and plausible-misuse inputs. A variant outside those classes is a note that says "line N, read literally, is false for <input>". The human then decides whether it matters. The longer-term fix is upstream: mission authors write the input domain into such lines ("for refs produced by the CLI, by git push and fetch, and by `git symbolic-ref`"). That is the author's skill, not the reviewer's; flagged here because MIS-0005's three extra rounds came from it.

### 2.2 Likelihood and cost of fix

The reviewer does not do cost-benefit math to decide a block. The four gates are binary on purpose: severity self-rating by the model is unreliable (Greptile found an LLM's 1 to 10 severity score close to random). Likelihood and impact go on **notes**, to help a later author rank hardening work:

| Impact \ Likelihood | low (crafted) | medium (plausible misuse) | high (normal use) |
| --- | --- | --- | --- |
| high (data loss, security, stuck store) | note, propose hardening | block if in scope | block |
| medium (wrong result, misleading report) | note | note, or block if it makes a mission line false | block |
| low (message, naming, cost) | note | note | note |

Cost of fix only matters in one direction: a cheap, in-scope fix does **not** turn a note into a block. If the reviewer thinks it is cheap, it says so in the note ("one line in `transport.rs`"), and the human or the next author can bundle it. Blocking because a fix is cheap is how the loop gets long: each block costs a full review round (about 40 to 60 minutes in MIS-0005), however small the fix.

### 2.3 Re-review after a fix round

The round-N reviewer's standard is the **fix brief**, not the mission re-read from scratch:
1. For each fix item, run its proof of done at the new head. Verdict per item: `fixed` / `not fixed`, with output.
2. Run fmt, clippy and the tests. Check that the fix commits stay within the items' scope and the mission's touches, and that no assertion was weakened.
3. Look at the **fix diff only** for regressions. A new problem *inside the fix diff* that passes the blocking test blocks.
4. Anything else (code the fix did not touch, a new variant of an item the proof of done covers, a further attack idea) is a note. It does not extend the loop.

A new variant of a fixed item is not "the item not fixed". If the item's proof of done passes, the item is fixed. The variant is a new finding and must pass the blocking test on its own. Applied to MIS-0005: review 2's cross-type symbolic ref is arguably plausible misuse inside line 3 (a block in round 1 would have caught it if the round-1 brief had named "symbolic refs to any target" in its proof of done). Reviews 3 and 4 would have been notes, and the mission would have ended after round 2.

The round-1 reviewer has a matching duty: give each item a proof of done wide enough to cover the input class, so round 2 has nothing left to widen.

### 2.4 The fix brief

The reviewer, when it refuses, writes `fix-brief.md` (round N) next to `review.md`. It is a small mission for the fixer: a list of items, each with:

| Field | Content |
| --- | --- |
| `id` | `FIX-<round>.<n>`, stable across rounds |
| `blocks because` | B1 to B4, and the quoted mission line or rule |
| `evidence` | the reviewed commit, the reproduction command or failing test, and the observed output (trimmed) |
| `expected` | the behaviour after the fix, in one testable sentence |
| `scope` | files the fix may touch (a subset of the mission's touches) |
| `proof of done` | the test(s) to add, written first, that fail at the reviewed commit and pass after; and the commands the re-reviewer will run |
| `non-goals` | variants explicitly left out, each pointing to a note (`NB-…`) |
| `depends on` | other items, if any |

Plus, at the top: reviewed commit, round number and rounds left, items in suggested order, and a line saying everything not in the brief is a note and is not to be touched.

This follows what bug-report research says developers need most (reproduction, observed versus expected), what SWE-Review measured (a diagnosis lifts the fix rate far more than a bare refusal), and what MIS-0005's reviews already did informally under "What the fixer must change".

### 2.5 Batching: one agent for the round, several agents, or several missions?

**Evidence:**
- flow-log, MIS-0005: the resumed coder fixed in about 8 minutes per round, a fresh fixer in about 13. Context reuse is about 40% faster on the fix itself.
- The same mission: fixes were 25 to 40 minutes of about 270. The cost per round is the **review**, not the fix. Anything that multiplies reviews multiplies cost.
- superpowers: one fixer with the complete findings list, not one per finding. In a real session, per-finding fixers each rebuilt context and reran suites, and their fix wave cost more than all the tasks combined. Resume the implementer for rounds 1 to 3; bring in a fresh, stronger implementer only when a loop survives three resumes. Batch same-shape edits; one dispatch per item only for work that needs its own judgement, tests and review surface.
- Iterative self-repair study: most of the gain comes in one or two rounds; logic errors gain least from more rounds of the same.
- Orchestration practice: parallel agents need disjoint files, else they conflict; a stuck agent is replaced, not retried.
- DEC-0002 (accepted): the fixer works the list one item at a time, with milestone-like progress. DEC-0004's mission drive already has `fixes/<round>/`.
- Observed blocking counts per round: 1 or 2. With a tighter blocking test, a round rarely has more than three items.

**Answer:**
1. **Default: one agent per round, items in sequence.** The resumed coder takes the whole brief, works the items one at a time in the brief's order, tests first per item, with each item's progress recorded in `fixes/<round>/<item>/`. One scoped re-review per round. This is proportionate: one context load, one review, and per-item tracking gives the same visibility as separate agents.
2. **One agent per item: only by exception.** Use it when items are large, independent and touch disjoint files, so they can run in parallel worktrees. Even then, keep one re-review for the round. With 1 or 2 blocking items per round, this case will be rare. Never use it by default: each agent rebuilds the context the coder already has and runs the suites again.
3. **A fresh fixer: as escalation, not as default.** If an item is still `not fixed` after two rounds, the next round gives that item to a fresh fixer on a stronger model, with the brief and the previous fix reports. This matches superpowers' escalation and the repair study's plateau. It also aligns the full lane with the light lane's resume rule, where FLOW.md currently sends the full lane to a new fixer every time.
4. **Separate missions: for notes, never for blockers.** A blocker means the mission's own result is not true yet; splitting it out would merge work the reviewer refused, or leave the mission blocked on another mission with its own human gate. Notes are different: a later author groups related notes (by file or invariant) into a hardening mission, which the human validates like any other. A blocker whose fix needs files outside the touches or a new decision is the one case for a human: widen the mission, or accept the risk and open a hardening mission (what NB-0021 did, after three rounds instead of one).

Things to watch when adopting this, all decisions for a human, not for this track: FLOW.md's full lane says "a fixer session" each round; DEC-0002 names a separate `fixer` role so logs show who corrects (a resumed coder can still log as `fixer` for the round); DEC-0005 lists three note statuses (`open`, `fixed`, `obsolete`), and "accepted as is" (NB-0021) has no status of its own. The template below puts it in a separate `disposition` field rather than inventing a status.

### 2.6 Measuring whether the reviewer is calibrated

Replace "finds as many blocking findings" with, per mission:
- rounds and minutes;
- blocks kept (the human merged the fix) versus blocks overturned or accepted as is (false-block rate; NB-0021's round counts as one);
- defects that escaped to CI or a later mission (MIS-0009's push bug escaped MIS-0008's full review);
- notes later promoted to a hardening mission (are notes being read?).

---

## 3. Draft skills

These are drafts for the main session to adapt. They assume the prompts and drives described in FLOW.md and DEC-0004/0005.

### 3.1 `review-mission`

```markdown
---
name: review-mission
description: Judge a coder's (or fixer's) work against a validated Minifactory mission. Use when launched as the reviewer of a mission. Produces review.md with a verdict, and fix-brief.md when the verdict is not valid. Never edits code.
---

# Review a mission

You decide one thing: is the mission's result true at this commit? Everything
else you notice is useful, and it goes to the notebook, not into the verdict.

## Read
1. `CLAUDE.md`, the mission (objective, milestones, checklist, touches,
   lane), the coder's `report.md`, and, after a fix round, the previous
   `fix-brief.md` and the fixer's `fix-round-N.md`.
2. The notebook notes the mission names. A note with disposition `accepted`
   is a human decision: do not block on it or on a variant of it.

## Check
3. Run fmt, clippy and the tests. Record exact results and counts.
4. For each checklist line, name the test that makes it true. A line with no
   test, or a test that cannot fail, is a finding (B1).
5. Check touches, test-before-code order, dependencies, weakened assertions.
6. Try to break the one or two riskiest invariants the mission names, with
   inputs from the classes the mission names plus normal use and plausible
   misuse. A failed attempt is a result: record it and move on. Do not keep
   searching for an input that works.

## Decide what blocks
A finding blocks only if all four hold. Otherwise it is a note.
- **Category.** B1 it makes a mission line false (quote it). B2 it breaks a
  CLAUDE.md rule or an accepted decision the mission lists (quote it). B3 a
  wrong result, panic, hang, or lost or corrupt data. B4 an input crossing a
  real trust boundary reaches a dangerous operation.
- **Evidence.** You ran a failing test or a reproduction at the reviewed
  commit and you show the output. Read-only suspicion is a `question` note.
- **Realistic actor.** In one sentence: who produces the input, through what
  path. normal use or plausible misuse can block. A crafted input blocks only
  if the mission names that adversary or it is B4.
- **In scope.** Introduced or touched by this mission, fixable within
  touches. A pre-existing defect is a note. A fix outside touches or needing
  a decision: verdict `not valid, needs a human`, no fix brief.

A missing artefact the mission asks for (a count, a section of the report) is
a `chore`: list it, it does not start a fix round.

A checklist line that says "any" or "never" is read over the input classes
the mission names. A variant outside them is a note saying which line, read
literally, is false and for what input. The human decides.

## After a fix round (round 2 and later)
Your standard is the previous `fix-brief.md`.
- Run each item's proof of done. Verdict per item: fixed / not fixed, with
  output.
- Inspect the fix diff only. A new problem inside it that passes the
  blocking test blocks.
- A new variant of a fixed item is a new finding; it blocks only if it passes
  the blocking test on its own. Everything outside the fix diff is a note.
  It never extends the loop.

## Write
`review.md`, first screen: verdict (`valid`, `not valid`, or
`not valid, needs a human`), blocking findings, chores. Then command
results, the checklist table, what you tried to break and what happened.
Then "Notes for the notebook": one entry per note, in the note template.

If not valid: write `fix-brief.md` with the `write-fix-brief` skill.
```

### 3.2 `write-fix-brief`

```markdown
---
name: write-fix-brief
description: Turn a reviewer's blocking findings into a fix brief: a short list of fix items, each with evidence, expected behaviour, scope, proof of done and non-goals. Use when a review's verdict is not valid.
---

# Write a fix brief

The fix brief is a small mission for the fixer. Only blocking findings enter
it. It is the standard of the next review, so make it complete: what is not
in it will not be checked, and what is in it will be.

## Header
- Mission, reviewed commit, round N of 3, rounds left.
- Order of items (dependencies first, then smallest).
- One line: everything not listed here is a note in the notebook; do not
  touch it in this round.

## One section per item

### FIX-<round>.<n>: <imperative title, under 80 characters>
- **Blocks because:** B1/B2/B3/B4, with the quoted mission line or rule.
- **Evidence:** at `<commit>`: the command or failing test, and the observed
  output, trimmed to the lines that show the defect.
- **Actor:** who produces the input and through what path.
- **Expected:** the behaviour after the fix, in one testable sentence.
- **Scope:** files this item may touch (within the mission's touches).
- **Proof of done:** the tests to write first, which fail at `<commit>` and
  pass after, covering the whole input class named in Expected (not only the
  one input you tried). The commands the re-reviewer will run.
- **Non-goals:** variants left out on purpose, each with its note id.
- **Depends on:** other items, if any.

## Rules
- Describe the defect and the expected behaviour. A suggested approach is
  optional and marked as a suggestion; the fixer owns the design.
- Make the proof of done wide enough to cover the input class. If you only
  test the one input you found, round 2 will find its neighbour.
- One item per defect. Two symptoms with one cause are one item.
- If an item would need files outside touches or a new decision, it does
  not go in the brief: the verdict is "needs a human".
```

### 3.3 `apply-fixes`

```markdown
---
name: apply-fixes
description: Work a fix brief as the fixer (usually the resumed coder of the mission). Use when a review returns not valid with a fix-brief.md.
---

# Apply fixes

## Before starting
1. Read `fix-brief.md` whole. If any item is unclear, or its evidence does
   not reproduce at the reviewed commit, stop and say which, before fixing
   anything: items can be linked.
2. If an item looks wrong (the code is right, or the expected behaviour
   contradicts the mission or a decision), say so with technical reasons in
   `fix-round-N.md` and do not implement it. The human rules.

## For each item, in the brief's order
3. Write the proof-of-done tests first and commit them. Check that they fail
   at the reviewed commit, and say so.
4. Fix within the item's scope. Commit. Never weaken an existing assertion.
5. Run the item's tests and the crate's tests. Record command and output
   in the item's progress folder (`fixes/<round>/<item>/`).

## Stay in the brief
- Do not fix notes, even easy ones. Propose them as findings in your drive.
- A change outside the items' scope is a reason to stop and report, not to
  proceed quietly.

## At the end
6. fmt, clippy, tests. Write `fix-round-N.md`: per item, what was wrong,
   what changed, the tests and their before/after results. Then anything you
   noticed, as findings for the reviewer to triage.

## Escalation (orchestrator)
- One agent works all items of a round, in sequence. Use parallel agents
  only for large items on disjoint files.
- Resume the coder for rounds 1 and 2. An item still not fixed after two
  rounds goes, in round 3, to a fresh fixer on a stronger model, with the
  brief and the previous fix reports.
- After round 3, the mission goes to `problem` and a human decides
  (DEC-0002).
```

### 3.4 Notebook note template

Matches the existing NB front matter (`id`, `status`, `source`, `file`, `commit`) and adds triage fields. `status` keeps DEC-0005's three values; whether a human-accepted risk needs its own status is a decision for a human, so it sits in `disposition` here.

```markdown
+++
id = "NB-XXXX"
status = "open"                 # open | fixed | obsolete (DEC-0005)
source = "MIS-XXXX review N"
file = "crates/<crate>/src/<file>.rs"
commit = "<short sha>"
kind = "defect"                 # defect | risk | trap | question | design
likelihood = "low"              # high: normal use | medium: plausible misuse | low: crafted input
impact = "medium"               # high: data loss, security, stuck store | medium: wrong result | low: message, cost
evidence = "reproduced"         # reproduced | read only
disposition = "none"            # none | hardening proposed | accepted (by whom, why, until what)
+++

<One paragraph. What happens, for which input, produced by whom through
what path. If reproduced: the command or test and the observed output, in a
line or two. Why it does not block this mission (which gate it fails).>

<One line: what a later mission would do about it, and roughly how big it is
("one line in transport.rs", "a classification pass over all refs").>
```
