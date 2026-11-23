# MIS-0009 report: why the store lock test failed in CI

## The cause

The store ran `git push` even when the clone held no ref under `refs/minifactory/`. Since git 2.49, `git push --atomic --porcelain` whose refspec matches no local ref fails. It prints "No refs in common and none specified; doing nothing.", closes the connection, and receive-pack dies on the closed pipe with "the remote end hung up unexpectedly". The push then exits 1. Git 2.43 prints the same three lines and exits 0. The 2.49 release notes say that `push --atomic --porcelain` "used to ignore failures from the other side", and that this was corrected. CI runs git 2.55.0. The machine the mission ran on has git 2.43.0. That difference is why five local runs never failed.

In `lock::a_push_during_group_writes_never_sends_part_of_a_group`, the writer and the pusher start together at a barrier. When the pusher's first push runs before the writer's first `append`, the clone holds no Minifactory ref, and that push fails. When the writer wins the race, every push has something to send and the test passes. That is the "two runs out of three" and the "passes on a re-run". The CLI test `race::a_sync_never_pushes_part_of_a_mission_creation` failed on main twice for the same reason, with the same message: its first `sync` can run before `mission new` has written anything.

The cause is therefore in the store, not in the test, the authority, or a transient lock. Nothing on the authority was running at the same time.

## How it was found

1. **Local reproduction failed.** Five runs of the single test with the four CPUs saturated, on git 2.43, all passed (about 75 s each). The CI logs of the two failing runs on main (45253900698, 45278088665) showed git 2.55.0, and the second one failed in the CLI race test instead.
2. **First hypothesis, ruled out.** Git 2.54 made the "geometric" maintenance strategy the default, and receive-pack runs `git maintenance run --auto` after each push. But in the 2.55 source, `prepare_auto_maintenance` (`run-command.c`) turns maintenance off when `maintenance.auto` is unset and `gc.auto` is 0, and the test authority sets `gc.auto 0`. So the authority's maintenance was not the cause.
3. **Why the error named no cause.** The store's `reason` keeps only stderr lines that start with `error:` or `fatal:`, or contain `rejected`, and `run_git` never reads stdout. On git 2.43 I checked that the authority's own lines arrive as `remote: ...`, and that `--porcelain` prints each ref's rejection on stdout. Both are dropped. Here the line that names the cause ("No refs in common") starts with neither prefix, so it was dropped too.
4. **Building git 2.55 here was refused** by the session's permission policy, so CI was used as the 2.55 machine. A temporary diagnostic on the branch did three things: it traced every git call the store makes (`GIT_TRACE`, `GIT_TRACE_PACKET`, inherited by the local receive-pack); it printed the full stdout, stderr and trace tail of a push that failed with "hung up"; and it left every error message and every assertion unchanged. It was three commits, reverted before the test commit, so the branch tree matched `main` again (see "Commits" below).
5. **The failing run.** CI run 45283117341 (job 138072419757, git 2.55.0) failed in the CLI race test, and the dump read:

```
=== DIAGNOSTIC git push ["--atomic", "--porcelain", "--end-of-options", "origin", "refs/minifactory/*:refs/minifactory/*"] status ExitStatus(unix_wait_status(256))
=== stdout

=== stderr
No refs in common and none specified; doing nothing.
Perhaps you should specify a branch.
fatal: the remote end hung up unexpectedly
error: failed to push some refs to '/tmp/.tmpc72Szk/authority.git'

=== trace tail
22:49:28.164340 git.c:502               trace: built-in: git push --atomic --porcelain --end-of-options origin 'refs/minifactory/*:refs/minifactory/*'
22:49:28.164562 run-command.c:673       trace: run_command: unset GIT_CONFIG_PARAMETERS GIT_DIR GIT_PREFIX; 'git-receive-pack '\''/tmp/.tmpc72Szk/authority.git'\'''
22:49:28.166664 git.c:502               trace: built-in: git receive-pack /tmp/.tmpc72Szk/authority.git
22:49:28.167035 pkt-line.c:85           packet: receive-pack> 0000000000000000000000000000000000000000 capabilities^{}\0report-status report-status-v2 delete-refs side-band-64k quiet atomic ofs-delta object-format=sha1 agent=git/2.55.0-Linux
22:49:28.167064 pkt-line.c:85           packet:         push< 0000000000000000000000000000000000000000 capabilities^{}\0report-status report-status-v2 delete-refs side-band-64k quiet atomic ofs-delta object-format=sha1 agent=git/2.55.0-Linux
22:49:28.167086 pkt-line.c:85           packet: receive-pack> 0000
22:49:28.167090 pkt-line.c:85           packet:         push< 0000
=== end
```

The authority advertises no ref (`capabilities^{}` only), and the client sends no command and gives up. With exit status 1 the store reported `Rejected`, and its message kept only the last two lines.

6. **The same push on git 2.43**, by hand, against an empty bare repository from a clone with no ref under `refs/minifactory/`, prints the same three lines and exits 0.

## The fix

`push_locked` in `crates/minifactory-store/src/transport.rs` first checks whether any ref exists under `refs/minifactory/`. If none does, it returns `Ok(())` without running git. `sync` and `exchange` push through `push_locked`, so they are covered too. The check runs under the store-wide lock, as the push did, so no group write can land between the check and the push. A ref entry that cannot be read still counts as present, so the push runs and git reports the problem as before.

## Tests

`sync::a_push_with_nothing_to_send_succeeds_and_moves_nothing` (new, in `crates/minifactory-store/tests/store/sync.rs`):
- A clone with nothing pushes and syncs to an empty authority, and both stay empty.
- Then the other clone creates an entity and pushes it.
- Then the empty clone pushes again, and the authority does not change.

The test was committed alone, first (`ba8b7f6`). It passes on git 2.43, which exits 0 there, so a local scratch worktree cannot show it failing before the fix. CI on git 2.55 shows it: run 45283731956 (job 138074671759) on `ba8b7f6` failed only this test, at its first push (`sync.rs:313`), with exactly the CI error from the mission: `Rejected { command: "push", reason: "fatal: the remote end hung up unexpectedly; error: failed to push some refs to '…/authority.git'" }`. The other 84 store tests passed in that run. With the fix (`aa4be97`) it passes.

`a_push_during_group_writes_never_sends_part_of_a_group` is unchanged. Every assertion is kept, the pusher still unwraps every push and sync, and the `half_group` check still runs against every state the authority was left in. No retry was added anywhere.

| Checklist line | Covered by |
| --- | --- |
| The report names the cause with evidence from a failing run | "The cause" and "How it was found" above: the dump of CI run 45283117341, and the git 2.43 comparison |
| A new or changed test fails before the fix and passes after | `sync::a_push_with_nothing_to_send_succeeds_and_moves_nothing`: fails on `ba8b7f6` in CI run 45283731956 (git 2.55), passes with `aa4be97`. On git 2.43 it passes either way, as explained above |
| Every assertion of `a_push_during_group_writes_never_sends_part_of_a_group` is kept, and `half_group` still runs against every state | `crates/minifactory-store/tests/store/lock.rs` is identical to `main` |
| Thirty runs of `cargo test -p minifactory-store` in a row pass | **30 of 30 passed**, in a row, with the fix: on this machine (git 2.43.0, 4 CPUs, two CPU-bound shell loops running throughout), each run 85 of 85 store tests plus 1 unit and 2 doc tests, about 50 s of tests in a run. On git 2.55.0: CI run 45284325589 on `2da4c52` (the fix plus this report) passed four attempts in a row (jobs 138076714218, 138078819612, 138082141166, 138085170092), each the whole workspace |
| `fmt`, `clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass | Run locally on `aa4be97`: all pass (store 85 tests, model 153, CLI 72 + 9, doc tests) |

## Where the mission left room

- **The test or the store.** The mission asked me to decide by reproducing. The dump shows the store sending a push with nothing in it, which git 2.49 and later refuse, so the store is fixed and the race test is left as it was.
- **A push with nothing to send no longer contacts the authority.** So `push` alone, on an empty clone, does not report an unknown or unreachable remote any more. `sync` still does, because its fetch runs first, and the CLI only calls `sync`. The existing tests of bad remote names (`an_unknown_remote_is_reported_on_one_line`, `a_remote_named_like_an_option_runs_nothing`) still pass unchanged. The second one writes an entity first so the push reaches the transport.
- **The diagnostic lived only on the branch.** It was the three commits `8e387f2`, `d7117f9` and `7ed7e2d`, all inside `crates/minifactory-store/**`, and they were reverted before the test commit. The middle one briefly broke three CLI tests that check a diverged push gives a one-line message. The third commit fixed that before the reverts. No workflow file was touched.

## What I could not do

- **Reproduce on this machine.** Its git (2.43) does not fail here at all, and building git 2.55 here was refused by the session's permission policy. Every 2.55 observation comes from CI runs of this pull request.
- **Fix how errors are reported, within this mission.** The store still drops the lines that would have named this cause at once: `remote:` lines, porcelain stdout, and any other stderr line. Making `reason` keep them changes the messages the CLI tests check, so it belongs in a mission of its own (see below).

## Notebook candidates

- **`git push --atomic --porcelain` with a refspec that matches no local ref fails since git 2.49** ("No refs in common", the connection hangs up, exit 1). Git 2.43 exits 0. A push that can run before the first write must check that it has something to send. (`crates/minifactory-store/src/transport.rs`, `push_locked`)
- **The store's `reason` drops the lines that name a push failure's cause.** It keeps only `error:` and `fatal:` lines, so it loses the authority's `remote:` lines, the porcelain stdout with each ref's status, and plain lines such as "No refs in common". The CI error therefore pointed at the authority hanging up, when the client had given up. (`crates/minifactory-store/src/transport.rs`, `reason` and `run_git`)
- **"The remote end hung up unexpectedly" is not a transport failure in a local push.** It is what receive-pack prints when the client stops talking: a client-side atomic rejection (on 2.43 too, after "atomic push failed"), or a push with nothing to send. Read the whole stderr and stdout before blaming the authority. (review method)
- **When a failure only happens on the CI machine, compare tool versions first.** Here CI's git was twelve minor versions ahead, and the behaviour changed in between. (review method)
