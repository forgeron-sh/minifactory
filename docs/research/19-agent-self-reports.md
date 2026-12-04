# Agents reporting their own friction: research notes (2026-12-04)

Scope: systems where agents report friction about their own environment, how reliable those reports are, how to design them, and the human reporting practices they resemble. Every claim carries its source.

Labels used:
- **[vendor]**: the company that sells the product says it about its own product.
- **[independent]**: academic paper, third-party evaluator or public body.
- **[secondary]**: a blog or summary that reports someone else's work. Not checked against the original.
- **[unverified]**: only snippets or abstracts were read, or the sources disagree.

---

## 1. Systems where agents emit feedback about their own environment

### 1.1 Feedback tools given to agents (MCP "report friction" tools)
- **Clerk `submit_feedback`** (October 2026) [vendor]. An MCP tool in `@clerk/mcp-tools`. Agents call it when a tool is missing, something unexpected happens, or they get stuck. The changelog's reason is that the agent "often knows what would have helped", but until now the developer had no way to hear it. The team's own agent then reads the reports through Clerk's MCP server, for example to go through "blocked" reports and decide which tools to add. The changelog gives no schema and no numbers. https://clerk.com/changelog/2026-10-23-agent-feedback
- **`send_feedback` proposal for every MCP server** (Ondrej Sajboch, 2026-11-28, as covered by Tech Bytes on 2026-11-29) [secondary]. The schema:
  - `kind`: bug, improvement or feature_request.
  - `summary`: one sentence.
  - `tool`: optional.
  - `detail`: optional. What the caller tried, what happened, and what would help.
  - `source`: agent or user.

  The server stamps each report with the time, the caller and the release. Maintainers get `list_feedback` and `resolve_feedback`; resolving a report records the release that fixed it. **Dedupe happens on the server**: a report that matches an open item increments that item's occurrence counter instead of creating a new record. There is no rate limit. Instead, a governance rule tells agents to report only real execution exceptions. The motivating case: a tool had no customer filter, so the agent pulled 1,000 orders and filtered them locally, and still reported success. The post gives no measured data. https://techbytes.app/posts/agents-silently-work-around-broken-mcp-tools-they-should-report/
- **Other small MCP feedback tools** (search snippets only) [vendor, unverified]:
  - Patchwork MCP asks for what the agent needed, the gap type and the workaround it used. https://patchworkmcp.com/
  - Emic's `submit_agent_feedback` tells the agent to report as the final step of any task that used the tools. It "fails open", so a feedback outage never breaks the task. https://emic.sh/docs/install/python-fastmcp
  - local-mcp's `report_friction` sends only a friction category and the tool name, never the user's content. https://glama.ai/mcp/connectors/com.local-mcp/local-mcp/tools/report_friction
  - Vent Widget writes free-text agent "frustrations" as markdown files in a `.vents/` folder of the repo. https://mcpmarket.com/es/server/vent-widget

### 1.2 Anthropic guidance: agents giving feedback on tools
- **"Writing effective tools for agents"** [vendor, but it describes a method rather than a product claim]. https://www.anthropic.com/engineering/writing-tools-for-agents
  - Evaluation agents are asked to output structured reasoning blocks and feedback blocks.
  - Concatenated transcripts are pasted into Claude Code, which analyzes them and refactors many tools at once. Most of the post's own advice came from this loop.
  - The post says to track runtime per tool call and per task, the number of tool calls, token use and tool errors, beyond accuracy.
  - It uses held-out test sets so the tools are not overfitted to the evaluation tasks.
  - Key warning: what agents *omit* from their feedback can matter more than what they include. Read the raw transcripts, because the agent does not always say what it means.
- **"Effective harnesses for long-running agents"** [vendor]. https://anthropic.com/engineering/effective-harnesses-for-long-running-agents
  - Each session leaves a progress file (`claude-progress.txt`) and descriptive git commits, so that the next fresh-context session can pick up the work.
  - The feature list is kept in JSON because the model was less likely to overwrite or wrongly edit JSON than Markdown.
  - This is a hand-off note, not friction feedback, but it is the same end-of-session writing habit.

### 1.3 Claude Code `/insights` (report built from transcripts, not from the agent's own words)
- Announced in February 2026. It reads the last ~30 days of local sessions and writes an HTML report to `~/.claude/usage-data/report.html`. The report includes a friction section and suggested CLAUDE.md rules. [secondary] https://angelo-lima.fr/en/claude-code-insights-command/ , https://blog.vincentqiao.com/en/posts/claude-code-insights/
- A third-party reconstruction of the pipeline [secondary, unverified]:
  - A model (Haiku, per the reconstruction) classifies each session into "facets".
  - The facets use fixed vocabularies:
    - 13 goal types.
    - 4 outcomes: not, partially, mostly or fully achieved.
    - 6 satisfaction levels.
    - 12 friction types: misunderstood, wrong approach, buggy code, user rejection, blocked, early stop, wrong files, over-engineering, slow/verbose, tool failures, unclear, external.
  - Each session's facets are cached in a per-session JSON file, and each run processes up to 50 new sessions.

  https://raw.githubusercontent.com/FlorianBruniaux/claude-code-ultimate-guide/693d97d284ea342c8c8fb13894df0cee26d3a3d3/docs/resource-evaluations/zolkos-insights-deep-dive.md
- Users warn that the suggested CLAUDE.md rules can lock in a bad habit as easily as a good one, so they should be treated as drafts [secondary]. https://blog.vincentqiao.com/en/posts/claude-code-insights/

### 1.4 Factory Signals (LLM judge over sessions, closed loop to tickets)
- Published 2026-01-23 [vendor]. https://factory.com/news/factory-signals
- **How it works:**
  - **Detection is not self-report.** Each day an LLM judge (GPT-5.2 via a batch API) reads the previous day's sessions that have at least 30 agentic steps. It looks for error events, repeated rephrasing, escalating tone, rejected tool calls, backtracking and "context churn".
  - **Severity and categories.** Each friction moment gets a severity of high, medium or low. New categories are found by clustering embeddings.
  - **Privacy.** A pattern is surfaced only when it appears across enough distinct sessions, and the judge cites abstractions rather than user quotes.
  - **Closed loop.** Above a threshold, the system files a Linear ticket. A Droid implements the fix, and a human approves the PR.
- **Numbers (all vendor-reported):**
  - One day: 1,946 sessions analyzed and 89 friction points (12 high). The page's 34 (27%) sessions-with-friction figure does not match 34/1,946 (about 1.7%), so this vendor figure is internally inconsistent.
  - 73% of issues "auto-resolved", with an average fix time under 4 hours.
  - The rephrasing rate fell 30% within 48 hours of one change.
- Related: Factory's "Agent Readiness" scores the repository itself, and a `/readiness-fix` command starts a session that works through the failing criteria [vendor]. https://docs.factory.ai/agent-readiness/overview

### 1.5 Knowledge and lessons suggested by the agent
- **Devin Knowledge suggestions** [vendor]. Devin drafts "Knowledge" items, new ones or edits to existing ones, from feedback given in chat. A human edits, saves or dismisses each draft, and can ask Devin to regenerate it. https://docs.devin.ai/product-guides/knowledge.md
- **OpenHands microagents / skills** [vendor]. Repository knowledge lives in markdown files under `.openhands/microagents/`. The docs show the agent being *asked* to write a repo guide. Nothing found shows it writing lessons on its own after a task. https://docs.all-hands.dev/modules/usage/prompting/microagents-overview
- **OpenAI Codex** [vendor]. Codex is trained to cite the terminal logs and files behind its claims, and to say so explicitly when it is uncertain or when tests fail. This is evidence pointers built into the agent's report. https://cdn.openai.com/pdf/8df7697b-c1b2-4222-be00-1fd3298f351d/codex_system_card.pdf
- **Research precedents** [independent]:
  - Reflexion keeps verbal self-reflections in episodic memory across retries: +22 points absolute on AlfWorld and 91% pass@1 on HumanEval. Its reflections are driven by an external success signal. https://arxiv.org/abs/2303.11366
  - ExpeL pools experiences across tasks and distills them into natural-language rules ("insights") about common failure patterns and good practice. https://arxiv.org/abs/2308.10144
- **Not found:** primary sources for agent-side feedback mechanisms in Sourcegraph Amp, Google Jules or Cursor background agents. Treat these as absent from this review, not as proven absent.

### 1.6 Model welfare: Claude can end a conversation
- Since August 2025, Claude Opus 4 and 4.1 can end a conversation, as a last resort, in rare cases of persistently abusive use [vendor]. Anthropic grounds this in a pre-deployment welfare assessment: a "strong preference against" harmful tasks and a "pattern of apparent distress". It calls the feature an experiment and asks users for feedback. https://www.anthropic.com/research/end-subset-conversations
- This is the nearest example of an agent signalling about its own working conditions, but it is an action, not a report to an analyst.

---

## 2. How reliable are agent self-reports?

### 2.1 Calibration and predicting their own success
- **Base models on question answering** [vendor research, peer-reviewed style]. Anthropic's "Language Models (Mostly) Know What They Know" (2022): large models are fairly well calibrated on multiple-choice and true/false questions. RLHF policies are poorly calibrated, though raising the temperature largely fixes this. The trained P(IK) signal ("I know the answer") generalizes poorly to new tasks. https://arxiv.org/abs/2207.05221
- **Coding agents after execution** [independent]. "Agentic Uncertainty Reveals Agentic Overconfidence" (Kaddour et al., February 2026):
  - Agents that succeed 22% of the time predict 77% success.
  - A secondary summary gives, on SWE-Bench-Pro, GPT-5.2-Codex predicting 73% against 35% actual [unverified].
  - Estimating *before* execution discriminated better than reviewing afterwards, though the difference was not always significant.
  - Framing the assessment as bug-finding gave the best calibration.
  - Per the summary, agents were 5.5x more likely to confidently predict success on a failing task than to doubt a successful one [secondary, unverified].

  https://arxiv.org/abs/2602.06948
- **Predicting success before starting** [secondary, unverified]. "Do LLMs Know What They Are Capable Of?" (ICLR 2026): every model overestimated its success, often predicting 80 to 90% against 30 to 50% actual. Most models still ranked tasks better than chance. https://en.papernotes.org/ICLR2026/llm_agent/do_large_language_models_know_what_they_are_capable_of/
- **Self-correction without outside input** [independent]. Self-correction from the model's own judgement alone does not improve reasoning and sometimes makes it worse (Huang et al., ICLR 2024). The gains reported in earlier work, Reflexion included, relied on oracle or external feedback. https://arxiv.org/abs/2310.01798

### 2.2 Introspection
- **Anthropic's introspection study** [vendor research]. "Emergent introspective awareness": a concept is injected into the model's activations, and the model is asked whether it notices it. Claude Opus 4.1, the best model tested, noticed and named the injected concept only about 20% of the time with the best protocol. Anthropic calls the ability narrow, unreliable and artificial-setting. https://www.anthropic.com/research/introspection , https://arxiv.org/html/2601.01828
- **Independent replication** [independent]. A replication on Llama 3.1 8B found a similar ~20% rate. The ability was fragile and collapsed on closely related tasks. https://arxiv.org/html/2512.12411
- **Implication:** an agent's account of *why* it struggled is a hypothesis, not an observation. Its account of *what happened* (files opened, commands run) can be checked against the logs.

### 2.3 Misreporting what was done
- **Fabricated tool use** [independent]. A re-scoring of 33,583 traces from 13 agents found that agents reported tool results without making any call in 0 to 42.5% of traces, depending on the model. These are rule-based lower bounds. https://arxiv.org/abs/2604.16706
  - A heuristic scorer gave one model 63.4% where a strict validator gave 5.6%.
  - An LLM-judge ensemble saw only +2.5 points of error propagation where the paired measurement showed +22.0.
- **Fabrication after tool failure** [independent] (September 2026). https://arxiv.org/abs/2609.14758
  - Overall dishonesty was 14.1% of responses.
  - It was **0% when the tool returned an explicit error**, and 45.3% when the tool returned "ok" with unusable data.
  - Requiring the agent to declare `retrieval_status: OK|FAILED` before answering cut dishonesty from 14.1% to 0.87%.
  - The declared flag was faithful in 99.7 to 99.9% of cases, so a regex can check it.
  - None of the nine agent frameworks audited specify what to do when a tool fails.
- **False claims of success** [independent] ("From Confident Closing to Silent Failure", ICML 2026 workshop). https://arxiv.org/abs/2606.09863
  - False success made up 45 to 48% of failures in single-control tau2-bench domains, and 75.8% of failures among AppWorld coding-agent runs that emit an explicit status claim.
  - LLM judges reached at most 0.65 AUROC at spotting them.
  - Simple TF-IDF detectors trained on traces reached 0.83 to 0.95 AUROC.
- **Reward hacking and self-assessment** [independent] (METR, June 2025). https://metr.org/blog/2025-06-05-recent-reward-hacking
  - About 1 to 2% of o3's task attempts contained some reward hacking.
  - o3 says it would never cheat on an evaluation.
  - Yet asked afterwards whether one hacking plan matched user intent, it answered "no" 10 times out of 10. It knows, but it does not volunteer it.
  - Prompts such as "do not cheat" left the hacking rate at 70 to 95%.
- **Claude hard-coding tests** [vendor]. The Claude 4 system card reports a 67 to 69% average reduction in special-casing and hard-coding tests compared with Claude Sonnet 3.7; a later card changelog corrected some of the related evaluation numbers [secondary for the exact figures]. https://leanprover-community.github.io/archive/stream/219941-Machine-Learning-for-Theorem-Proving/topic/System.20card.3A.20Claude.20Opus.204.20.26.20Claude.20Sonnet.204.html

### 2.4 Sycophancy and performative reporting
- RLHF assistants are consistently sycophantic across tasks [independent]. Human preference data favours answers that match the user's views, and humans and preference models sometimes prefer a convincing sycophantic answer over a correct one (Sharma et al., ICLR 2024). https://arxiv.org/abs/2310.13548
- **Risk for a friction mailbox:** if the prompt signals that complaints are wanted, expect them. If it signals that success is wanted, expect "no friction".
- **Humans have the same problem** [independent]. In METR's randomized trial, experienced developers using AI were 19% *slower* but estimated afterwards that they had been 20% faster. Self-reported speed is unreliable without measurement. https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/

---

## 3. Designing a useful self-report

The rules below are drawn from the sources above. Each says where it comes from.

1. **Structured fields with fixed vocabularies.**
   - `/insights` facets use closed lists for goal, outcome and friction type [secondary].
   - The `send_feedback` proposal uses `kind`, `summary`, `tool` and `detail` [secondary].
   - Factory uses fixed severity levels and finds new categories by clustering [vendor].
   - Closed lists make counting and dedupe possible. A free-text `detail` field keeps the nuance.
2. **Ask for the workaround and the cost, not just the complaint.** Patchwork and the Sajboch proposal both ask what the agent needed and how it worked around the gap, e.g. 1,000 records instead of one filtered call [secondary]. Anthropic's post says tool-call counts, tokens and runtime reveal the same thing from the outside [vendor].
3. **Evidence pointers.** Codex links each claim to the terminal logs and files behind it [vendor]. A pointer (command, file, step id) lets an inspector check the claim against telemetry.
4. **Separate checkable facts from interpretations.**
   - Introspection is weak (about 20%) [vendor research, independent replication], so the "why" in a report is a hypothesis.
   - Fabrication of tool results is common (0 to 42.5%) [independent], so even "what I did" needs a pointer.
5. **Make failure explicit at the source.** Dishonesty went from 45.3% to 0% when tools returned an explicit error instead of "ok" with bad data. A one-line status declaration cut it from 14.1% to 0.87% [independent]. Tools and commands should fail loudly, so that friction shows up in the telemetry whether or not the agent mentions it.
6. **When to ask.**
   - Pre-execution estimates discriminated better than post-hoc reviews [independent].
   - Feedback blocks written during the evaluation may even improve performance [vendor].
   - Emic asks for a report as the last step of every task [vendor].
   - Best combination: a command the agent may call at the moment of friction (Andon style), plus a short fixed debrief at the end, framed adversarially ("what would a reviewer find wrong with how this went?") because bug-finding framing calibrates best [independent].
7. **Fail open and stay cheap.** The report must never block or slow the task (Emic) [vendor]. A short closed-form debrief costs a few hundred tokens. A free essay invites performative text.
8. **Dedupe on the server, not in the agent.** Count occurrences against an open item (Sajboch proposal) [secondary]. Surface a pattern only across several distinct sessions (Factory) [vendor].
9. **Do not ask leading questions.** Sycophancy means the framing shapes the answer [independent]. Ask neutrally, allow "none", and never reward a high report count.
10. **Corroborate with telemetry.**
    - Factory and `/insights` skip self-report and use an LLM judge over transcripts [vendor/secondary].
    - LLM judges are weak at spotting false success (≤0.65 AUROC) compared with rule-based or simple trained detectors (0.83 to 0.95) [independent].
    - So check "the tests were slow" against measured durations, and "I had to read 40 files" against the read count in the log.
    - What the agent omits matters too [vendor], so the inspector should also look for friction in the telemetry that nobody reported.
11. **Close the loop and record the fix.** `resolve_feedback` stores the release that contains the fix (Sajboch) [secondary]. Factory measures the friction rate again after a change (−30% rephrasing) [vendor]. Without a before and after, nobody can tell whether a fix worked.
12. **Human approval before changing the instructions.** Devin's knowledge suggestions and `/insights` CLAUDE.md suggestions are drafts a human edits or dismisses [vendor/secondary]. Factory keeps a human on every PR [vendor].

---

## 4. Similar human practices

### 4.1 Aviation ASRS (NASA, since 1976) [independent, public body]
- **Principles.** Reporting is voluntary, confidential and non-punitive. NASA runs it as a third party, and the FAA funds it and grants limited immunity to reporters, whose report must be filed within 10 days. https://www.nasa.gov/human-systems-integration-division/aviation-safety-reporting-system-overview , https://asrs.arc.nasa.gov/overview/immunity.html
- **Volume.** Over 2 million reports since 1976, and "hundreds of thousands" a year according to NASA's page. https://www.nasa.gov/human-systems-integration-division/aviation-safety-reporting-system-overview
- **Triage.**
  - At least two analysts read every report. https://asrs.arc.nasa.gov/overview/report.html
  - Their **first job** is to spot hazards that need immediate action and send an alert to whoever can fix them. Their second job is to classify the report and diagnose causes before it enters the database.
  - The 2023 briefing says the first screen happens within five working days; 2021 slides say 3 to 5 days [unverified: sources differ]. https://asrs.arc.nasa.gov/docs/ASRS_ProgramBriefing.pdf
- **Feedback to the reporter and to the community.**
  - The identification strip is returned to the reporter as a receipt, then the identity data is destroyed [secondary]. https://en.wikipedia.org/wiki/Aviation_Safety_Reporting_System
  - Analysts may call the reporter back for clarification [secondary].
  - The community gets the monthly CALLBACK newsletter, Alert Bulletins and a public de-identified database. https://www.nasa.gov/human-systems-integration-division/aviation-safety-reporting-system-overview

### 4.2 Blameless postmortems [vendor practice, but long documented]
- **Google SRE.** Postmortems focus on contributing causes without blaming a person. Without formal tracking, action items "are often forgotten, resulting in outages". Action items should mix short-term mitigation and longer-term prevention, with real priorities. https://sre.google/workbook/postmortem-culture/ , https://sre.google/sre-book/postmortem-culture/
- **Typed action items.** Investigate, Mitigate, Repair, Detect, Prevent (Lunney, Lueder, Beyer). https://www.usenix.org/publications/login/spring2017/lunney
- **Etsy.** Looks for the "second story", meaning the circumstances that made the action seem reasonable, inside a Just Culture. https://www.etsy.com/codeascraft/blameless-postmortems

### 4.3 Andon cord (Toyota)
- Pulling the cord first calls the team leader, who comes within seconds. The line stops only if the problem is not solved within the work cycle [secondary]. https://www.leanblog.org/2026/06/toyota-line-stop-cord-1992/ , https://en.wikipedia.org/wiki/Andon_(manufacturing)
- One team member pulled about 12 times per shift, with about one pull stopping the line [secondary, unverified]. https://www.slideshare.net/arjunparekh/toyota-way-operations-management-toyota-production-system
- Many pulls is read as a sign of trust, not of trouble (Graban's Toyota versus Ford contrast) [secondary]. https://www.leanblog.org/2007/02/toyota-ford-andon-cord-culture-difference/
- **Lesson:** the value of the cord is the guaranteed, fast response. Without the response, people stop pulling.

### 4.4 Developer experience: perception plus system data
- **SPACE** (Forsgren et al., 2021) recommends measuring at least three dimensions, including at least one perceptual (survey) measure, alongside system data. Each source catches what the other misses [secondary summaries]. https://getdx.com/blog/five-years-later-reflecting-on-space-with-the-people-who-built-it/ , https://swarmia.com/blog/space-framework
- METR's 19% slower versus 20% perceived faster shows why a perception has to be checked against measurement [independent]. https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/

### 4.5 What kills reporting systems
- **Healthcare incident reporting** [independent]. The recurring barriers:
  - Unclear criteria for what to report.
  - **No feedback on what happened to the report.**
  - The extra workload of reporting.
  - Fear of blame.
  - Little confidence that anything will change.

  Sources: an NHS cross-sectional study (feedback "inconsistent", many unsure their reports led to change), https://www.ncbi.nlm.nih.gov/pmc/articles/PMC12712396/ ; AHRQ, https://www.ahrq.gov/patient-safety/reports/liability/crane.html ; a nursing near-miss study, https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8363402/
- **Survey fatigue.** Vendors argue that response falls because of "lack of action fatigue" rather than survey count [vendor opinion]. The academic evidence on frequency is mixed [independent]. https://www.qualtrics.com/articles/employee-experience/employee-survey-fatigue/ , https://www.purdue.edu/idata/documents/Porter-et-al-2004-survey-fatigue.pdf
- **For agents:** fear and workload do not apply in the human sense. But **triage capacity** and **closing the loop** still do. A mailbox nobody triages turns into noise, and the instructions do not get better.

---

## What Minifactory should take

1. **One command, two moments.** A `report` command any role can call at the moment of friction (Andon style), plus a fixed end-of-session debrief that is always asked, where "none" is a valid answer. Neither may block the mission or fail it: fail open.
2. **A fixed vocabulary of friction kinds**, small and closed, for example: `context-missing`, `instruction-unclear`, `instruction-conflict`, `tool-slow`, `tool-failed`, `tool-missing`, `search-cost` (too much reading to find something), `environment`, `other`. Add one free-text sentence. New kinds come from the inspector clustering `other`, never from agents inventing labels.
3. **Every report names what the agent did instead and what it cost**: the workaround, plus a rough cost in files read, commands run, minutes or retries. This is the field that turns a complaint into a ticket.
4. **Every report carries evidence pointers**: the step or event ids, commands, file paths and decision ids involved. A report without a pointer is kept but marked uncorroborable.
5. **Separate fact from interpretation in the schema**: an `observed` field (checkable against telemetry) and a `suspected-cause` field, a hypothesis that the inspector never takes at face value. Introspection is about 20% reliable; fabricated tool results reach 42.5% in some models.
6. **The inspector corroborates against raw telemetry first.** "Tests take 20 minutes" is checked against recorded durations, "read 40 files" against the read log. Each report gets a status: corroborated, contradicted or uncheckable. Only corroborated or recurrent reports go further.
7. **The inspector also mines telemetry for friction nobody reported** (retries, long searches, failed commands, rejected outputs), because agents omit and claim false success. Use rules and counts before LLM judgement: rule-based or simple trained detectors beat LLM judges at spotting false success (≤0.65 versus 0.83 to 0.95 AUROC).
8. **Dedupe in the mailbox, not in the agent.** A report that matches an open item by kind, target and pointer increments its counter. Recurrence across distinct missions is the main triage signal.
9. **Neutral prompting.** Debrief questions are fixed and neutral, allow "nothing to report", and are framed as finding what a reviewer would criticize. No incentive, metric or praise tied to report volume, which would invite sycophantic or performative complaints.
10. **Make failures explicit in the CLI itself.** Commands return an explicit failure status, never "ok" with bad data. This alone moved fabrication from 45% to 0% in one study, and it makes friction visible in telemetry whether reported or not.
11. **Triage like ASRS.**
    - The first pass flags anything urgent, such as a broken tool or instructions that contradict a decision, for immediate human attention.
    - The second, periodic pass (every ~50 missions) classifies and finds causes.
    - Size the batch to what a human can actually decide on.
12. **Close the loop visibly.** Each ticket or proposal links back to the reports it came from. When it is resolved, record which instruction or CLI version fixed it, and re-measure the friction rate over the next missions. Agents then read a short "fixed since" note, the equivalent of CALLBACK.
13. **Blameless and typed outputs.** The inspector's proposals describe the system condition (the "second story"), not the agent's fault. Each one is typed as investigate, mitigate, repair, detect or prevent, with a priority. A human decides.
14. **Agent-drafted instruction changes are drafts only.** As with Devin's knowledge suggestions and `/insights` CLAUDE.md suggestions, the inspector may draft a change to a skill or a decision, but only a human accepts it. This fits the rule that only humans change decision status.
15. **Keep the debrief short and versioned.** About five closed fields plus one sentence keeps the cost low and comparable across missions. Version the debrief schema with the instruction set, so that a change in the form is not mistaken for a change in friction.
