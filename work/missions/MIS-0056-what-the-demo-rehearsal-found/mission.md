+++
id = "MIS-0056"
title = "The full cycle on a fresh project needs no hand-run git step and counts no merged mission as queued"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0020", "DEC-0021", "DEC-0022", "DEC-0023", "DEC-0026"]
context = ["CLAUDE.md", "work/decisions/DEC-0021-orchestrator-defaults.md", "work/decisions/DEC-0022-a-worktree-and-a-branch-per-mission.md", "work/decisions/DEC-0026-an-interrupt-starts-nothing-new.md", "crates/minifactory-store/src/transport.rs", "crates/minifactory-cli/src/merge.rs", "crates/minifactory-cli/src/orchestrate/queue.rs", "crates/minifactory-cli/tests/cli/worktree.rs"]
touches = [
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/src/merge.rs",
  "crates/minifactory-store/src/lib.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-store/tests/store/merge.rs",
  "crates/minifactory-store/tests/store/sync.rs",
  "crates/minifactory-cli/src/merge.rs",
  "crates/minifactory-cli/src/merge/tests.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/queue.rs",
  "crates/minifactory-cli/src/orchestrate/queue/tests.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/src/agents.rs",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/sync.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/merge.rs",
  "crates/minifactory-cli/tests/cli/orchestrate.rs",
  "crates/minifactory-cli/tests/cli/orchestrate_queue.rs",
  "crates/minifactory-cli/tests/cli/overview.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "crates/minifactory-cli/tests/cli/run_questions.rs",
  "crates/minifactory-cli/tests/cli/run_detached.rs",
  "crates/minifactory-cli/tests/cli/run_push.rs",
  "crates/minifactory-cli/tests/cli/held.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/tests/cli/init.rs",
  "crates/minifactory-cli/tests/cli/agents.rs",
  "crates/minifactory-cli/tests/cli/sync.rs",
  "crates/minifactory-cli/tests/cli/flow.rs",
  "crates/minifactory-cli/tests/cli/race.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
]
drives = []
+++

## Objective

A rehearsal of the full cycle on a scratch project (2026-11-28, at `d9bb6c2`) found eight defects, each in a notebook note, each checked against the code at `ab85fd8`:
- NB-0170: an authority remote with a relative URL (`../authority.git`) fails every push of a session. The store runs git with `--git-dir` and the process's own working directory, so a relative URL is read against the mission worktree, or any subdirectory the command runs in, and names nothing.
- NB-0171: `merge` pushes nothing, while DEC-0022 (accepted) says the orchestrator "pushes the mission branch and the base branch to the authority when one is configured", and never the base to the authority's default branch (DEC-0021).
- NB-0172: a `done` mission is carried by the queue of `orchestrate` (`carried` in `orchestrate/queue.rs`) even once merged, so `overview` and `view` count it as queued and `orchestrate` with no argument visits it again.
- NB-0173: `run` of a mission role launched outside the mission's worktree runs the agent on whatever the human has checked out, and says nothing.
- NB-0174: `merge` run inside a mission worktree is refused ("it is a mission's branch, not a base") with no fix.
- NB-0175: `agents` writes `AGENTS.md` and does not say that a mission worktree sees it only once it is committed on the base.
- NB-0176: `init` excludes `/.minifactory/`, where DEC-0023 puts the tracked `.minifactory/checks.toml`, and does not say it needs `git add -f`.
- NB-0178: after a human gate, the authority sees nothing until `sync`, and nothing says so.

After this mission each is settled as written in the milestones: the store reads a relative authority URL against the main root; `merge` pushes the mission branch, and the base when it is not the authority's default branch; the queue leaves out a `done` mission whose branch is merged into the base; `run` warns outside the mission's worktree; and `merge`, `agents`, `init` and the human gates each print the line the human needs. The commands that show it are named in each checklist line.

**The human gates** (the set "each human gate" ranges over below): `decision accept`, `decision reject`, `decision supersede`, `mission ready`, `mission resolve`, `mission hold`, `mission release`, `question answer`, `drive create`, `drive caps`. `drive clean` is a human gate but already reaches the authority itself, and is not in the set.

**The mission roles** (the set "a mission role" ranges over below): `coder`, `reviewer`, `fixer`. `author` is not one: it runs on a draft, before any worktree exists.

## Scope

**Out of scope.**
- Pushing from a human gate: it would need a decision (DEC-0020 gives sessions their pushes; nothing gives them to gates). This mission prints a line instead.
- Refusing `run` outside the mission's worktree: DEC-0022 says "a human who runs `run` by hand keeps today's behaviour". This mission warns and still launches.
- Changing the exclusion `init` writes, or moving `checks.toml`: DEC-0023 names the path, and the store, drives and worktrees live under `/.minifactory/`. This mission prints the `git add -f` line.
- `merge` of an already merged mission: it stays "already merged" and pushes nothing; a failed push names `git push` as its fix instead.
- A `done` mission with no branch: it stays in the queue, as today (its merge is refused with its own message). Dropping it, for a clone that did not create the branch, is a later note.
- `view`'s acts: they call the gates' `*_in` functions, and what `view` shows after an act is unchanged.
- `docs/getting-started.md`: the supervisor updates the guide after this mission and MIS-0057.
- `cli.rs` and `main.rs`: MIS-0057 edits them in parallel. No help text needs to change here.
- Every notebook note other than NB-0170 to NB-0176 and NB-0178.

**Accepted risks.**
- The authority's default branch is read with `git ls-remote --symref <authority> HEAD`: an authority whose HEAD names a branch that does not exist yet (a fresh `git init --bare`) gives none, and the base is then not pushed. Not pushing is the side DEC-0021 leaves safe.
- An interrupt seen once the base moved stops the push (DEC-0026: no new step starts); the output says "merged, then interrupted" as today, and the human pushes by hand. Rare, and nothing is lost.
- A push of the mission branch or the base that the authority refuses leaves the authority behind the local base; the warning names the `git push` command, and nothing local is undone.
- A relative URL is read against the main root, which is where git reads it when the human runs git there. A relative URL meant for another worktree is not one git itself agrees on, and is not read that way.

**Review focus.**
- A relative URL still read against the process's directory for one remote operation: `fetch`, `push`, `push_one`, `sync`, the deletion of cleaned content, or the new branch push (milestone 1, milestone 2).
- The base pushed when it is the authority's default branch, or when that branch cannot be read (milestone 2).
- A push failure that turns a moved base into a failed merge, or loses the warning inside `orchestrate` (milestone 2).
- A `ready`, `running` or `review` mission whose branch has no commit beyond the base dropped from the queue as "merged" (milestone 3).
- The warning of `run` shown when `orchestrate` launches the session, or missing on `--dry-run` (milestone 4).

## Milestones

1. **The store reads a relative authority URL against the main root, tests first.** Every store operation that reaches a remote reads a relative URL of that remote as git does in the main worktree: `fetch`, `push`, `push_one`, `sync`, `exchange` and the deletion of cleaned drive content (exist, store `transport.rs`), from a store opened at the main root, in a subdirectory of it, and in a mission worktree (`add_mission_worktree`, exists). The main root is `Store::main_root` (exists, reuse). A store with no working tree keeps today's behaviour. Store tests in `tests/store/sync.rs`, written first and failing before: a bare authority at `<main root>/../authority.git`, the remote's URL set to the literal `../authority.git`, a record written, then `push`, `push_one` and `sync` from each of the three places put the ref on the authority, and `fetch` from the mission worktree reads a ref another clone pushed. An absolute URL still works from each place (existing tests pass unchanged). Leaves the binary proof to milestone 4. No `StoreError` variant is added in this mission: if one seems needed, stop and say so in the report.

2. **`merge` pushes the mission branch, and the base unless it is the authority's default branch, and says where to merge from, tests first.** The store gains a push of one branch to a remote (`refs/heads/<branch>` to the same name, never forced, the store's push settings of `git_in` applied) and a read of the remote's default branch through `git ls-remote --symref <remote> HEAD`, `None` when HEAD names nothing. After the base moved and only when no interrupt was seen, `merge` with an authority set (`store.authority()`, exists) pushes `minifactory/<MIS-ID>` and prints `pushed minifactory/<MIS-ID> to <authority>`; then the base: when the default branch is the base, it prints `<base> not pushed: it is the default branch of <authority>; git push <authority> <base> publishes it`; when none, `<base> not pushed: the default branch of <authority> cannot be read; git push <authority> <base> publishes it`; otherwise it pushes it and prints `pushed <base> to <authority>`. A push that fails (refused, unreachable, an authority that names no remote) is one stderr warning, `<branch> not pushed to <authority>: <cause>; git push <authority> <branch>`, with `merged: true` and exit code 0. JSON gains `"pushed"`: the branches the authority took, `[]` with no authority. Without an authority nothing is pushed and the text is today's. The push is a step of `proceed` (DEC-0026): a unit test in `src/merge/tests.rs` with the fake steps shows it runs once after the move, and never when an interrupt was seen after the move. `orchestrate`'s merge step says the push lines after its merge line and writes each warning of the merge on stderr. A merge refused because the current branch is a mission's (`MergeOntoMissionBranch`, exists) gets the fix `cd <main root>, then minifactory merge <MIS-ID>`. Binary tests first in `tests/cli/merge.rs` (authority HEAD on the base; on `trunk`; unborn; a diverged `minifactory/MIS-0001` on the authority; no authority; run from the mission worktree) and `tests/cli/orchestrate.rs` (authority HEAD on the base; a refused push), store tests in `tests/store/merge.rs` for the push and the read.

3. **The queue leaves out a `done` mission whose branch is merged into its base, tests first.** The store gains a query that says whether a mission's branch is merged into the base, with the rule of `Prepared::AlreadyMerged` in `prepare_merge` (exists), shared, not copied: true when `refs/heads/minifactory/<MIS-ID>` exists and has no commit that the base lacks; false when the branch does not exist, has such a commit, or the current branch is detached or a `minifactory/` branch. No model state is added. `Candidate` (`orchestrate/queue.rs`) gains `merged: bool`, filled by `queue_of` for `done` missions only (false for every other state); `build` leaves out a `done` candidate with `merged` true, and every other candidate exactly as today. `overview` and `view` read the queue through `queue_of` (exists), so their counts follow. Unit tests first in `orchestrate/queue/tests.rs`: `done` and merged left out; `done` and not merged kept; `ready`, `running` and `review` with `merged` true kept, in today's order. Store tests in `tests/store/merge.rs` for the query: no branch, a branch ahead, a branch with no commit of its own, after `move_base`, on a detached HEAD. Binary tests in `tests/cli/orchestrate_queue.rs` and `tests/cli/overview.rs`: two missions merged by `orchestrate`, then `orchestrate` with no argument prints `nothing to orchestrate` and exits 0 with no `carrying` line, and `overview` shows `queued 0`; a `done` mission whose branch has a commit the base lacks still shows `queued 1` and is merged by `orchestrate`.

4. **`run` of a mission role outside the mission's worktree warns and still launches, and a relative authority URL works end to end, tests first.** When the role is a mission role and the worktree the command runs in is not the mission's (`Store::mission_worktree`, exists; the expected path is `<main root>/.minifactory/worktrees/<MIS-ID>`), `run` writes one stderr line before it launches, and keeps it as a warning of `--dry-run`: `<MIS-ID> <role> runs in <dir>, not in the mission's worktree <path>: minifactory worktree <MIS-ID>, then run it from <path>`. The launch, the session records and the exit code are today's. No line from the mission's worktree, a subdirectory of it, or for `author`. `orchestrate` launches `run` in the worktree (exists), so it prints no such line. Binary tests first in `tests/cli/run.rs`, with `Setup::run_with` (exists) for the directory: coder, reviewer and fixer from the main tree (launch and `--dry-run`) print it; coder from the worktree and from a subdirectory of it, and `author` from the main tree, do not. In `tests/cli/run_push.rs`, the coder run from its worktree with the authority's URL `../authority.git` (relative to the main root) puts `refs/minifactory/sessions/SES-0001` on the authority and prints no push warning; in `tests/cli/sync.rs`, `sync` from a subdirectory of the main tree with that URL succeeds. An existing test whose assertion on `run`'s stderr fails only because of the new line drops that one line before comparing, through one helper in `tests/cli/common.rs`; no other change to it. If an existing test needs any other change, stop and say so in the report.

5. **`agents`, `init` and each human gate print the line the human needs, tests first.** `agents` (not `--check`), when the file it wrote differs from `AGENTS.md` in `HEAD` of its worktree or `HEAD` has none, adds the line `AGENTS.md is not committed: mission worktrees start from the base and see it once it is; git add AGENTS.md, then git commit`, and JSON `"committed": false`; equal, no line and `"committed": true`; `--check` unchanged. `init`, when `.minifactory/checks.toml` is not in the index of its worktree, adds the line `merge reads .minifactory/checks.toml, which this exclusion hides: once it exists, git add -f .minifactory/checks.toml`, and JSON `"checks_tracked": false`; tracked, no line and `true`; no working tree, no line and `null`. Each human gate, run through the binary with `minifactory.authority` set, ends its text with `not sent to <authority>: minifactory sync sends it` and has `"sent": false` in JSON; without an authority, its text and JSON are today's. Binary tests first: `tests/cli/agents.rs` (uncommitted, then committed), `tests/cli/init.rs` (untracked, then after `git add -f`), `tests/cli/sync.rs` (each human gate with an authority, the authority's refs unchanged after it; one gate without; `drive clean` with an authority prints no such line). The existing one-line assertions of `tests/cli/agents.rs` and `tests/cli/init.rs` that the new line breaks are changed to expect it, and nothing else in them.

## Checklist

- [ ] With the authority's URL the literal `../authority.git`, a bare repository at `<main root>/../authority.git`, `Store::push`, `push_one` and `sync` put the written ref on the authority, and `fetch` reads a ref pushed by another clone, from a store opened at the main root, in a subdirectory of it, and in a mission worktree; shown by store tests in `tests/store/sync.rs` that fail before the change (milestone 1).
- [ ] With an absolute authority URL, the existing tests of `tests/store/sync.rs` pass unchanged (milestone 1).
- [ ] The coder run from its mission worktree with the relative URL puts `refs/minifactory/sessions/SES-0001` on the authority with no push warning, and `sync` run from a subdirectory of the main tree with that URL exits 0; shown by binary tests in `tests/cli/run_push.rs` and `tests/cli/sync.rs` that fail before the change (milestone 4).
- [ ] With an authority whose HEAD names the base, `merge` moves the base, puts `refs/heads/minifactory/MIS-0001` on the authority at the local branch's commit, leaves the authority's base unchanged, prints `pushed minifactory/MIS-0001 to <authority>` and the line `<base> not pushed: it is the default branch of <authority>; git push <authority> <base> publishes it`, exits 0, and gives `"pushed": ["minifactory/MIS-0001"]`; shown by a binary test in `tests/cli/merge.rs` (milestone 2).
- [ ] With an authority whose HEAD names `trunk` and a base `main`, `merge` pushes both branches, the authority's `main` is the merge commit, and `"pushed"` lists both; with an authority whose HEAD names a branch that does not exist, the base is not pushed and the line says the default branch cannot be read; shown by binary tests in `tests/cli/merge.rs` (milestone 2).
- [ ] When the authority refuses the mission branch (it holds a diverged `minifactory/MIS-0001`) or cannot be reached, `merge` exits 0 with `"merged": true`, the base moved and the worktree removed as today, and stderr holds one line per branch not pushed naming `git push <authority> <branch>`; shown by binary tests in `tests/cli/merge.rs` (milestone 2).
- [ ] Without an authority, `merge` attempts no push, its text and exit code are today's, its JSON has `"pushed": []`, and every existing test of `tests/cli/merge.rs` passes unchanged (milestone 2).
- [ ] The push runs once after the move of the base, and does not run when an interrupt is seen after the move; shown by unit tests in `src/merge/tests.rs` with the fake steps (milestone 2).
- [ ] `orchestrate MIS-0001` with an authority whose HEAD names the base prints the push lines after its merge line and leaves the mission branch on the authority; with a push the authority refuses, it exits 0 merged and writes the push warning on stderr; shown by binary tests in `tests/cli/orchestrate.rs` (milestone 2).
- [ ] The store's branch push refuses a branch that does not move forward on the remote and leaves it unchanged, and the default-branch read gives `main`, `trunk`, or none for a HEAD that names a missing branch; shown by store tests in `tests/store/merge.rs` (milestone 2).
- [ ] `merge MIS-0001` run in the mission's worktree exits 1 with a failure whose fix names the main root and `minifactory merge MIS-0001`, and the base and the mission branch are unchanged; shown by a binary test in `tests/cli/merge.rs` (milestone 2).
- [ ] The store's merged query is false with no branch, with a branch that has a commit the base lacks, and on a detached HEAD, and true for a branch with no commit of its own and after `move_base`; shown by store tests in `tests/store/merge.rs` (milestone 3).
- [ ] `queue::build` leaves out a `done` candidate with `merged` true, keeps a `done` candidate with `merged` false, and keeps `ready`, `running` and `review` candidates with `merged` true in today's order; shown by unit tests in `orchestrate/queue/tests.rs` that fail before the change (milestone 3).
- [ ] After `orchestrate` merged two missions, `orchestrate` with no argument prints `nothing to orchestrate`, exits 0 and prints no `carrying` line, and `overview` shows `queued 0`; a `done` mission whose branch has a commit the base lacks shows `queued 1` and is merged by `orchestrate`; shown by binary tests in `tests/cli/orchestrate_queue.rs` and `tests/cli/overview.rs` that fail before the change (milestone 3).
- [ ] `run` of `coder`, `reviewer` and `fixer` from the main tree, as a launch and as `--dry-run`, writes the one stderr line naming the mission's worktree path and `minifactory worktree MIS-0001`, and still launches (or plans) as today; shown by binary tests in `tests/cli/run.rs` (milestone 4).
- [ ] `run` of the coder from the mission's worktree and from a subdirectory of it, and `run` of `author` from the main tree, write no such line, and `orchestrate`'s successful run still has empty stderr (existing test in `tests/cli/orchestrate.rs`); shown by binary tests in `tests/cli/run.rs` (milestone 4).
- [ ] Each existing test changed for the new `run` line differs from before only by dropping that line through the shared helper; checked by the reviewer with `git diff` on the files of `tests/cli/` (milestone 4).
- [ ] `agents` on an uncommitted `AGENTS.md` prints the `git add AGENTS.md` line and `"committed": false`; after the file is committed, `agents` prints one line and `"committed": true`; `agents --check` output is unchanged; shown by binary tests in `tests/cli/agents.rs` (milestone 5).
- [ ] `init` with `.minifactory/checks.toml` untracked prints the `git add -f .minifactory/checks.toml` line and `"checks_tracked": false`; after `git add -f` it prints one line and `true`; shown by binary tests in `tests/cli/init.rs` (milestone 5).
- [ ] Each human gate of the set in the Objective, with an authority set, ends its text with `not sent to <authority>: minifactory sync sends it`, has `"sent": false`, and leaves the authority's refs unchanged; without an authority its text and JSON are today's; `drive clean` with an authority prints no such line; shown by binary tests in `tests/cli/sync.rs` (milestone 5).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0022 gives the push of both branches and keeps `run` by hand as it is; DEC-0021 forbids pushing to the authority's default branch without a human; DEC-0026 says no step starts after an interrupt, which makes the push a step of `proceed`. Store `transport.rs` holds `git_in`, through which every remote operation runs, and the push settings a branch push reuses. CLI `merge.rs` holds `proceed`, `Steps`, `merged` and the error mapping. `orchestrate/queue.rs` holds `Candidate`, `build` and `carried`. `tests/cli/worktree.rs` shows a `run` started in the mission worktree with `Setup::run_with`.

**Choices made by the author** (the human delegated them).
- NB-0170: the URL is read against the main root rather than refused at `init`: a refusal at `init` misses a URL set after it and repos already set up, while reading against the main root fixes every operation, `sync` from a subdirectory included. Git itself reads it there when the human runs git in the main tree (verified with git 2.43: `ls-remote` of `../authority.git` fails from a worktree, with or without `--git-dir`, and works with the main root as working directory).
- NB-0171: DEC-0022 as written. The default branch is read from the authority itself, not from `refs/remotes/<authority>/HEAD`, which a clone sets once and never updates. When it cannot be read, the base is not pushed. Each branch is pushed on its own, so a refused base does not stop the mission branch. A failure is a warning, never a failed merge: the base has moved.
- NB-0172: "merged" comes from git with `merge`'s own rule, so `merge` saying "already merged" and the queue leaving the mission out never disagree. Only `done` missions are tested: a running mission's fresh branch has no commit of its own and must stay queued.
- NB-0173: a warning, not a refusal, because DEC-0022 keeps `run` by hand as today. The existing run tests launched from the main tree get the line; they drop it through one helper rather than move to a worktree, so what they test does not change.
- NB-0174: the fix line names the main root, read from the store.
- NB-0175 and NB-0176: a printed line, conditional on git's state, so a repository already set up sees nothing new. `init` keeps its exclusion: DEC-0023 fixes the path, and a negated pattern would change what every worktree's git status shows.
- NB-0178: a printed line, no push: pushing on human gates needs a decision. The line is added by the commands, not by the `*_in` functions `view` calls.
- Difficulty high: the store's transport, the merge order of DEC-0026, `orchestrate` and `run` are crossed, and a push's outcome depends on a remote; the tests still decide every line. One mission, as the human asked: five milestones fit.

**Existing code to reuse.** `Store::main_root`, `mission_worktree`, `add_mission_worktree` (store `worktree.rs`); `prepare_merge`'s ancestry test (store `merge.rs`, make it shared); `git_in` and `push_reason` (store `transport.rs`); `crate::sync::authority` (CLI `sync.rs`) to check the authority names a remote; `warn_now` and `Output::warn` (CLI `output.rs`); `Failure::store_or` (CLI `failure.rs`); `Setup::run_with` (`tests/cli/run.rs`); the bare authority of `tests/cli/common.rs` (a bare authority and two clones) and `logged_authority` in `tests/cli/run_push.rs`; `crate::orchestrate::check` and `Fx` in `tests/cli/orchestrate_queue.rs`.

**Exhaustive matches.** No enum of this project gains a variant. `Candidate` gains a field: its literals are in `orchestrate.rs` and `orchestrate/queue/tests.rs`. `Steps` gains a method: its implementors are `Real` in `merge.rs` and the fake in `merge/tests.rs`. Searched at `ab85fd8`.

**Coordination.** MIS-0057 runs in parallel and edits `cli.rs`, `main.rs`, a new module and `docs/getting-started.md`. None of them is in `touches`.

**Stop conditions.** Stop and say so in the report when:
- a `StoreError` variant, a model state or a new dependency seems needed;
- a file outside `touches` must change, `cli.rs` and `main.rs` included;
- an existing test must change other than as milestones 4 and 5 allow;
- pushing the base would be needed where it is the authority's default branch.

**Notebook.** Settles NB-0170, NB-0171, NB-0172, NB-0173, NB-0174, NB-0175, NB-0176 and NB-0178. NB-0018 (a new test must fail on the old code) applies.

**Amendment (supervisor, 2026-11-28, before launch).** `tests/cli/flow.rs`, `tests/cli/race.rs` and `tests/cli/questions.rs` are added to `touches`, for one purpose only: an existing assertion on the exact output of a human gate run with an authority set may take the new NB-0178 line, through the shared helper of `tests/cli/common.rs`. No other change in those files.
