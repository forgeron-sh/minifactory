# Flow log

One row per mission. Minutes are from the coder's launch to the merge. "Blocking" counts the blocking findings that the reviews found.

| Mission | Lane | Sessions | Minutes | Blocking found | Rounds | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| MIS-0001 | full (before lanes) | 2 | about 25 | 0 | 1 | model, 9 non-blocking findings |
| MIS-0002 | full (before lanes) | 2 | about 55 | 0 | 1 | model, 10 non-blocking findings |
| MIS-0003 | full (before lanes) | 6 | about 145 | 2 | 3 | store, 4 distinct defects found across the reviews |
| MIS-0004 | none | 1 | about 20 | 0 | 0 | CI, no review; the one failure was the runner label, found by the CI itself |
| MIS-0005 | full | 7 | about 270 | 2 + 1 in round 4 accepted | 4 reviews, 3 fix rounds | store hardening; the resumed coder fixed in about 8 minutes per round against 13 for a new fixer; round 4 left two crafted-ref cases, accepted on a human's decision (NB-0021) |
| MIS-0006 | light | 2 | about 31 | 0 | 1 | CLI read, 1 non-blocking finding (NB-0028); one coder, one reviewer pass, no fix round. Against MIS-0005 (full, about 270 minutes, 4 reviews) the light lane gave the same kind of result for a smaller, less adversarial scope |
| MIS-0007 | full | 2 | about 68 | 0 | 1 | CLI write, valid at the first review, 2 non-blocking findings (NB-0033, NB-0034) and 6 notebook candidates; the coder took about 40 minutes, the reviewer about 17 |
| MIS-0008 | full | 2 | about 80 | 0 | 1 | drives; valid at the first review with 9 non-blocking findings (NB-0043 to NB-0048); its CI failed once on the store push bug that MIS-0009 found |
| MIS-0009 | light | 2 | about 70 | 1 (a missing count in the report, no code) | 1 | the flaky lock test was a real store defect: a push with nothing to send fails on git 2.49 and later; found with CI as the reproduction |
| MIS-0010 | full | 3 | about 90 | 1 (--timeout overflow panics after spawn and orphans the session) | 2 | minifactory run; fixed in one round by the same coder; 6 notebook notes (NB-0049 to NB-0054). Three of the milestone 3 tests were written after the code, noted by the reviewer |

Recount: `docs/research/07-internal-history.md` (2026-11-24) counts 3 blocking findings for MIS-0003, not 2, and 4 for MIS-0005, one per review, not "2 + 1". The rows above are left as written.

## Since instructions 1.0.1 (DEC-0011)

Agent minutes are the sum of the session times; elapsed minutes run from the coder's launch to the merge. "Blocks" are raised / confirmed by the next review or the human. "First review" is the checklist lines the first review marks true with a covering test, over all lines.

| Mission | Instructions | Model | Lane | Sessions | Agent min | Elapsed min | Reviews | Fix rounds | Blocks | First review | Escaped later | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| MIS-0011 | 1.0.1 | claude-opus-5-5 | light | 2 | about 11 (coder 7, reviewer 4) | 37 to the verdict, not merged | 1 | 0 | 0 / 0 | 12 of 12 | | search; valid at the first review, no chore; 3 notes (NB-0055 to NB-0057, one pre-existing defect); orchestrator delay of about 27 min between the coder and the reviewer, from worker restarts on its side |
| MIS-0012 | 1.0.1 | claude-opus-5-5 | full | 3 | about 26 (coder 22 with a stop of 8, reviewer 4) | 76 to the verdict | 1 | 0 | 0 / 0 | 15 of 15 | | drive diff; valid at the first review; the coder stopped once on an author gap (a new StoreError variant needs an arm in every exhaustive match of the CLI, three files were outside touches), widened at df79703; 3 notes (NB-0058 repeats NB-0035; NB-0059, NB-0060); orchestrator delay of about 45 min before the reviewer, from an interrupted launch |
| MIS-0013 | 1.0.1 | claude-opus-5-5 | full | 3 | about 34 (coder 28 with a stop of 10, reviewer 6) | 44 to the verdict | 1 | 0 | 0 / 0 | 9 of 9 | | strict role marker (DEC-0012); valid at the first review; the coder stopped once on an author gap (boundary.rs passed the marker human), widened at abf8dfe; NB-0035 and NB-0058 fixed; 1 note (NB-0061) |
| MIS-0014 | 1.0.1 | claude-opus-5-5 | full | 2 | about 22 (coder 12, reviewer 10) | 26 to the verdict | 1 | 0 | 0 / 0 | 10 of 10 | | run hardening; valid at the first review; NB-0050, NB-0053, NB-0054 fixed; 1 note (NB-0062); ran in parallel with MIS-0015 |
| MIS-0015 | 1.0.1 | claude-sonnet-5-5 | light | 2 | about 8 (coder 4, reviewer 4) | 19 to the verdict | 1 | 0 | 0 / 0 | 6 of 6 | | no panic on a closed pipe; first mission on sonnet, valid at the first review; NB-0057 fixed; 2 notes (NB-0063, NB-0064); GitHub returned 500 on its PR, merged locally |
| MIS-0016 | 1.0.1 | claude-opus-5-5 | full | 2 | about 15 (coder 10, reviewer 5) | 19 to the verdict | 1 | 0 | 0 / 0 | 8 of 8 | | agent config in the user's config directory (DEC-0013); valid at the first review; NB-0052 fixed; 2 notes (NB-0065, NB-0066); ran in parallel with MIS-0017 |
| MIS-0017 | 1.0.1 | claude-opus-5-5 | light | 2 | about 10 (coder 6, reviewer 4) | 14 to the verdict | 1 | 0 | 0 / 0 | 9 of 9 | | AGENTS.md from the accepted decisions; valid at the first review; 3 notes (NB-0067 to NB-0069) |
| MIS-0019 | 1.0.1 | claude-opus-5-5 | light | 2 | about 13 (coder 9, reviewer 4) | 18 to the verdict | 1 | 0 | 0 / 0 | 10 of 10 | | missions record touches, minifactory notebook with an optional filter (DEC-0015); valid at the first review; 3 notes (NB-0070 to NB-0072) |
| MIS-0018 | 1.0.1 | claude-opus-5-5 | full | 2 | about 41 (coder 29 with a stop of 3, reviewer 12) | 42 to the verdict | 1 | 0 | 0 / 0 | 10 of 10 | | drive clean (DEC-0014); valid at the first review; the coder stopped once on an author gap (ref deletion goes through write.rs, a Refusal in progress.rs), widened at 5a1a0c0; 5 notes (NB-0073 to NB-0077); merging with MIS-0019, run in parallel, needed three StoreError arms in notebook.rs, added by the orchestrator |
| MIS-0020 | 1.0.1 | claude-opus-5-5 | full | 2 | about 28 (coder 21 with a stop of 4, reviewer 7) | 39 to the verdict | 1 | 0 | 0 / 0 | 7 of 7 | | session entity (DEC-0016); valid at the first review; the coder stopped once on an author gap (tests/store/group.rs needed the Session arm), widened at 04f6810; 3 notes (NB-0078 to NB-0080); fmt, clippy and 620 tests pass on the merge |
| MIS-0021 | 1.0.1 | claude-opus-5-5 | full | 3 | about 38 (coder 12, reviewer 7, fix round 11, reviewer 8) | 54 to the verdict | 2 | 1 | 1 / 0 | 10 of 11 | | run writes sessions (DEC-0016); first `not valid` since 1.0.1: a slow push to the authority was charged to the agent's --timeout, reproduced by the reviewer with an ssh authority that waits; fixed in round 1 by the resumed coder, valid at review 2; NB-0051 fixed; 5 notes (NB-0083 to NB-0087, review 1 note 1 and review 2 note 1 merged as NB-0083) |
| MIS-0023 | 1.0.1 | claude-opus-5-5 | full | 2 | about 32 (coder 17, reviewer 15) | 43 to the verdict | 1 | 0 | 0 / 0 | 8 of 8 | | drive caps per drive (DEC-0018); valid at the first review; ran in parallel with MIS-0021, merged without conflict; 2 notes (NB-0081, NB-0082); fmt, clippy and 658 tests pass on the merge of both |
| MIS-0022 | 1.0.1 | claude-opus-5-5 | full | 2 | about 26 (coder 17, reviewer 9) | 33 to the verdict | 1 | 0 | 0 / 0 | 10 of 10 | | questions through the inbox (DEC-0017), entity, ask, answer and reads; run's part split off to MIS-0025; valid at the first review; ran in parallel with MIS-0024 on disjoint files; 3 notes (NB-0088 to NB-0090), a second occurrence added to NB-0079; fmt, clippy and 701 tests pass on the merge |
