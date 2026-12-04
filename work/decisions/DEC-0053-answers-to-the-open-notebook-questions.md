+++
id = "DEC-0053"
title = "Answers to the notebook's open questions of 2026-12-02: the stricter or smaller choice in each case"
status = "accepted"
amended_by = ["DEC-0066"]
kind = "process"
+++

## Context

On 2026-12-02 the notebook held open questions for the human, some since MIS-0006. The human asked for hardening missions that group the open notes and delegated the open decisions, asking for the most coherent and conservative choice. Conservative here means: refuse rather than guess, keep the command surface as it is, and when code and a decision disagree and the code is safe, align the decision.

## Choice

| Note | Answer |
| --- | --- |
| NB-0025 | A refusal on a held lock names the lock file. A process that holds the store lock releases it on SIGINT, SIGTERM or SIGHUP before it exits. |
| NB-0031 | No reverse index from a decision to its missions for now. |
| NB-0047 | A drive refuses files whose names commonly hold secrets: `.env` and `.env.*`, `id_rsa`, `id_dsa`, `id_ecdsa`, `id_ed25519` (without `.pub`), and names ending in `.pem`, `.key`, `.p12` or `.pfx`, at any depth. This applies DEC-0047's "no secrets"; it is a guard, not a scan of contents. |
| NB-0146, NB-0183, NB-0193 | Signal tests that wait get a deadline, and those found timing-sensitive under load are made robust without weakening what they assert. |
| NB-0152 | The sync check skips the content refs of cleaned drives, as the refspec does. |
| NB-0158 | A file where a drive folder is expected in a worktree is kept, with the warning, like an existing entry. |
| NB-0165 | `show` of a mission names the fix items it lists that the store lacks. |
| NB-0166 | Accepted as it is: the subreaper takes any orphan while a timed session runs. |
| NB-0169 | The code stands: a lost-session record may wait on the store lock. This amends DEC-0034 on that one point. |
| NB-0179 | `sync` refuses the `coder` and `fixer` roles (exit 3), as their instructions already forbid it. |
| NB-0184 | `milestone tests-written` refuses files that are not committed at `HEAD` as named, and refuses a call naming no file. |
| NB-0186 | Already answered by DEC-0040, built by MIS-0061: a human abandons any open mission with no live session. The note is closed. |
| NB-0189 | `logs -f` also stops when the session is lost by the rule that marks sessions lost. |
| NB-0191 | The hidden `run --launch` form refuses any caller that is not a `run` parent (exit 3). |
| NB-0192 | `orchestrate` has no `--dry-run`; `run --dry-run` stays. This amends DEC-0040 on that one point. |
| NB-0199 | A malformed identifier is a usage error, exit 2. |
| NB-0203 | `view --all`'s `waiting` counts what `view` lists under NEEDS YOU. |
| NB-0239 | `list` and `search --type` do not take the note types; their refusal of a note type names `minifactory notes --type <type>`. |
| NB-0240, NB-0241 | The outputs as built stand. |
| NB-0251 | The refusal names a missing initiative, or the status of a done one. |
| NB-0253 | A drive bound to a session or an initiative also requires the session's role to be the actor's role. |
| NB-0254 | A drive image needs a name before its extension. |
| NB-0257 | The `fixed` event names whoever recorded the verdict, the human included. The checklist's wording was too narrow. |
| NB-0258 | Entities written by a rule are never selected by a rule. |
| `init` example rules | They stay commented out. |
| A durable answer (DEC-0049) | `answer` takes no decision link; the human cites the question in the decision. |

## Consequences

- The notes above are grouped into hardening missions; the notes answered "stands" or "accepted" are closed by those missions with this decision as the reason.
