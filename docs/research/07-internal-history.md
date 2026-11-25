# 07. Internal history: what Minifactory's own missions say about the coder and the reviewer

Read-only analysis, 2026-11-24. Sources: everything under `/home/claude/minifactory/work/` (FLOW.md, README.md, flow-log.md, prompts/, decisions/, missions MIS-0001 to MIS-0010, notebook NB-0001 to NB-0048), `docs/direction.fr.md`, `docs/legacy.md`; in `/home/claude/factory`: `docs/missions-and-matrix.md`, `missions/README.md`, `missions/_template/mission.toml`, `.jig/decisions/DEC-0079-*.md`, `docs/research/17-rust-skills-agents.md`, one real Fonderie mission (`.jig/missions/MIS-0009-crucible-v0/mission.toml`), and the `fonderie-mission-writer` SKILL.md (found in the synced skills folder, not in the repository). The minifactory clone is shallow (one commit), so per-round timings come only from `work/flow-log.md` and the reports.

Paths below are relative to `/home/claude/minifactory/work/` unless they start with `/` or `docs/`.

## Short answer to the owner's diagnosis

- **(2) "The reviewer is too picky and blocks on very rare edge cases"**: true, but concentrated. Of 8 blocking findings ever raised, 4 were rare or crafted inputs (MIS-0003 review 2, MIS-0005 reviews 2, 3 and 4), and they account for most of the loop cost (MIS-0005: 4 reviews, 3 fix rounds, about 270 minutes, ended by a human accepting the rest). Every one of those blockers was justified by the reviewer against a checklist line, as the prompt requires. The cause is a checklist line worded as a universal ("a symbolic ref ... do[es] not stop any board from reading") read by a reviewer whose full-lane prompt says "attack the mission's invariants" with no realism bar. Since the light/full prompts exist (MIS-0006 onwards, 5 missions), there was one blocker in total, legitimate and trivial, and reviewers explicitly declined to block on "outside the letter" issues (MIS-0007 review finding 1).
- **(1) "The coder does not do enough of what the mission explicitly asks"**: weakly supported. Coders delivered nearly every checklist line, and their reports are honest about gaps. The real pattern is narrower: the coder tests the minimal instance of a line instead of the scenario or class the mission names (junk on the authority, a diverged counter), and the fixer fixes the exact instance the review named instead of its class. That second pattern, not the coder's first pass, is what drove the MIS-0005 loop.
- `flow-log.md` undercounts blockers: it says 2 for MIS-0003 (there were 3 across reviews 1 and 2) and "2 + 1 accepted" for MIS-0005 (there were 4, one per review). The measure FLOW.md relies on to keep or drop the light lane is therefore not yet reliable.

---

## 1. Every blocking finding ever raised

Costs: `flow-log.md` gives only mission totals. Per-round minutes are estimates by subtraction against comparable first-pass missions (MIS-0007 68 min, MIS-0008 80 min), and are marked "est.". The log states that a resumed coder fixed in about 8 minutes per round against 13 for a new fixer, so most of a round's cost is the review.

| # | Mission, round | Finding (one line) | Category | Deserved to block, in hindsight | Cost |
| --- | --- | --- | --- | --- | --- |
| 1 | MIS-0003, review 1, finding 1 (`missions/MIS-0003-store/review.md`) | `Store::append` writes on mission, milestone and fix refs exactly what the model refuses (last milestone `Done` alone, a fix item outside its verdict's group, a verdict with milestones planned); `read_board` accepts the stuck board | Mission line not respected (checklist line 2 holds in the model but not through the store), realistic input: the CLI would call `append` | **Yes.** A second public path made the milestone 1 hardening optional; the reviewer also noted the mission's milestone 3 wording "invited it". Cheap, clear fix | Fix round 1 (shared with #2) plus review 2. MIS-0003 total 145 min, 6 sessions, 3 rounds |
| 2 | MIS-0003, review 1, finding 2 | A remote name starting with `-` reaches `git` as an option: `fetch("--upload-pack=touch <file>")` ran `touch` | Adversarial / security | **Yes in substance** (real command injection, one-argument fix, `--end-of-options`). But no checklist line and no CLAUDE.md rule covered it, so under today's rule ("only a finding that makes a checklist line false, or that breaks a rule of CLAUDE.md, blocks", `prompts/reviewer-light.md` step 6) it could not block. Evidence for a narrow security exception | Marginal (same round as #1) |
| 3 | MIS-0003, review 2, finding 1 (`review-2.md`) | The gate `written_alone` is a method of the public unsealed trait `Stored`; a caller that implements `Stored` for its own wrapper type writes the last `Done` alone | Adversarial (the caller must deliberately implement a public trait to subvert its own store) | **Debatable, leaning no.** The standard "impossible for the store's public API" came from review 1's own "What the fixer must change", not from the mission. The reviewer admits it "was already possible before the round". The fix was 12 lines, but it cost a full fix round plus review 3. As a non-blocking finding it would have landed anyway (it did, as NB-0014/NB-0020 and MIS-0005 milestone 3) | Fix round 2 + review 3, est. 40 to 50 min of the 145 |
| 4 | MIS-0005, review 1, finding 1 (`missions/MIS-0005-store-hardening/review.md`) | A symbolic ref under `fixes/` is harmless locally, but git transports it as a direct ref holding another entity's commit, and every board of the receiving clone fails | Mission line not respected: milestone 2 says "A test puts a junk ref in the authority and in the repository"; the symbolic case was tested only locally (`names.rs:110`, `junk(&pair.authority, &commit, false)`) | **Yes.** Checklist line 3 false on the scenario the milestone names | Fix round 1 + review 2. MIS-0005 total about 270 min, 7 sessions, 4 reviews, 3 fix rounds |
| 5 | MIS-0005, review 2, finding 1 (`review-2.md`) | Same harm when the symbolic ref under `fixes/` points at a mission, milestone or decision (cross-folder): the round 1 check parsed the state as the folder's own type | Rare edge case (refs made by hand with git plumbing), same class as #4 | **Not as a separate round.** The instance is legitimately inside line 3's universal wording, but it is the same class as #4. Demanding the class matrix in review 1 would have saved this round. The fixer's narrow fix is the other half of the cause | Fix round 2 + review 3, est. 50 to 60 min |
| 6 | MIS-0005, review 3, finding 1 (`review-3.md`) | Same harm when the symbolic ref under `fixes/` points at a counter or a code branch (commit names no entity) | Rare edge case, same class | **No as a separate round**, same reasoning. Review 3 itself writes "I do not read this as the fixer ignoring review 2" | Fix round 3 + review 4, est. 50 to 60 min |
| 7 | MIS-0005, review 4, finding 1 (`review-4.md`) | A commit whose `event.json` is a gitlink to a missing object, or whose `state.json` parses as the ref's own entity but does not validate (`round: 0`) | Adversarial (crafted commits) | **No.** The human accepted it as is after the round cap (`notebook/NB-0021`: "Accepted as is on a human's decision: both need a crafted commit") | Review 4 itself, then a human decision |
| 8 | MIS-0009, review, finding 1 (`missions/MIS-0009-flaky-lock-test/review.md`) | The checklist's "thirty runs in a row" count was missing from the report at the reviewed head | Report / documentation (a checklist line) | **Yes, and cheap.** But it was caused by orchestration: the reviewer was launched on a head whose commit message said "the 30-run count to follow" | Light lane: coder resumed once; MIS-0009 total about 70 min |

Totals: 8 blocking findings in 14 reviews. 3 clearly deserved (#1, #4, #8), 1 deserved in substance but outside today's rule (#2), 4 that did not deserve a round of their own (#3, #5, #6, #7). The 4 undeserved ones cost 4 of the 5 rounds beyond the first in MIS-0003 and MIS-0005.

---

## 2. Non-blocking findings and notebook notes, in aggregate

### Non-blocking findings in reviews

Counted from the numbered "Findings" lists (notebook candidates excluded):

| Review | Non-blocking findings | What became of them |
| --- | --- | --- |
| MIS-0001 | 9 | 8 became MIS-0002's milestones (the mission names them by number); 1 kept as NB-0003 |
| MIS-0002 | 10 | 6 (findings 1, 2, 3, 4, 7, 9) became MIS-0003 milestone 1; 4 were nits or left |
| MIS-0003 r1 | 10 (findings 3 to 12) | 8 became MIS-0005's five milestones; 2 left (forced push wording, user git config) |
| MIS-0003 r2 | 5 | URL-as-remote became NB-0016, handled in MIS-0006; 3 were nits on stale names and the report |
| MIS-0003 r3 | 3 | `NumberedId` rewind became MIS-0005 milestone 3; doc-test error code became NB-0019 |
| MIS-0005 r1 | 9 | 4 became NB-0024 to NB-0027 and MIS-0006's notes; 4 were nits |
| MIS-0005 r2 to r4 | 5 | The silent drop of an unreadable fix item (introduced by fix round 3) became NB-0023, fixed in MIS-0007; others noted |
| MIS-0006 | 1 | NB-0028, fixed in MIS-0007 |
| MIS-0007 | 2 | NB-0033, NB-0034 (a decision needed) |
| MIS-0008 | 0 (8 notebook items) | NB-0043 to NB-0048 |
| MIS-0009 | 0 (4 candidates) | NB-0040 to NB-0042 |

About 54 non-blocking findings. Roughly 35 turned into real later work, often a whole next mission (MIS-0002, MIS-0003 milestone 1, MIS-0005 were built almost entirely from the previous review's non-blocking list). This is the strongest evidence that a finding does not need to block to get fixed: the pipeline "non-blocking, then next mission" worked every time it was used.

### Notebook notes (48)

| Kind | Notes | Count | Value |
| --- | --- | --- | --- |
| Review or coding method | NB-0002, 0003, 0013, 0017, 0018, 0019, 0022 | 7 | High: several were promoted into `prompts/` (0017, 0018 in the coder and reviewer prompts) and should go into skills |
| Design lessons about code already in place | NB-0001, 0004 to 0016, 0020, 0021 | 16 | Medium: real lessons, but most are already addressed and still read `open` |
| Concrete future work | NB-0023 to 0031, 0033, 0036 to 0046 | 21 | Mostly real; about 6 are low value or very rare (NB-0029 global config, 0031 reverse index, 0036 doc line, 0040 push alone with no caller, 0043 file and folder of one name, 0044 drive folder that is itself a link) |
| Needs a human decision | NB-0034, 0035, 0047, 0048 | 4 | High, and all still open |
| CI / flake | NB-0032 | 1 | Its remedy was wrong (see below) |

Estimate: about 38 of 48 carry information a future agent should know, about 10 are noise or stale.

### Does the notebook respect DEC-0005?

DEC-0005 (`decisions/DEC-0005-findings.md`) requires "a file and a commit" and "a status: open, fixed or obsolete", with "the fixer notes 'I think it is fixed'; the reviewer closes it on the next review", and warns: "Without a status and a commit link it fills with false remarks".

- **Fields present: yes, formally.** All 48 notes have `id`, `status`, `source`, `file`, `commit` in TOML front matter.
- **Status maintained: no.** Only 2 are `fixed` (NB-0001, NB-0032), none `obsolete`. At least 13 say in their own body that they were addressed and still read `open`: NB-0004, 0005, 0006, 0007, 0010, 0011, 0012, 0013, 0014, 0016, 0020 ("Addressed by ..."), NB-0023 (fixed by MIS-0007, see its review) and NB-0028 (fixed by MIS-0007). Nobody closes notes: the reviewer prompts do not ask for it.
- **The commit is where the issue was observed, never where it was fixed.** NB-0017's `commit` is "review-2 and review-3", and its `file` (with NB-0018) is "review method", not a file.
- **One note is wrong.** NB-0032 is `fixed` with commit `c91776c` (MIS-0007's head) and recommends "wait on a marker file, not on timing". MIS-0009 found the real cause was a store push bug on git 2.49+, fixed by `aa4be97`.
- **Who writes them.** DEC-0005 says the reviewer integrates; in practice the orchestrator copies "Notebook candidates" ("the rest goes to the notebook as it is", `FLOW.md`; `notebook/README.md`: "copied here on the human's instruction"). The coder's proposals live in the report's "Findings worth keeping" or "Notebook candidates", since mission drives are not in use yet.
- **Brief by files.** DEC-0005's "a mission's brief includes only the findings linked to its files" is done by hand: MIS-0008, MIS-0009 and MIS-0010 list notes in `context`, and that worked (MIS-0008 passed first time on exactly the NB-0021/NB-0022 cases).
- `source` formats drift ("MIS-0007 review" vs "MIS-0008-review").

---

## 3. Where coders fell short of explicit mission lines

| Mission | Mission text | What was delivered | Effect |
| --- | --- | --- | --- |
| MIS-0005 | Milestone 2: "A test puts a junk ref in the authority and in the repository and shows that boards still read." Checklist: "A misnamed ref, a symbolic ref and a nested name do not stop any board from reading" | The symbolic ref was tested only in the local repository (`names.rs:110`, review 1). `fix-round-1.md`: "My milestone 2 test put the symbolic ref in the repository but not on the authority, so it missed this." | Blocker #4 |
| MIS-0006 | Notes: "a diverged ref blocks every later push of its clone, and counters diverge when two clones allocate between syncs, so `sync` names the ref" | `sync_reports_a_diverged_ref_instead_of_rewriting_it` diverges only a decision; for a counter the printed fix is `minifactory log missions`, which fails (`MIS-0006-cli-read/review.md` finding 1) | NB-0028, fixed in MIS-0007 |
| MIS-0009 | Checklist: "Thirty runs of `cargo test -p minifactory-store` in a row pass." Milestone 3: "the report gives the count" | Report at the reviewed head said "In progress" | Blocker #8 |
| MIS-0007 | Coder prompt step 4 and mission notes: tests first at every milestone | Human-gate checks on `decision accept/reject/supersede`, `mission ready`, `mission resolve` were written in milestone 1's code commit; their tests came in milestone 4 and passed at their own tests commit (`MIS-0007-cli-write/review.md`, notebook candidates) | Unproven gate tests, non-blocking |
| MIS-0008 | Coder prompt step 6 / report: say which new tests fail on the old code | Report claims every new test fails at its tests commit; 5 model tests and 1 entity test passed at `f619175` (review item 6). One test was written after the code (disclosed) | Report inaccuracy, non-blocking |
| MIS-0005 fix round 2 | Report what changed | "Round 1's second read of every fix ref is gone": false, `read_board` still reads each fix commit twice (review 3). "The clone ... can fetch again": true only for entity targets | Inaccurate report claims |
| MIS-0005 fix round 3 | Report what the board shows | "its own mission's board reports the gap": true only when the dropped item was the round's last one; with two items the board reads complete and the flow advances past an item never done (review 4) | A regression introduced by the fix, found one round later (NB-0023) |
| MIS-0005 fix round 1 | Fix round covers the findings | Carried an unlisted CI commit `06a6f95` (review 2: "A behaviour change outside the fix round. `fix-round-1.md` does not mention it.") | Process |
| MIS-0003 fix round 1 | Tests commit before code | Tests commit `58253fb` did not compile alone (named `StoreError::NeedsGroup` added later) | Red state not checkable from history (review 2 finding 4) |
| Recurring (MIS-0002, MIS-0005, MIS-0006, MIS-0007) | Smallest change; tests commit then code commit | Tests commits not run through `cargo fmt`, so code commits carry rustfmt-only test diffs | Raised as a nit or candidate 4 times |

Counter-evidence (coders doing more than asked, or flagging honestly): MIS-0002's report caught that DEC-0009 was still `proposed` though listed as decided; MIS-0005's coder read "still pass unchanged" as "every assertion kept" and asked a human to confirm; MIS-0005 sealed `NumberedId` and closed "no counter" as well as "above the counter"; MIS-0008's coder added a refusal to drop unsaved changes on restore and flagged the reviewer-save contradiction (NB-0048). Reports reliably include "Decisions where the mission left room" and "Not done, and why".

Pattern: coders rarely skip a line outright. They cover the line's simplest instance, and their report table maps the line to a test without checking that the test exercises every scenario the milestone text names.

---

## 4. Did later review rounds raise new issues unrelated to the previous findings?

Blocking findings in later rounds were never unrelated to the previous ones: each was a new variant of the same checklist line, or an attack on the fixer's chosen design for the same finding. Non-blocking findings in later rounds were often new, and some were valuable because they were regressions introduced by the fix.

Same finding, new variant (blocking):
- MIS-0003 review 2: the fixer chose `written_alone` on a public trait; the reviewer attacked that design with a caller-implemented type. Same finding 1, bar raised.
- MIS-0005 reviews 2, 3, 4: same-folder symbolic ref, then cross-folder, then counter/branch target, then gitlink or invalid own state. One class, four rounds. Each review's notebook says so: review 2 "test it across folders as well as within one", review 3 "the containment has to be by 'cannot be read as mine'", review 4 "A classification ... has to be total". NB-0022 was written after the fact: "A rule about refs is tested in every folder ... and against every kind of target".

New and unrelated (non-blocking), examples:
- MIS-0003 review 2 finding 3: `fetch`/`sync` fail on a URL or path remote (became NB-0016, handled in MIS-0006).
- MIS-0003 review 3 finding 2: `allocate` trusts a caller's `NumberedId` and can rewind a counter (older than the round; became MIS-0005 milestone 3).
- MIS-0003 review 3 finding 1: stable rustdoc ignores `compile_fail` error codes (NB-0019).
- MIS-0005 review 2: unlisted CI commit in the fix round; refs at a blob or tree make every fetch fail.
- MIS-0005 review 3: round 2 made `list` read every commit, so a ref at a blob, tree or tag now fails a whole listing (regression introduced by fix round 2).
- MIS-0005 review 4: round 3 made an unreadable own fix item silently disappear, so the flow advances past it (regression introduced by fix round 3, NB-0023). This one is the best argument for re-review after a fix: it was real and silent.

Conclusion: re-review is worth keeping to catch regressions from the fix; re-review that extends the attack surface of the same line is where the cost went.

---

## 5. What in the mission texts caused trouble, and what the best missions did

### Trouble

| Problem | Evidence | Consequence |
| --- | --- | --- |
| Universal checklist line with no threat model | MIS-0005 line 3: "A misnamed ref, a symbolic ref and a nested name do not stop any board from reading, and are reported" | Unbounded adversarial search: 4 reviews, each finding a new crafted ref; ended by a human accepting crafted cases (NB-0021) |
| Mission promises something the tool does not do | MIS-0003 milestone 5: "the authority refuses unless every ref only moves forward" (false for a forced push on stock git and GitHub, review 1 finding 8, commit `fe54151`) | A test had to be corrected; a human had to be told |
| Wording that invites the wrong design | MIS-0003 milestone 3: `append` "applies the event to the snapshot" (review 1: "milestone 3's wording ... invited it") | Blocker #1 |
| Milestone contradicts a checklist line | MIS-0005: milestone 3 requires refusing a creation above the counter, so 17 MIS-0003 tests must allocate first; checklist says those tests "still pass unchanged" | Coder and reviewer each had to reinterpret "unchanged" |
| Mission contradicts the existing model | MIS-0008 milestone 5 asks a save at `review not-valid`, but `Drive::for_mission` makes only coder and fixer writers | The reviewer's save is skipped in silence; NB-0048 open |
| Wrong references | MIS-0008 `context` names `DEC-0004-drives-are-entities.md` and `DEC-0005-findings-and-the-notebook.md`, which do not exist. MIS-0010 lists `DEC-0007` under `decided`, and DEC-0007 is `superseded`. MIS-0002 listed DEC-0009 as decided while it was `proposed` | Coders flagged them; a mission built on a superseded decision is ready to run now (MIS-0010) |
| Wrong environment facts | MIS-0004: "One job on `ubuntu-latest`"; the organization runs on Blacksmith | One failed CI run and a human correction |
| "Ideally" requirements under a dependency ban | MIS-0006 notes ("ideally release the lock on a signal") while only clap, anyhow and assert_cmd were allowed | Not done, and could not be |
| Milestone requirement with no checklist line | MIS-0010 milestone 3: "The role marker never reaches `run`'s own later commands", and milestone 2's state rules ("`reviewer` only when implementation is done", a state the mission model calls `review`) | Reviewers judge the checklist, so these are unguarded or ambiguous |
| Lane rule not followed, without harm | FLOW.md puts "the store, concurrency" in `full`; MIS-0006 (sync) and MIS-0009 (store, concurrency) ran `light` and went fine; MIS-0007 and MIS-0008 ran `full` and passed first time | The lane is not what predicts loops; the checklist wording is |
| Orchestration | MIS-0009 reviewer launched before the coder's count was in | A blocker for a report line |

Size was not the problem: MIS-0007 and MIS-0008 had 5 milestones each, several crates, concurrency, and passed their first review with 0 blockers. MIS-0005, also 5 milestones, looped because of one line.

### What the best missions did

- **MIS-0008 (drives)**: put the design choices the decision left open at the top, "for the human who validates it to read" (where content lives, limits, one writer, who may do what), with an explicit "Not built" list. Bounded its hardest line by enumeration: "the same cases as NB-0021" and "every limit has a test at its edge (2 MiB, 200 files, a symbolic link, a NUL byte, `.env`)". Named the notebook notes to read. Result: an adversarial subject (untrusted trees, restore escapes) passed first time; the reviewer's twelve hand-made trees became notebook items, not blockers.
- **MIS-0009 (flaky test)**: an investigation mission with hypotheses, a required evidence trail ("No code change before the cause is known"), an explicit anti-cheat line ("Do not skip, ignore or retry-until-green the test"), and "If the cause is in git itself, say so". Result: a real store bug found.
- **MIS-0007 (CLI write)**: enumerated end-to-end scenarios (who runs what, two findings, three rounds), and carried prior notes as explicit requirements with "a test that fails before the code". Passed first time.
- **MIS-0002, MIS-0003, MIS-0005**: carried the previous review's findings by number, with which ones are in and which are out ("Findings 5, 6, 8 and 10 are not part of this mission").
- **MIS-0004**: tiny, every line mechanical, a "stop and report" instruction for failures outside the touches.
- Good non-goals in notes: MIS-0003 ("The CLI, the refspec set by an `init` command ... belong to later missions; do not build them here"), MIS-0010 ("never call a real model", "NB-0048 is open, do not settle it").

---

## 6. Format conventions a skill must respect, as actually used

Decisions and missions are plain files (DEC-0001). Everything in English except `docs/direction.fr.md`. No em dashes appear in these files; prose is short declarative sentences.

### Mission: `missions/MIS-NNNN-<slug>/mission.md`

Front matter is TOML between `+++` lines. Fields as used from MIS-0005 on (`README.md` lists them; MIS-0001 to MIS-0004 predate `lane`). `status` values: `draft`, `ready`, `running`, `review`, `done`, `problem`. `difficulty` used: `low`, `medium`, `high`. `model` used: `sonnet`, `opus`. `drives` has always been `[]`.

```markdown
+++
id = "MIS-NNNN"
title = "Area: what the mission delivers"
status = "draft"
lane = "light"
difficulty = "medium"
model = "opus"
decided = ["DEC-0002", "DEC-0009"]
context = ["CLAUDE.md", "work/decisions/DEC-0009-one-ref-per-entity.md", "work/missions/MIS-NNNN-<slug>/review.md", "work/notebook/NB-NNNN-<slug>.md"]
touches = ["crates/minifactory-store/**", "Cargo.lock"]
drives = []
+++

## Objective

What exists after the mission, in a few sentences. Which mission it starts from ("This mission starts from `main` after MIS-NNNN is merged."). Choices made where a decision leaves room, for the human who validates it, and what is not built.

## Milestones

1. **Short name.** What must be true, tests first, with the precise behaviour.
2. **Short name.** ...

## Checklist

- [ ] One verifiable statement per line, each answerable by a named test.
- [ ] No unwrap, panic, unchecked index or `let _ =` on a fallible result outside tests; exhaustive matches without `_` on this project's enums; `clippy --workspace --all-targets -- -D warnings` passes.
- [ ] New dependencies, each with its reason in `Cargo.toml`. No copyleft licence.

## Notes for the coder

Tests first, then code, at every milestone, and do not weaken an assertion in a code commit. What not to build (later missions). Which notebook notes apply and how. Stop conditions.
```

### Coder report: `report.md`

Converged shape (MIS-0006 to MIS-0008):

```markdown
# MIS-NNNN report

## What was built
Prose, one paragraph per milestone, naming modules and public items. Test counts on the final commit.

## Checklist, line by line
| Line | Tests |
| --- | --- |
| <checklist line, abridged> | `file.rs`: `test_name`, ... |

## Tests run against the code before the change
| Milestone | Tests commit | New tests that fail there | New tests that pass there |

## Decisions where the mission left room
- **Bold lead.** The choice and why.

## Not done, and why
- ...

## Commits that changed tests
- `<sha>`: what changed in a test and why no assertion was weakened.

## Findings worth keeping   (or: Notebook candidates)
- Observation. (`path`, `<sha>`)
```

Optional sections seen: "Commands", "Concurrency tests, in a row", "The git configuration", "After the pull request: CI on ...". An investigation mission (MIS-0009) used "The cause / How it was found / The fix / Tests / Where the mission left room / What I could not do / Notebook candidates".

### Review: `review.md`, `review-2.md`, ...

Light lane (MIS-0006, MIS-0009), the shape the prompts ask for:

```markdown
# MIS-NNNN review

Reviewed head: `<full sha>` on `<branch>` (base `<sha>`).

## Verdict: valid            (or: not valid, one blocker)

One or two sentences. The blockers in one line each.

## Blocking findings          (only when not valid)
1. **What.** `path:line`. What happens, why it makes checklist line N false, what the fixer must change, and the test that must fail first.

## Commands
| Command | Result |

## Checklist
| Line | Covering test | Holds |

## What I tried to break
1. **Invariant.** Setup outside the repository, result.

## Findings
1. **Title.** `path:line`. Why it matters. **Not blocking** because ...

## Process
Tests before code, touches, dependencies, assertions.

## Notebook candidates
- Observation. (`path`, `<sha>`)
```

Full lane adds: "Tests against the code before the change" (table per tests commit, own `CARGO_TARGET_DIR`), "Changed existing tests" (per test, setup-only or weakened), "Public API read for bypasses", "Concurrency, five runs in a row" (table with times), and, when not valid, "What the fixer must change" (numbered items, tests first, which old commit each test must fail on, "Keep every existing assertion", which other findings stay out of the round). Re-reviews add "Re-verifying finding N of review N-1, from my own crate" and "The fix commits, and what else changed" (table of every commit since the reviewed head).

### Fix round: `fix-round-N.md`

```markdown
# MIS-NNNN fix round N

I am the coder of MIS-NNNN (or: Fixer, round N of at most 3), working the blocking finding(s) of review N at `<sha>` (`review-N.md` on `<branch>`). I worked on `<branch>`. Findings ... are not touched. The tests commit comes first, then the code commit, then this report.

## What was wrong
## What changed
## Tests, and how they fail on `<reviewed sha>`
Each new test, the worktree and target directory used, the exact failure on the old code; "No existing test or assertion changed."
## What I decided
## Commands
## Not done
```

MIS-0003's rounds used one section per item ("## Item 1: ..."), plus "Tests whose setup changed" with old line numbers.

### Notebook note: `notebook/NB-NNNN-<slug>.md`

```markdown
+++
id = "NB-NNNN"
status = "open"          # open | fixed | obsolete
source = "MIS-NNNN review, finding N"
file = "crates/<crate>/src/<file>.rs"
commit = "<short sha>"
+++

One paragraph: the observation, the consequence, and what to do or which mission takes it.
```

### Decision: `decisions/DEC-NNNN-<slug>.md`

Front matter `id`, `title`, `status` (`proposed`, `accepted`, `rejected`, `superseded`; only a human changes it), `kind` (`process`, `architecture`), optional `supersedes` / `superseded_by`; then `## Context`, `## Choice`, `## Consequences`.

---

## 7. Fonderie's mission-writer approach: what to keep, what must not come back

Fonderie (`/home/claude/factory`): `docs/missions-and-matrix.md`, `missions/README.md`, `missions/_template/mission.toml`, DEC-0079 ("Missions are written by the `mission-writer` skill, one phase at a time"), and the `fonderie-mission-writer` SKILL.md.

### Worth keeping (none of it conflicts with the direction)

- **`why`**: "What it is for, so the agent can settle details alone." Minifactory's Objective sometimes does this; making it explicit helps the coder decide where the mission left room.
- **`out_of_scope`** as a list. Minifactory puts it in prose ("Not built", "do not build"), which worked when present.
- **`assumptions`** and **`stop_when`**: "A surprise is almost always a false assumption: naming it tells the agent when to stop." Minifactory missions have stop conditions only implicitly (touches, decided). MIS-0003's false promise about forced pushes is exactly a false assumption that a named one would have surfaced.
- **Report section "Assumptions that turned out false"** ("the most useful section"). Minifactory reports have "Decisions where the mission left room" but no such section.
- **Every milestone has a result and its proof.** "If you cannot write the command, the mission is not ready." In Minifactory the proof is a checklist line a reviewer maps to a test. The rule carries over as: every checklist line must be decidable by one named test or measurement.
- **"A mission never contains its own solution. It contains the result, the boundaries and the proof."** Minifactory deliberately states design choices for the human to validate (MIS-0008), which is fine; what to keep is that the checklist states results, not implementation.
- **Context is "a short list of paths with section anchors, not 'read the docs'."** Plus: check every path exists (MIS-0008 broke this).
- **"When a decision needed by a mission does not exist, do not invent it: write the mission as `draft`, list the question, and stop."** And "When a doc contradicts the decisions, follow the decisions and flag the doc as stale."
- **Cut by ownership of `touches`; plan one phase at most; put a spike first when novelty is high** (MIS-0009 was effectively a spike and worked).
- **Sizing signals** ("More than 6 milestones: split"), as heuristics only.
- **Report to the human**: uncertain assumptions and missing decisions.
- From `docs/research/17-rust-skills-agents.md`: rules come from observed pitfalls only, short instruction files, a bug is proven by a test that fails first, never change a test to make it pass, review by a fresh sub-agent, short outputs with the error and its cause on one line. All already in Minifactory's CLAUDE.md and prompts.

### Deliberately dropped (direction.fr.md, table "Ce qu'on retire", DEC-0002, DEC-0008, DEC-0010); must not come back

- The **difficulty grid** (five criteria 0 to 3, levels N1 to N5) and **routing by model class** with `score = capacity - level - margin`: replaced by `difficulty` and `model` written by the author (DEC-0008: "There is no scorer, no automatic routing and no calibration").
- **Calibration** from results, and Fonderie's `[budget]` (`revisions_per_milestone`, `wall_hours`): "Runs reprenables, budgets de tentatives, calibration: Retire".
- **Risk tiers T0, T1, T2** and the T2 margin: "deux modes suffisent". The two lanes `light` and `full` are what remains.
- **Frozen tests by hash before the work**: replaced by the test hash recorded at "tests written" (DEC-0003).
- **Replay of checks in a clean worktree** (Fonderie's `checks.toml` run by Jig, the milestone `check` command as an automated gate): "le reviewer lance les checks lui-même".
- **Hack detectors** other than "the diff stays inside the mission's touches".
- **A reviewer from another model family**, and the **`human via mcp`** actor with its confirmation (DEC-0007 superseded by DEC-0010).
- A **missions lint** that enforces routing scores. (A lint for references, such as "every `decided` is accepted, every `context` path exists", is not excluded and would have caught three real errors.)

---

## 8. Recommendations for the skills

Each item is tied to evidence above.

### Author

1. **Bound every checklist line that guards against bad input.** Enumerate the cases ("the same cases as NB-0021", "at its edge: 2 MiB, 200 files, ...") instead of a universal ("a symbolic ref ... do[es] not stop any board"). Evidence: MIS-0008 passed first time on an adversarial subject with enumerated cases; MIS-0005 needed 4 reviews on one universal line (section 1, #4 to #7).
2. **State the threat model in the mission**: which inputs are in scope (what the CLI and the store produce, what a clone pushes) and which are not (commits crafted with git plumbing, a caller implementing a public trait against itself), unless the mission is about them. Evidence: the human ruled crafted refs out after the fact (NB-0021); MIS-0003 review 2's blocker needed a self-subverting caller.
3. **Before marking `ready`, check references mechanically**: every `decided` decision is `accepted`, every `context` path exists, every claim about git, the toolchain or CI is verified. Evidence: MIS-0010 lists superseded DEC-0007; MIS-0008's two missing files; MIS-0002's `proposed` DEC-0009; MIS-0003's false forced-push promise; MIS-0004's `ubuntu-latest`.
4. **Give every milestone requirement a checklist line, and check that milestones and checklist do not contradict each other or the current model.** Evidence: MIS-0005 "still pass unchanged" against milestone 3; MIS-0008 save at `review not-valid` against `Drive::for_mission` (NB-0048); MIS-0010 milestone 3 marker rule with no line.
5. **Name the scenario, not just the property, when a line has variants**: "in the clone, on the authority, and after a push by another clone"; "for an entity and for a counter". Evidence: the coder shortfalls of MIS-0005 (#4) and MIS-0006 (NB-0028) were exactly the unnamed-in-the-line variant.
6. **Keep Fonderie's assumptions, stop conditions and out-of-scope, in Minifactory's prose form, with no "ideally" lines (optional work goes to out-of-scope)**, and add "Assumptions that turned out false" to the report. Evidence: section 7; MIS-0008's "Not built" and MIS-0003's notes worked; MIS-0006's "ideally" signal handler could not be built under its dependency ban.
7. **Carry the previous review's findings by number, each marked in or out.** Evidence: MIS-0002, MIS-0003, MIS-0005 were built this way without dispute.
8. **Pick the lane from how adversarial the checklist is, not from the crate.** Evidence: light lane on store and sync work (MIS-0006, MIS-0009) went fine; the loops came from an open-ended line in full lane.

### Coder

9. **For each checklist line, list the scenarios the mission text names and map each to a test in the report table**, not just the line to one test. Evidence: MIS-0005 milestone 2 authority case missed; MIS-0006 counter case missed.
10. **When a line names a class (every folder, every kind of target), build the matrix first** (NB-0022) and say which cells are covered. Evidence: MIS-0005 rounds 1 to 3.
11. **Every claim in the report is measured or removed.** "Fails on the old code", "the second read is gone", "the board reports the gap" were each wrong once (MIS-0008, MIS-0005 fix rounds 2 and 3).
12. **Hand off only when every checklist line is complete**; a report that says "in progress" is not ready for review. Evidence: MIS-0009 blocker #8.
13. **Commit hygiene: `cargo fmt` before the tests commit, the tests commit compiles with stubs, and guards (role checks, gates) get their tests first like any code.** Evidence: the fmt nit was raised 4 times; MIS-0003 fix round 1 did not compile alone; MIS-0007 gate checks were written before their tests.

### Fixer (or resumed coder)

14. **Fix the class of the finding, not the instance**: before coding, list the other inputs that reach the same code path and add them to the tests. Then list what the change could break elsewhere (listings, error paths) and test that. Evidence: MIS-0005 rounds 1 to 3 each closed one instance; rounds 2 and 3 each introduced a new failure mode (listing fails on a blob; silent drop of an unreadable item).
15. **List every commit since the reviewed head**, including ones made for another reason. Evidence: MIS-0005 fix round 1 and CI commit `06a6f95`.
16. **Write the skill so a resumed coder can use it, and prefer that over a fresh fixer.** Evidence: flow-log, about 8 minutes per round against 13.

### Reviewer

17. **Block only when a checklist line is false on an input the mission puts in scope, or a CLAUDE.md rule is broken, plus one narrow exception: a reachable security defect (command or path injection) with a small fix.** A failure that needs crafted input outside the stated threat model is a finding marked "requires crafted X", non-blocking, with a suggested next mission. Evidence: #2 (should block, rule did not allow), #3, #5 to #7 (should not have blocked); MIS-0007 review shows the desired restraint.
18. **On re-review, the standard is the previous blocking findings and the checklist, nothing more.** New blockers are allowed only for a regression the fix introduced. When blocking, name the whole class and require the class matrix in one round. Evidence: MIS-0003 review 2 raised its own bar; MIS-0005 spent four reviews on one class; reviews 3 and 4 found real regressions from the fixes.
19. **Check the head is final, then keep the first screen to verdict and blockers and the review short; keep the old-code replay with its own `CARGO_TARGET_DIR` per worktree.** Evidence: MIS-0009 was reviewed on an unfinished head; FLOW.md reads only verdict and blockers, yet full-lane reviews reached 30 KB (MIS-0003 r1, MIS-0005 r1) against about 7 KB for light-lane reviews with the same verdict quality; the shared-target trap was hit twice (NB-0017, NB-0018).
20. **Maintain the notebook, not only feed it**: for each open note on files the mission touched, propose `fixed` (with the fixing commit) or `obsolete`; give every candidate a real file and commit; mark which candidates need a human decision. Evidence: 13 notes addressed but `open`, NB-0032 wrong and closed on the wrong commit, NB-0017/0018 with non-file, non-commit values.
