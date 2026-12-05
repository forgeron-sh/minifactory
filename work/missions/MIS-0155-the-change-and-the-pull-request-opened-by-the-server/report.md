# MIS-0155 report

This report covers the model, the protocol and the server part of the slice. The coder's push of its branch, in `run.rs` and `orchestrate`, is deferred until MIS-0147 PR 2 has rewritten the CLI, as the coordinator asked, and so is the coder's report reaching the server.

## What was built

The model gains two mission states, `checks` and `human`, and four events that move through them: `ChangeOpened` (review to checks, carrying the change's id), `ChecksPassed` (checks to review), `HumanRequested` (review to human) and `HumanApproved` (human to done, a human's step only). Both new states can be held or abandoned and refuse every other event. No snapshot field was added: the change's id lives in the mission's log, which is what the Checks and PR tabs of MIS-0130 will read. `ReviewRequested` still moves running to review, since the local flow (merge, reviewer) is removed by MIS-0158, not here.

The `change` module of the model names a mission's change without git words: `ChangeId`, `Head`, `Checks` with its outcome (pending, passed, failed jobs with the end of their logs), `Mergeability`, the branch name `mission_branch`, the label constant, and `change_text`, the pure function of mission, milestones, coder's report and rounds that gives the title and the body. The body lists every round, so a rewrite at a later round loses none.

The server gains `CodeBackend` (open, update, label, checks, squash merge at a head, mergeability, base) and its GitHub implementation behind the App: a JWT signed with ring buys an installation token, cached until two minutes before it ends. Configuration is an optional `[github]` table of `server.toml` (app id, installation id, key file). `change_flow` opens the change of a mission in review that has none, labels it `minifactory`, and writes `ChangeOpened` on the mission's board as a group read at the mission's sequence. A change already open for the branch is reused, so a crash between the host and the write is mended by the next pass. `watch` runs this at start and after every announced write of a project that has a repository, and says a host failure once on stderr without stopping the project.

## Differences from the mission text

The mission names reqwest and jsonwebtoken. I used ureq with rustls on ring, as the CLI's client does, and ring itself to sign the JWT, because the server then has no second HTTP stack and no second RSA implementation. Webhook signatures (hmac) are MIS-0156's. `docs/self-hosting.md` does not exist, so the `[github]` table is documented in the `server.toml` that `init` writes.

Files outside the listed touches had to change because a new state breaks every exhaustive match on it: `view/**`, `ui.rs`, `rules.rs`, `initiative.rs` and `crates/minifactory-store/tests/store/clean.rs`; the mission's touches now list them. The turn of a mission in `checks` or `human` is the human's in `run.rs`, since no agent has one there.

## Code removed

None of DEC-0093's code is removed here: the local merge and the reviewer's reruns go with MIS-0158.

## Checklist

- With the recorded GitHub, a coder's done mission gets one pull request with label `minifactory` and a body naming its milestones, and the mission is `checks`: `tests/server/github.rs`, `a_done_coder_gets_one_labelled_change_and_the_mission_moves_to_checks` (one POST to the pulls, one labels call with `minifactory`, title `MIS-0001: Server`, the milestone in the body, a second pass opens nothing, the log holds `ChangeOpened`). Also: a change already open is reused, a refusal of the host leaves the mission in review with one line, the watch opens the change of a mission that reaches review later, the JWT is RS256 with the App's id, checks at a head (failed with the log's end, passed, pending), squash merge at a head, mergeability in three answers.
- No type of the GitHub implementation appears outside its module: `git grep -n -i "github\|pull request" -- crates/minifactory-model crates/minifactory-protocol` finds only the existing workflow reader (DEC-0078) and a comment saying the model never learns what a pull request is. In the server, only `github.rs`, the config table and its wiring (`config.rs`, `main.rs`, `server.rs`) name GitHub; `code.rs` and `change_flow.rs` do not.
- The model's own tests: `flow::tests` (the four transitions, refusals, hold and abandon from the new states) and `change::tests` (title, body, rounds kept).
- Gates run here: `cargo fmt` on the touched crates, `cargo test -p minifactory-model -p minifactory-server -p minifactory-store -p minifactory-cli` (the warehouse and events tests need `duckdb` on PATH). Clippy and the full workspace suite are left to CI.

## Review

One fresh pass found no blocker. Fixed: the server alone writes `ChangeOpened`, `ChecksPassed` and `HumanRequested` (the writer refuses them from any other token, test `a_client_token_cannot_open_a_change_or_pass_the_checks`). Known and left to later slices: a mission in review whose branch was not pushed makes the host refuse the change, which is said on stderr and retried at the next write (the coder's push closes this); checks read at most 100 runs; the change id is read from the mission's log, not stored in its snapshot.

## Not proven here

The real App is not exercised: no test calls GitHub, and the manual run on a scratch repository is still to do before MIS-0156 starts relying on it. The coder's report is not on the server yet, so the body's tickets and product delta read "None" until the coder's push carries it.
