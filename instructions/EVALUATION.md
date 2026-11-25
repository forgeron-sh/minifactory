# Comparing two versions of the instructions

A version is called better only on a paired comparison: both versions replay the same missions, on the same model, in the same lane, and a speed gain counts only if the quality guardrails hold.

## Measures for a release report

| Measure | Definition | Use |
| --- | --- | --- |
| Agent minutes to a clean merge | Sum of the session times of coder, reviewers and fixes. A run that fails the hidden tests or does not end valid counts as twice the mission's time cap. | Headline, as the ratio B/A per mission |
| Hidden tests | The final code passes a frozen test set the coder never sees. | Guardrail: no new failure |
| Seeded-defect recall | Seeded defects the reviewer blocks while naming the mechanism, over seeded defects. | Guardrail: not lower by more than 10 points |
| False blocks | Clean diffs, with no seeded defect, that the reviewer blocks, over clean diffs. | Guardrail: not higher by more than 10 points |
| Rule compliance | The code rules of `CLAUDE.md` hold in the final diff, checked by script. | Guardrail: 100% for both |
| First-pass valid rate | Missions valid at the first review, over missions reviewed. | Reliability |
| Fix rounds per mission | Fix rounds, not reviews. | Reliability |
| Checklist met at first review | Lines the first review marks true with a covering test, over lines. | Coder completeness |

First-pass valid rate rises when the reviewer gets more lenient. Read it only next to recall and false blocks.

## Suite

- Replay missions, from the repository's history at a pinned base commit. Tuning set: MIS-0001, MIS-0006, MIS-0007. Control set, not read while tuning: MIS-0002, MIS-0003, MIS-0008.
- Seeded review tasks: 12 tasks where a correct merged implementation was altered, with the answer known, plus 4 clean diffs. Take the defects first from past blocking findings.
- Each replay starts from a fresh clone at the base commit, with later history and later notebook notes removed.
- Before a mission enters the suite: the hidden tests accept the merged solution and reject a run that does nothing.

## Protocol

1. Write the changelog entry first: the change, the expected effect, the measure, the number of runs. No stopping early when the numbers look good.
2. Run A and B on the same missions, same model identifier, same harness version, same lane, in the order A, B, B, A over the same days.
3. Per mission, average the logarithm of the clean time over the runs of each version, and take the difference B minus A.
4. The headline is the exponential of the mean difference, with a 95% t interval over missions. Report every per-mission ratio under it.
5. Rates are compared in percentage points, never as a relative percentage.
6. Check the guardrails, and that the control set moves in the same direction.

## What may be claimed

"vB used X% less agent time to a clean merge than vA (95% CI a to b), on N missions, model M" only when the interval excludes no change, the guardrails hold and the control set agrees. Otherwise: "no difference detected", with the interval.

## Tiers

| Tier | When | Content |
| --- | --- | --- |
| Static | every edit | script: required sections present, size, no contradiction with `CLAUDE.md` |
| Quick | every change of behaviour | 8 seeded tasks, 4 clean diffs, one replay of MIS-0001, one run per version |
| Full | every release | the 6 replay missions and the whole seeded suite |

## Limits

With 6 missions only large effects can be shown. Start with the current version against itself to measure run-to-run noise, then decide how many missions a 20% claim needs. Live missions never support a percentage claim alone, because the missions differ between versions.

## Log columns to add to the flow log

Instructions version and hash, exact model identifier, agent minutes apart from elapsed minutes, reviews and fix rounds in two columns, blocking findings raised then confirmed or rejected, checklist lines met at first review, escaped defects filled in later.
