# C. Living knowledge: products and practices for self-updating codebase knowledge for agents

Research track C, done 2026-12-04. Every claim carries its URL. Labels:

- **[vendor]** the source is the company selling the product (docs, blog, changelog).
- **[independent]** a third party: paper, maintainer forum, independent blog.
- **[unverified]** a secondary or anecdotal source that I could not confirm against a primary one, or a primary page that did not state the detail.

All text is paraphrased.

---

## 1. Generated codebase knowledge: what each product stores, how it anchors to code, how it stays current

### 1.1 Devin DeepWiki, Devin Wiki and Ask Devin (Cognition)

- **What it is.** DeepWiki launched on 2025-05-05 as the free public face of Devin Wiki and Devin Search. Cognition says it indexed over 50,000 top public GitHub repositories. You open it by swapping github.com for deepwiki.com in a repo URL. [vendor] https://cognition.com/blog/deepwiki
- **What it stores.** Wikis with architecture diagrams, source links and summaries; generated when a repo is connected during onboarding. Generation has effort levels (low is free; medium and high cost about 5 to 10 and 20 to 40 ACUs per wiki). [vendor] https://docs.devin.ai/work-with-devin/deepwiki
- **Steering.** A committed `.devin/wiki.json` replaces the default cluster-based page planning: `repo_notes` and `pages` (title, purpose, optional parent and page notes), capped at 30 pages (80 enterprise), 100 notes, 10,000 characters per note. The documented way to apply a change is to commit the file and regenerate. [vendor] https://docs.devin.ai/work-with-devin/deepwiki
- **Freshness.** Neither the docs nor the launch post state an automatic refresh trigger or cadence. A third-party guide says users re-run "Index repo" by hand and should regenerate after changing steering. [vendor page silent; third-party claim unverified] https://docs.devin.ai/work-with-devin/deepwiki, https://fast.io/resources/devin-deepwiki-guide/
- **Consumption.** Ask Devin combines the wiki with code search to find context; public DeepWiki and the DeepWiki MCP server offer docs and Q&A for public repos. [vendor] https://docs.devin.ai/work-with-devin/deepwiki
- **Devin Knowledge (now deprecated in favour of Skills).** An item is a trigger description plus a few sentences of content, optionally pinned to a repo; pinned items always apply, unpinned ones are retrieved when the trigger matches the work. Devin *suggests* new items and updates from chat feedback; a human edits, saves or dismisses them. Advice: one workflow per item, triggers that match content, disable rather than delete. [vendor] https://docs.devin.ai/product-guides/knowledge

### 1.2 Google Code Wiki

- Public preview since 2025-11-13 at codewiki.google. Google says it scans the whole codebase and **regenerates the documentation after each change**, keeps a structured wiki per repository with architecture, class and sequence diagrams, and links every section and chat answer to the files, classes and functions it refers to. A Gemini chat uses the wiki as its knowledge base; a Gemini CLI extension for private repos was waitlisted. [vendor] https://developers.googleblog.com/en/introducing-code-wiki-accelerating-your-code-understanding/
- How "each change" is detected and whether regeneration is full or incremental is not stated. [unverified]

### 1.3 Academic counterpart: CodeWiki and CodeWikiBench

- CodeWiki decomposes a repo into a module hierarchy, documents leaves with agents, and synthesizes parents from children. Its benchmark scores docs against hierarchical rubrics derived from each project's official docs, judged by LLMs of three families. Reported quality: CodeWiki 68.79%, DeepWiki 64.06%, open clones about 47 to 50%. Quality drops on C and C++ (53% vs 79% on high-level languages). Rubrics not fully human-verified; human study of 3 people on 3 repos. [independent, but authors score their own system] https://arxiv.org/html/2510.24428v5
- Takeaway: even the best generated wikis satisfy only about two thirds of what official docs say.

### 1.4 Swimm: code-coupled documentation with Auto-sync

- **Anchors.** Docs embed code snippets, "smart tokens" (identifiers) and "smart paths", all tied to the code. Docs live in the repo so they are reviewed in the same PR as the code. [vendor] https://swimm.io/blog/how-does-swimm-s-auto-sync-feature-work/
- **Trigger.** The GitHub App checks the docs on every commit and alerts when referenced code changed. [vendor] same URL, and https://community.atlassian.com/t5/App-Central-articles/Get-a-Health-Score-amp-Auto-sync-Your-Docs-With-the-Swimm-and/ba-p/2135802
- **What is auto-fixed vs escalated.** Auto-fixed: code that moved unchanged (silently marked verified), trivial renames, one-to-one token renames, path renames done through Git. Escalated: insufficient signal, deleted code, removed token or path. Swimm's stated principle is to ask a human to reselect a snippet rather than offer a strange suggestion. Blocking the PR on outdated docs is optional. Needs full Git history (no shallow clones). The algorithm uses no language semantics, only signals such as line markers, change size and file history. [vendor] https://swimm.io/blog/how-does-swimm-s-auto-sync-feature-work/
- A Compass integration exposes a documentation "health score". [vendor] https://community.atlassian.com/t5/App-Central-articles/Get-a-Health-Score-amp-Auto-sync-Your-Docs-With-the-Swimm-and/ba-p/2135802

### 1.5 Mintlify Autopilot

- An agent watches connected repos; when code changes it **opens a pull request against the docs**, assigns the owner of the changed code as reviewer, and never pushes to the deploy branch. Reviewers ask for changes in chat and it updates the PR. Each run that opens or updates a PR costs 250 credits; runs with no PR are free. Beta, GitHub only. [vendor] https://www.mintlify.com/docs/autopilot, https://www.mintlify.com/blog/autopilot

### 1.6 Aider repo map

- A concise map of the repo: files with their most important classes and functions, signatures and key lines, sent with every request. Files are nodes, dependencies are edges; a graph ranking promotes identifiers referenced most often. A token budget (`--map-tokens`, default 1k) bounds it, and it expands when the chat holds no files. [vendor/open-source project docs] https://aider.chat/docs/repomap.html
- Implementation detail (tree-sitter tag queries, PageRank personalized by chat files, mtime-invalidated disk cache) comes from a generated analysis of Aider's code. [independent, generated, unverified] https://deepwiki.com/Aider-AI/aider/4.1-repository-mapping
- Lesson: the map is **derived, never stored as truth**, recomputed from code, and sized to a budget.

### 1.7 Cursor: indexing and rules (memories removed)

- **Index.** A Merkle tree of file hashes finds what changed; only diverging branches are re-synced and re-embedded. Teammates' indexes are reused safely through a simhash match plus proofs of file possession; median time to first query fell from 7.87 s to 525 ms. [vendor] https://cursor.com/blog/secure-codebase-indexing
- **Rules.** `.cursor/rules/*.mdc` with four activation modes: always, auto-attached by glob, agent-requested by description, manual @-mention. Team, project and user scopes. Advice: under 500 lines, split into composable rules, reference files rather than copy them, do not restate what a linter enforces, add a rule when the agent repeats a mistake. AGENTS.md supported, nested files combine. [vendor; note the docs URL now redirects to docs.grok.com] https://docs.grok.com/build/agents-window/rules
- **Memories.** Auto-generated memories were removed from the UI in 2.1 (Nov 2025); staff told users to export them to rules. Staff later said the store still works without a UI, and users reported memories they could not clear. [independent forum, staff statements, inconsistent] https://forum.cursor.com/t/custom-modes-and-memories-gone-in-2-1/143744, https://forum.cursor.com/t/are-my-memories-gone/144057, https://forum.cursor.com/t/cant-clear-memories/148254

### 1.8 Claude Code: CLAUDE.md, path-scoped rules, auto memory

All from [vendor] https://code.claude.com/docs/en/memory

- CLAUDE.md is context, not enforced configuration; it is delivered as a user message after the system prompt, and adherence is not guaranteed. Anything that must happen at a fixed point should be a hook.
- Target under 200 lines per file; longer files cost context and **reduce adherence**. Imports organize but do not reduce cost.
- `.claude/rules/*.md` with a `paths` glob load only when matching files are touched; this is the documented answer to "this only matters for part of the codebase".
- Contradictory instructions: Claude "may pick one arbitrarily". User rules and project rules do not override each other. `/doctor prompt-audit` reports instructions written for older models, references to files or commands that do not exist, and contradictions, and proposes edits that change nothing until approved.
- Auto memory: Claude writes notes per repo in `~/.claude/projects/<project>/memory/`, a `MEMORY.md` index (one line per memory, first 200 lines or 25 KB loaded) plus topic files read on demand. Near the limit the harness tells Claude to merge or drop stale entries; past it, the excess is dropped on next load. A `modified` timestamp is stamped into frontmatter so the reader can judge currency. Machine-local, not shared.
- Third-party reports describe stale or conflicting auto memories piling up and an Anthropic "auto dream" cleanup being tested. [independent, unverified] https://tessl.io/blog/anthropic-tests-auto-dream-to-clean-up-claudes-memory/, https://dev.to/wkusnierczyk/auto-memory-auto-forget-g05

### 1.9 AGENTS.md

- Plain Markdown, no required fields, "a README for agents"; stewarded by the Agentic AI Foundation under the Linux Foundation; nearest file in the tree wins; the user's prompt overrides it. Recommended content: overview, build and test commands, style, testing, security, PR rules. Claims over 60,000 projects. [vendor/standard body] https://agents.md/

### 1.10 GitHub Copilot: instructions, Spaces, Memory

- **Instructions.** `.github/copilot-instructions.md` (repo-wide) and `.github/instructions/*.instructions.md` with an `applyTo` glob; precedence path-specific, then repo-wide, then AGENTS.md, then organization. Support differs by surface (CLI applies a path file only when it touches a matching file). [vendor] https://docs.github.com/en/copilot/how-tos/configure-custom-instructions/add-repository-instructions, https://github.blog/changelog/2025-09-03-copilot-code-review-path-scoped-custom-instruction-file-support
- **Spaces.** GitHub-hosted sources follow the default branch and update automatically; uploaded files do not, and GitHub warns that out-of-date context yields inaccurate answers. Attaching a whole repo retrieves relevant parts; attaching a file loads it whole. [vendor] https://docs.github.com/en/copilot/concepts/prompting-and-context/spaces, https://github.blog/changelog/2025-05-29-introducing-copilot-spaces-a-new-way-to-work-with-code-and-context/
- **Copilot Memory (the most relevant design found).** [vendor] https://blog.github.com/ai-and-ml/github-copilot/building-an-agentic-memory-system-for-github-copilot/ and https://docs.github.com/en/copilot/concepts/agents/copilot-memory
  - An agent stores a memory by tool call with four fields: **subject, fact, citations (file and line), reason**.
  - No offline curation: memories are **validated just in time** by reading the cited locations on the current branch before use. Contradicted or dangling memories are rewritten from the new evidence; a memory that checks out is re-stored to refresh its timestamp. Memories from abandoned branches fail validation the same way.
  - Adversarial test: repos seeded with false memories citing irrelevant or missing code; agents caught and corrected them in all cases ("self-healing").
  - A/B results: coding agent PR merge rate 83% to 90%; code review positive feedback 75% to 77%; review precision +3%, recall +4% (p < 0.00001).
  - Expiry: the blog/changelog said 28 days unused; the current docs page says a **90-day** default, reset when Copilot upvotes (validates and uses) a memory, configurable 7 to 180 days by owners. Treat 90 days as current. [vendor, sources disagree over time] https://github.blog/changelog/2026-01-15-agentic-memory-for-github-copilot-is-in-public-preview/
  - Two kinds: repository facts (cite code, need write access to view or delete, not copied to forks) and user preferences (cite what the user said). Users cannot write memories directly. Secrets and short-lived task instructions are refused. GitHub itself says memory is Copilot's judgment and rules that must always apply belong in custom instructions.

### 1.11 Windsurf (now Devin Desktop) memories and rules

- Auto-generated memories are workspace-local (`~/.codeium/windsurf/memories/`), retrieved when Cascade judges them relevant, not shared; for team knowledge the docs say to turn them into a rule in `.windsurf/rules/` or AGENTS.md. Rule files limited to 12,000 characters. [vendor] https://docs.windsurf.com/plugins/cascade/memories
- Current rules use `trigger:` frontmatter: `always_on`, `glob`, `model_decision`, `manual`; injected at session start. [vendor] https://docs.devin.ai/desktop/cascade/memories

### 1.12 Augment Context Engine

- Per-user real-time index of the working copy, including branch switches ("thousands of files per second"); a remote index on the default branch updated on push; "Context Lineage" indexes recent commits (message, author, changed files). The SDK pipeline diffs against stored state and re-embeds only changed files. [vendor] https://augmentcode.com/blog/a-real-time-index-for-your-codebase-secure-personal-scalable, https://www.augmentcode.com/blog/announcing-context-lineage, https://docs.augmentcode.com/context-services/context-connectors/how-it-works.md

### 1.13 Greptile

- Parses the repo into a graph of files, functions, classes, variables and their calls, imports and usages, stored for querying during review (dependencies, call sites, similar code for consistency). Learns team standards from reactions and PR comments. Docs do not say how the graph is refreshed after the first index. [vendor; refresh unverified] https://www.greptile.com/docs/how-greptile-works/graph-based-codebase-context

### 1.14 Sourcegraph (Cody, Amp)

- Cody was restricted to Enterprise in July 2025; Sourcegraph now pushes Deep Search and an MCP server for cross-repo code intelligence; Amp spun out as an independent company in Dec 2025 and supports AGENTS.md. [mix of vendor and secondary; partly unverified] https://sourcegraph.com/blog/a-note-from-dan, https://sourcegraph.com/mcp, https://en.wikipedia.org/wiki/Sourcegraph
- Pattern: the industry moved from pre-built RAG context toward **agentic search at query time** plus a small committed instruction file. [synthesis]

### 1.15 Summary pattern

| Product | Stored truth | Anchor | Update trigger | Human gate |
| --- | --- | --- | --- | --- |
| DeepWiki / Code Wiki | generated prose + diagrams | links to files | manual reindex / "each change" | none |
| Swimm | human docs | snippets, tokens, paths | every commit | yes when non-trivial |
| Mintlify Autopilot | human docs | none explicit | code PR | PR review |
| Copilot Memory | agent facts | file:line citations | just-in-time validation at use | none (owner can delete) |
| Devin Knowledge | short items | trigger + repo pin | agent suggestion | human accepts |
| Aider, Cursor, Augment index | derived map / embeddings | the code itself | file hash or mtime | n/a |
| CLAUDE.md, AGENTS.md, rules | human instructions | path globs | manual | normal code review |

---

## 2. Agent memory systems: contradictions, updates, provenance, forgetting

### 2.1 Anthropic memory tool

- Client-side file directory under `/memories` with `view`, `create`, `str_replace`, `insert`, `delete`, `rename`; the API adds a system instruction to view memory before anything else and to "assume interruption". Guidance: keep memory up to date, coherent and organized, rename or delete irrelevant files, avoid new files unless needed; expire files not accessed for a long time; cap sizes; guard against path traversal. Recommended pattern for multi-session software work: an initializer session writes a progress log and feature checklist; each session reads them and updates them at the end; a feature is done only after end-to-end verification. [vendor] https://platform.claude.com/docs/en/agents-and-tools/tool-use/memory-tool
- Context engineering principles: context is a finite attention budget; aim for the smallest set of high-signal tokens; keep lightweight references (paths) and load just in time; hybrid of a small upfront file plus search. [vendor] https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents

### 2.2 Letta / MemGPT

- Core memory blocks always in context, edited by the agent with tools, with visible character counts and limits; archival memory (vector store) and recall (conversation search) out of context. "Sleep-time" agents share memory with the primary agent and rewrite it asynchronously in the background (experimental). [vendor] https://docs.letta.com/guides/agents/architectures/memgpt, https://letta.com/blog/sleep-time-compute
- Sleep-time compute paper: precomputing between interactions cut test-time compute about 5x at equal accuracy. [independent paper by Letta authors; figure via secondary summary, unverified] https://arxiv.org/html/2504.13171v1

### 2.3 Mem0

- Extraction then update: each candidate fact is compared with the 10 most similar memories and an LLM picks **ADD, UPDATE, DELETE or NOOP**; UPDATE only if the new fact carries more information; a contradiction triggers DELETE. The graph variant marks conflicting relations **invalid instead of deleting** them, to keep history. Reports +26% over OpenAI memory on LOCOMO (LLM judge), 91% lower p95 latency and over 90% token savings vs full context. [independent paper, authored by vendor] https://arxiv.org/html/2504.19413

### 2.4 Zep / Graphiti (temporal knowledge graph)

- **Bi-temporal**: each fact edge has `t_valid` / `t_invalid` (when it was true in the world) and `t'_created` / `t'_expired` (when the system learned or retracted it). On ingestion an LLM compares a new edge with related ones; if they contradict and overlap in time, the old edge's `t_invalid` is set to the new edge's `t_valid`; newer information wins but the old fact stays queryable. **Episodes** keep raw input losslessly and link both ways to the facts derived from them, giving provenance. DMR 94.8% vs MemGPT 93.4%; LongMemEval up to +18.5% and 90% lower latency. [independent paper, authored by vendor] https://arxiv.org/html/2501.13956v1, https://help.getzep.com/graphiti/getting-started/overview

### 2.5 LangMem

- Three memory types: semantic (facts), episodic (past experiences, support evolving), procedural (behaviour, via a prompt optimizer that rewrites the system prompt from feedback). Hot-path memory tools vs a background manager that extracts, consolidates and updates between calls. [vendor] https://blog.langchain.com/langmem-sdk-launch, https://langchain-ai.github.io/langmem/concepts/conceptual_guide

### 2.6 OpenAI ChatGPT memory

- Saved memories persist until deleted; "reference chat history" draws on past chats and can change over time. OpenAI says the earlier list-based memory "often became stale" and depended on users to manage it, so the newer system keeps a continually updated summary. Deleting a chat does not delete a memory derived from it. No public description of contradiction handling. [vendor; contradiction handling unverified] https://help.openai.com/en/articles/8590148-memory-in-chatgpt, https://help.openai.com/en/articles/11146739-how-does-reference-saved-memories-work

### 2.7 ACE: Agentic Context Engineering (ICLR 2026)

- Names two failure modes of self-updating context: **brevity bias** (optimization collapses toward short generic prompts) and **context collapse** (full LLM rewrites erode detail). Example: a context of 18,282 tokens at 66.7% accuracy was rewritten into 122 tokens at 57.1%, below the 63.7% no-adaptation baseline.
- Remedy: context as **itemized bullets with IDs and helpful/harmful counters**; a reflector proposes candidate bullets, a curator emits **deltas**, and **non-LLM deterministic logic merges them**; dedup by embedding; refine lazily. +10.6% on agent benchmarks, +8.6% on finance. [independent] https://arxiv.org/html/2510.04618v3

### 2.8 Cross-cutting comparison

| System | Contradiction | Provenance | Forgetting |
| --- | --- | --- | --- |
| Copilot Memory | re-check citations at use, rewrite | file:line citations | 90 days unused, reset on validated use |
| Zep/Graphiti | invalidate with time interval, keep | episodes | never deleted, only invalidated |
| Mem0 | LLM DELETE (vector) or invalidate (graph) | none described | DELETE |
| ACE | counters + curator | bullet IDs | dedup, prune |
| Claude auto memory | left to the model; audit command | timestamp | size limit forces merging |
| Anthropic memory tool | left to the model | none | recommend expiry of unaccessed files |

---

## 3. Documentation frameworks that keep knowledge structured and reviewable

- **Diataxis.** Four forms for four needs: tutorials (acquire skill, action), how-to guides (apply skill, action), reference (apply, knowledge), explanation (acquire, knowledge). Blurring neighbouring forms causes structural problems; keep them apart. [independent framework] https://diataxis.fr/, https://diataxis.fr/map/
- **arc42.** Twelve sections; relevant here: Building Block View (code structure), Crosscutting Concepts, Architectural Decisions, Risks and Technical Debt, Glossary ("ubiquitous language"). [independent template] https://arc42.org/overview
  - Mapping to Minifactory: Components ~ Building Blocks, Conventions ~ Crosscutting Concepts, Pitfalls ~ Risks, Glossary = Glossary. The shape Minifactory chose is close to an established template. [synthesis]
- **C4 model.** Four zoom levels: system context, container, component, code; notation-independent. [independent] https://c4model.com/ (The common advice that code-level diagrams should be generated rather than maintained was not on the fetched page. [unverified])
- **ADRs.** Nygard (2011): short (one or two pages), numbered, never reused; status proposed then accepted; a reversed decision stays in the log marked superseded or deprecated with a pointer to its replacement, because it matters that it was once decided. [independent] https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions, https://adr.github.io/
- **Docs as code with checks.** Change docs in the same change as code (it also explains the change to the reviewer); a small set of fresh docs beats a large stale one; delete what is certainly wrong. [independent, Chromium/Google practice] https://chromium.googlesource.com/chromium/src.git/+/b95c2d2c8a7ea8efcec38e091c19bfbeac6af8d1/docs/documentation_best_practices.md
  - Snippets pulled from source rather than copied (mdsnippets, code_snippet_to_doc with a `--check` mode for CI), doctests in Markdown (mdoctest; Rust doctests natively), link checkers (lychee, Sphinx linkcheck) on every PR plus a weekly external-link run. [independent tool pages] https://github.com/danimtb/MarkdownSnippets, https://pypi.org/project/code-snippet-to-doc/, https://pypi.org/project/mdoctest/, https://lornajane.net/?p=4724
- **Living documentation (Martraire).** Four principles: reliable (you need not doubt its version), low effort (value must justify effort), collaborative (conversation first, written down after), insightful. Core idea: derive documentation from the artifacts that already hold the truth (code, tests, annotations) and augment the code with the knowledge it cannot express. [independent, via book page and reviews] https://www.informit.com/store/living-documentation-continuous-knowledge-sharing-by-9780134689326, https://hilton.org.uk/blog/martraire-documentation-principles
- **Freshness metrics.** Common definition: share of active pages reviewed within their window; requires last-reviewed date, owner, reviewer, lifecycle status in metadata; an automated edit is not a review; windows differ by content type. Examples: weekly scans opening one issue per stale file (Microsoft hve-core), review date and reviewer in frontmatter (GitLab proposal). [independent, but mostly vendor glossaries; unverified as a standard] https://www.docsie.io/blog/glossary/doc-verification-freshness-tracking/, https://microsoft.github.io/hve-core/docs/contributing/documentation-maintenance, https://gitlab.com/gitlab-com/gl-infra/observability/team/-/issues/4016

---

## 4. Known failure modes and measured harm

### 4.1 Generated wikis that are wrong or stale

- Maintainers of OpenWrt, Scala, Julia and others report DeepWiki pages wrong "in every section checked", nonsense diagrams, outdated content, and users filing bugs based on DeepWiki's wrong claims. A Codebook maintainer complained it presented an unpublished, broken extension as the main way to use the project. Counterpoints exist ("a starting point if used cautiously"). No systematic audit or vendor response found. [independent, anecdotal] https://forum.openwrt.org/t/important-consideration-deepwiki-ai-generated-docs-may-contain-inaccuracies/249471, https://contributors.scala-lang.org/t/ai-slop-claiming-to-be-documentation/7382, https://discourse.julialang.org/t/ai-generated-documentation-deepwiki-julia/128447, https://blopker.pages.dev/writing/12-deepwiki, https://hn.svelte.dev/item/45884169
- About a fifth of comments written by the best model contained demonstrably inaccurate statements (detected by test execution). [independent] https://arxiv.org/abs/2406.14836

### 4.2 Context files that do not help, or cost more

- **Gloaguen et al. 2026 (Evaluating AGENTS.md).** LLM-generated context files: -0.5 pp (SWE-bench) and -2 pp (their benchmark), not significant; cost +20% to +23%, +2.5 to +3.9 steps (significant). Developer-written files: +2.4 pp, not significant, steps +3.3, cost up to +19%. Repository overviews **did not help agents reach the relevant files sooner**. Agents do follow specific instructions (a mentioned tool is used about 1.6 times per task vs under 0.01). Recommendation: describe only non-standard conventions and minimal requirements; evaluate a context file before relying on it. Generated files helped (+2.7%) only when the repo had no other docs. [independent] https://arxiv.org/html/2602.11988
- **Lulla et al. 2026.** With AGENTS.md, Codex median wall time -28.6% and output tokens -16.6% on 124 small PRs; total tokens unchanged; quality only sanity-checked; one agent; associational. [independent] https://arxiv.org/html/2601.20404
- Net: small, specific, human-reviewed instructions are cheap and followed; broad overviews cost tokens without measured gain. [synthesis]

### 4.3 Context bloat and distraction

- Chroma "Context Rot" (July 2025): across 18 models, reliability falls as input grows with task held constant; topically related distractors hurt more than random filler, and the effect grows with length. [independent; vendor of a retrieval DB, numbers not rechecked] https://research.trychroma.com/context-rot
- Shi et al. (ICML 2023): one irrelevant sentence in grade-school math problems sharply cut accuracy; under 18% of previously solved problems stayed solved across all distractor types; an explicit "ignore irrelevant information" instruction helped. [independent] https://arxiv.org/abs/2302.00093
- Claude Code's own docs: longer CLAUDE.md reduces adherence; contradictory instructions are resolved arbitrarily. [vendor] https://code.claude.com/docs/en/memory

### 4.4 Misleading knowledge

- CodeCrash: 17 LLMs stress-tested with misleading comments and hints; models over-rely on surface natural-language cues. [independent] https://arxiv.org/html/2504.14119v1
- Commented-out defective code is read as prompt and its defects propagate into Copilot and Cursor suggestions. [independent] https://arxiv.org/html/2512.20334
- Counterpoint: in one setting misleading comments did not increase simple bugs from Codex. [independent] https://arxiv.org/pdf/2303.11455
- Copilot's seeded-false-memory test shows the defence: memories that must cite code can be checked and corrected. [vendor] https://blog.github.com/ai-and-ml/github-copilot/building-an-agentic-memory-system-for-github-copilot/

### 4.5 Memory complaints and collapse

- Cursor removed the memories UI and told users to export to rules; users could not clear leftovers. [independent forum] https://forum.cursor.com/t/custom-modes-and-memories-gone-in-2-1/143744, https://forum.cursor.com/t/cant-clear-memories/148254
- Claude auto memory: reports of stale entries, users disabling it, Anthropic testing a cleanup pass. [independent, unverified] https://tessl.io/blog/anthropic-tests-auto-dream-to-clean-up-claudes-memory/, https://medium.com/@brentwpeterson/automatic-memory-is-not-learning-4191f548df4c
- ChatGPT: OpenAI itself says its list-based memory "often became stale". [vendor] https://help.openai.com/en/articles/8590148-memory-in-chatgpt
- Full rewrites destroy detail (ACE context collapse, 18,282 to 122 tokens). [independent] https://arxiv.org/html/2510.04618v3
- Machine-local memory (Claude auto memory, Windsurf memories) splits truth per developer; both vendors point team knowledge back to committed rules. [vendor] https://code.claude.com/docs/en/memory, https://docs.windsurf.com/plugins/cascade/memories

---

## What Minifactory should take

1. **Every Architecture entry cites code, and the check reads the citation.** Copilot Memory's subject/fact/citations/reason is the closest proven shape. Beyond `paths`, let a convention or pitfall cite a symbol or a `path:line-range` plus a short content hash; `architecture check` reports a gone path, a gone symbol, and a changed hash ("cited code changed since the entry was reviewed"). That turns Swimm's per-commit verification into a CLI check.
2. **Split the outcome of a check in two, like Swimm.** A move or rename that Git records (path renamed, symbol unchanged) can be proposed as an automatic delta; a deletion or substantial change is reported stale and becomes a ticket for a human-reviewed delta. Never guess silently.
3. **Validate at injection time, not only in a periodic check.** Before injecting an entry into a session, run its citation check; inject a stale entry with a visible "stale: cited path gone" marker, or hold it back, rather than present it as fact. Copilot measured gains from exactly this.
4. **Keep the human-gated delta; do not adopt free agent memory.** Every product with unreviewed self-written memory (Cursor, Claude auto memory, ChatGPT legacy) reports staleness and conflicts; DeepWiki shows unreviewed generation misinforms. Agents should *propose* deltas (as Devin Knowledge suggestions and Mintlify PRs do); the reviewer checks them against the diff; the merge applies them. This already matches DEC-0068 to DEC-0070.
5. **Make deltas small and itemized, never full rewrites.** ACE's context collapse is the measured argument: one entry per change, stable IDs (`CNV-`, `TRP-`, `CMP-`), deterministic merge by the CLI, no LLM rewriting a whole section.
6. **Supersede, do not delete.** Use ADR and Graphiti semantics: a removed or replaced entry gets an end (the decision or mission that retired it, and when) and stays queryable, so "what was true at v0.4" has an answer and a reviewer can see why a rule vanished. The current-state view shows only live entries.
7. **Record provenance on every entry.** Which decision, mission and review created or last confirmed it (Graphiti episodes, Copilot citations). Add a `last_confirmed` mission or date; `architecture check` can then report entries no mission touching their paths has confirmed in N missions.
8. **Inject little, specific, and only what the paths need.** Evidence (Gloaguen 2026, Context Rot, Shi 2023, Claude docs) says overviews do not help and bloat hurts. Inject conventions and pitfalls for touched paths and the glossary terms used; leave components and overviews on disk for search. Set and enforce a token budget for the injected block, as Aider does, and report when a mission's injection exceeds it.
9. **Prefer instructions that say something non-obvious.** A convention that only restates what the code or a linter already shows is noise. `architecture check` should flag conventions enforced by a lint (the lint is the truth, the entry can shrink to a pointer), complementing DEC-0070's rule that review-only conventions found broken three times become a lint ticket.
10. **Derive what can be derived; store only what cannot.** Like Aider's repo map and Cursor's index, component lists, dependency edges and library inventory can be computed from `Cargo.toml`, `Cargo.lock` and the module tree and compared with the stored entries. Store the knowledge the code cannot express: why, constraints, traps, terms (Martraire's "augment the code").
11. **Detect contradictions mechanically where possible.** Two conventions covering overlapping paths, two glossary terms with the same name, a pitfall citing a path a component no longer owns: report them in the check, as Claude's prompt audit does, instead of letting the agent pick arbitrarily.
12. **Measure freshness and usefulness.** Track per entry: injected count, cited-in-finding count, found-broken count, last confirmed. ACE's helpful/harmful counters and Copilot's upvote-to-renew show this signal is cheap; an entry never cited and never confirmed for a long time is a candidate for retirement through a delta.
13. **Docs-as-code checks for the generated views.** Any generated `PRODUCT.md` or architecture page should be produced from the store and checked in CI for drift (regenerate and diff, like `code_snippet_to_doc --check`), and any snippet in it should be pulled from source, never pasted.
14. **Evaluate the injection itself.** Follow Gloaguen's advice: run a small benchmark of missions with and without injected knowledge and compare success, steps and cost before adding more categories of injected entries.
15. **Keep the structure of known templates.** Components, conventions, pitfalls and glossary map onto arc42 building blocks, crosscutting concepts, risks and glossary, and Diataxis says to keep reference apart from explanation: entries are reference (short, factual), and the "why" stays in the linked decision.
