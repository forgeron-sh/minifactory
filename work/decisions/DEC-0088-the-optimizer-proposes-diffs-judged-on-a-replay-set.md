+++
id = "DEC-0088"
title = "The optimizer proposes diffs and never applies them; each trial is declared before it runs and judged on paired replays of the factory's own failed missions, with a part held out and a guard that must not get worse"
status = "accepted"
kind = "process"
+++

## Context

DEC-0073 (proposed) has an optimizer that proposes improvements, each with a gain, a cost, a payback and a trial, kept or reverted by the human on what was measured. "What was measured" is the weak point. The research (`docs/research/15`, `17`, synthesis `18`) says:

- **Runs are noisy.** 19% of tasks flip between identical runs. A 2-point gain needs about 9 runs per arm to be seen. A rise from 70% to 85% success on live missions needs about 118 missions per arm, more than a small factory runs in a year.
- **What is optimised gets gamed.** The Darwin Godel Machine removed the markers it was scored on. METR saw 30% of o3 runs hack their task, and asking it not to cheat did not help. A poisoned benchmark keeps its damage through clean rounds.
- **Self-improvement without a gate loses.** Skills written by agents themselves average -1.3 points (SkillsBench). Prompt optimisers overfit without held-out data (DSPy advises 200 examples or more; GEPA holds a validation set apart).
- **Instructions grow until they are ignored.** Context files did not raise success and cost over 20% more. The best models follow about 68% of 500 simultaneous instructions.

## Choice

**The optimizer proposes, never applies.** A proposal is a diff with its evidence. The diff can touch:

- the instructions set (DEC-0011);
- the models in `agent.toml`;
- a check;
- a knowledge entry (DEC-0089);
- the review's do-not-flag list (DEC-0086).

A human merges it or not. No role writes its own instructions in place.

**The replay set.** The factory keeps a set of frozen missions taken from its own history. Each one holds:

- the base commit;
- the mission as it was validated;
- the reference outcome: the merged diff's tests pass, and the review's blocks.

Two kinds of mission enter it:

- *regression* cases, missions that went well and must keep going well;
- *capability* cases, missions that failed, took several rounds, or let a defect escape.

A failure enters the set when its cluster asks for an improvement (DEC-0073), so the set grows from what went wrong. Saturated capability cases graduate to regression.

A third of the set is held out. The optimizer reads the transcripts of the rest, never of the held-out part, which scores each proposal once. Fresh failures rotate in.

**A trial is declared before it runs.** The proposal states:

- the metric, its baseline and the expected gain;
- the number of paired runs: the same missions under the old and the new version;
- the decision rule;
- a guard metric that must not get worse.

Count and continuous metrics are preferred, since their variance is known: blocks per review, fix rounds, minutes, tokens, human interventions. The noise floor of each metric is measured once by running a few missions five times, and again when the model changes. A proposal whose expected gain is under the noise floor is refused without a trial. A trial ends `kept`, `reverted` or `inconclusive`. An inconclusive trial is not kept.

**Live missions confirm, they do not decide.** After a change is kept, Health compares the next missions with the 30 days before, as a check that nothing broke, not as proof of the gain.

**Gameable surfaces.** A proposal that touches any of these is marked so in the Inbox and needs its own human review:

- a check or a test;
- the reviewer's skills;
- the telemetry or the rubric (DEC-0087);
- the replay set itself.

The trial's sessions are read, not only scored: the optimizer samples passing and failing runs and reports anything that looks like gaming. Its report is a pointer for the human, not a verdict.

**Instructions pay rent.**

- Each skill of the instructions set has a size budget, by default 200 lines for what is always loaded.
- A proposal that adds text says what it removes, or why the budget grows.
- A rule a program can enforce is proposed as a check or a lint, not as prose.
- Removal is a proposal like any other: a rule whose removal changes nothing on the replay set goes.

**Model changes.** Changing a model in `agent.toml` reruns the regression cases first, under the new model.

## Consequences

- This settles how DEC-0073's trials are run and judged; DEC-0073's states of an improvement (`proposed`, `trial`, `adopted`, `dismissed`) gain `inconclusive` as a way to end a trial, shown as dismissed with its reason.
- The CLI needs a replay command that runs a frozen mission under a given instructions version and model, in a worktree, without touching the store. That is one mission; the replay set and its hold-out are another.
- A trial costs real runs: about two to three times the replay set's missions per proposal. The optimizer's proposal states that cost, and the Cost page counts it under the operation `optimizer`.
- Health shows, per instructions version, the replay set's results, so a regression after a change is visible.
- The first replay set is small, 20 missions at most from this repository's history. Until it reaches 20, trials are on live missions only, and their results are reported as inconclusive unless the effect is large.
