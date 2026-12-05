# MIS-0172 report

The spike is written in `work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md`. Its answer is no-go for a `cloud` pool built on Claude Code sessions in Anthropic's cloud, and a conditional go for Claude Managed Agents under a new decision.

The four things DEC-0103 asks of a delegated session are to start it on the job's repository and branch with a prompt, to give it the job's token alone, to follow it so the lease is renewed while it lives, and to stop it and return the job when it ends. The spike found four documented surfaces. `claude --cloud` starts and steers a session but only with the human's claude.ai sign-in, and nothing reads a session's state or stops it. The scheduled task API trigger starts a session with a start-only token, with the repository and branch fixed by the task, a single free text per fire, 30 fires per hour per task and no idempotency. Self-hosted environments change where sessions execute, on Team and Enterprise plans only, not how a program follows them. Claude Managed Agents does all four through the Claude API, with a per-session vault that keeps the job token out of the sandbox, but it is Anthropic's agent harness rather than Claude Code, billed to an API account and in beta. A public session API for claude.ai sessions was requested and closed as not planned.

No end-to-end run was made. The mission allows only credentials the human gives for the spike, and none was given; starting a session with `claude --cloud` in this container would have used the human's own account. The report says so, describes the run worth making on Managed Agents and what to measure, and gives the documentation's limits and Anthropic's published prices instead of measured timings.

The mission was refreshed before it was set `ready`. Its code touches, the `rmcp` note and the test made false belong to MIS-0171 and MIS-0173, so its touches now hold only the spike's folder and its own; DEC-0105 left its context and DEC-0104 joined it, for the job token. The cargo line of the checklist became a line that the spike changes no code, since none is changed.

Nothing in a decision listed as decided looks wrong. One point for the human: whether to write a decision that makes Managed Agents the backend of `cloud` pools. Until one is accepted, MIS-0173 takes its no-go branch and refuses `kind = "cloud"` by name.

## Checklist

- The spike report exists, names each way it found with its source link, gives the timings of the one tried end to end, and ends with go or no-go and its reason: `work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md`, sections "What exists" (four ways, each with its links), "What was tried" (no run, and why, so no measured timings) and "Verdict".
- The spike changes no code: `git diff --stat origin/main` lists only the spike, `mission.md` and this report:

  ```
   .../mission.md                                     | 22 +++---
   .../report.md                                      | 17 +++++
   work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md  | 84 ++++++++++++++++++++++
   3 files changed
  ```

- The report maps each checklist line to what proves it: the two lines above.
