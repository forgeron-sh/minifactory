# MIS-0003 review, round 3

Reviewer: a fresh agent, under DEC-0002. I did not write the code, the earlier reviews or the fixes. Branch reviewed: `claude/mis-0003-store` at `dd43834` (fix round 2 on top of review 2 at `cd2bbaf`). I did not edit code or tests. Every scratch crate, worktree and target directory lived outside the repository, in the session scratchpad; the two worktrees were removed afterwards. Toolchain 1.93.0 (pinned by `rust-toolchain.toml`), git 2.43.0.

## Verdict

**valid.**

Blocking finding 1 of review 2 is closed. `Stored` now has a private supertrait, `sealed::Sealed`, implemented for the store's five types only. The exact `Bypass` type of review 2 no longer compiles (E0277), and the three other ways around the seal I tried fail too. Nothing else in the public API lets a caller decide whether a flow record is written. Everything that must keep working still works, and the three writes of the first review are still refused with refs and objects unchanged.

The two findings I add do not block. The more important one: on the pinned stable toolchain, rustdoc ignores the error code of a `compile_fail` doc test, so `E0277` in the doc test is not checked (finding 1). The test still fails when the seal is missing, which is what proves the seal, but it does not keep out an unrelated compile error. The second finding is older than this round and is not about flow records: `allocate` trusts a caller's own `NumberedId`, which can rewind a counter (finding 2).

## Commands, run by me on `dd43834`

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. `minifactory-model`: 140 passed. Store integration binary `store`: 46 passed. `minifactory-cli` and store unit tests: 0. Doc tests: `minifactory-model` 0; `minifactory-store` 2 run, 2 passed: `stored::Stored (line 70) - compile ... ok` (the `no_run` one, compiled) and `stored::Stored (line 29) - compile fail ... ok`. Nothing failed, nothing ignored. |

`cargo test -p minifactory-store`, 5 times in a row: each time 0 unit, 46 integration, 1 merged doc test and 1 `compile_fail` doc test, all passed. Integration run times 3.21 s, 3.72 s, 4.26 s, 3.19 s, 2.29 s (2.63 s in the workspace run).

## The seal: proof

A scratch crate outside the repository, `edition = "2024"`, its own `[workspace]`, depending on `minifactory-model` and `minifactory-store` by path, with `serde` (derive) and `serde_json`. Each attempt is an example built alone with `cargo build --example <name>`.

**(a) The exact `Bypass` of review 2.** A `#[serde(transparent)]` newtype over `MilestoneSnapshot`, `Snapshot` by delegation, `Stored` with `Id = MilestoneId`, `Definition = Milestone`, `id`, `definition_id` and `create` by delegation, and `written_alone` returning `true`, plus a call to `store.append::<Bypass>(...)`:

```
error[E0277]: the trait bound `Bypass: minifactory_store::stored::sealed::Sealed` is not satisfied
  --> examples/a_bypass.rs:20:5
   |
20 |     fn written_alone(_: &RecordOf<Self>) -> bool { true }
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   = help: the following other types implement trait `minifactory_store::stored::sealed::Sealed`:
             FixSnapshot
             MilestoneSnapshot
             MissionSnapshot
             minifactory_model::Decision
             minifactory_model::Drive
note: required by a bound in `Stored`
  --> crates/minifactory-store/src/stored.rs:91:5
   = note: `Stored` is a "sealed trait", because to implement it you also need to implement
     `minifactory_store::stored::sealed::Sealed`, which is not accessible
error: could not compile `r3` (example "a_bypass") due to 2 previous errors
```

Both errors are E0277 (one on the `impl`, one on the method). No other error code appears.

**(b) Implementing the private supertrait through a path.** `impl minifactory_store::stored::sealed::Sealed for Bypass {}` next to the same `impl Stored`: `error[E0603]: module 'stored' is private`. A second form, `impl <MilestoneSnapshot as minifactory_store::Stored>::Sealed for Bypass {}`, is a syntax error (`expected a trait, found type`): a supertrait is not an associated item.

**(c) A blanket impl.** `impl<T: Mine> Stored for T`, over a local trait `Mine`: `error[E0210]: type parameter 'T' must be used as the type parameter for some local type`. The orphan rule forbids it before the seal is even reached. The other direction, a caller's own trait blanket-implemented over every `T: Stored`, compiles, but it is harmless: `append` calls `<S as Stored>::written_alone`, which a caller's trait cannot replace.

**(d) A foreign wrapper.** `impl Stored for Box<MilestoneSnapshot>`: `error[E0117]` (orphan rule) and `error[E0277]` (`Box<MilestoneSnapshot>` is not `Snapshot`).

**(e) `Deref` to a sealed type.** `Bypass` with `Deref<Target = MilestoneSnapshot>` and no `impl Stored`, passed to `append::<Bypass>`: `error[E0277]: the trait bound 'Bypass: Stored' is not satisfied`.

**Re-exports.** The only `pub use` of the crate are `lib.rs:23-26`: `StoreError`, `BoardRead`, `Entry`, `Record`, `RecordOf`, `Stored`, `Fetched`. `mod stored` is private (`lib.rs:14`), and `sealed` is private inside it (`stored.rs:110`), so `Sealed` has no nameable path. `cargo doc -p minifactory-store --no-deps` lists one trait, `Stored`; `Sealed` appears only as text in its supertrait bound.

**The rest of the public API.** I read every `pub` item of `src/`. Generic entry points: `append<S: Stored>`, `read`, `history`, `replay` (all `S: Stored`, now sealed), and `allocate<I: NumberedId>`, `head<I: NumberedId>`, `list<I: NumberedId>`, `layout::ref_of<I: NumberedId>`. No function takes a closure or a trait object from the caller. `write_group(&BoardRead, &Group)` is not generic: a caller can build any `Group` with the public `Group::new`, but `write_group` applies it with `read.board().apply(group)` first (`group.rs:87`), and `BoardRead` has private fields and is built only by the store. `head`, `list` and `ref_of` only read or format. `allocate` writes only `counters/<type>`, a name built from `I::KIND` through `layout::folder`, so no `NumberedId` of the caller's can reach a mission, milestone or fix ref. Conclusion: no open trait and no caller-supplied code decides whether a flow record is written. `allocate` does trust the caller's `NumberedId` for the counter's content (finding 2).

## What must still work: proof

Same scratch crate, a binary. Each case runs in a fresh repository. "Unchanged" compares `git for-each-ref` over every ref and `git count-objects -v`, before and after the call.

**Through `append`** (every identifier from `allocate`):

```
append: missions ["MIS-0001"], milestones ["MIL-0001", "MIL-0002"], drives ["DRV-0001"], decisions ["DEC-0001=Superseded", "DEC-0002=Rejected"]
```

DEC-0001 was created, accepted, then superseded; DEC-0002 created then rejected.

**Through `write_group`**: validate, the four steps of MIL-0001 and MIL-0002, a not-valid verdict with FIX-0001 and FIX-0002, both items started and done, then a valid verdict.

```
after not valid: mission Running round 1, fixes ["FIX-0001=Pending", "FIX-0002=Pending"]
after valid: mission Done round 1, fixes ["FIX-0001=Done { at: Timestamp(20) }", "FIX-0002=Done { at: Timestamp(21) }"], reread == written: true, replay == read: true
```

**The three writes of the first review, still refused:**

```
(a) MIL-0002 Done alone: refused [refs/minifactory/milestones/MIL-0002: a flow record is written with write_group, on its mission's board] (refs unchanged: true, objects unchanged: true)
(a) board unchanged: true
(b) append FIX-0002 created alone: refused [refs/minifactory/fixes/FIX-0002: a flow record is written with write_group, on its mission's board] (refs unchanged: true, objects unchanged: true)
(b) append FIX-0001 Started alone: refused [refs/minifactory/fixes/FIX-0001: a flow record is written with write_group, on its mission's board] (refs unchanged: true, objects unchanged: true)
(b) write_group of FIX-0002 alone: refused [FIX-0002 must be created in the group of the verdict that opens its round] (refs unchanged: true, objects unchanged: true)
(c) append ReviewRequested: refused [refs/minifactory/missions/MIS-0001: a flow record is written with write_group, on its mission's board] (refs unchanged: true, objects unchanged: true)
(c) append Verdict Valid on running mission: refused [MIS-0001: cannot record verdict, the mission is running] (refs unchanged: true, objects unchanged: true)
(c) write_group ReviewRequested: refused [MIL-0001 is not done: review needs every milestone of the plan] (refs unchanged: true, objects unchanged: true)
(c) append Verdict Valid on a foreign review request: refused [refs/minifactory/missions/MIS-0001: a flow record is written with write_group, on its mission's board] (refs unchanged: true, objects unchanged: true)
(c) mission now Review
```

Case (b) is round 1 opened by a not-valid verdict with FIX-0001. In case (c), MIL-0001 is started and MIL-0002 planned; the foreign review request was written with `git hash-object`, `mktree`, `commit-tree` and `update-ref`, and the mission stays in `Review` after the refused verdict.

**The remote named like an option.** A repository with one mission; `fetch`, `push` and `sync` with `--upload-pack=touch <marker>`, `--receive-pack=touch <marker>` and `--exec=x`. Every call returned an error on one line (`invalid refspec`, or `strange pathname ... blocked`), the marker file was not created, and the local refs were unchanged. Nothing ran.

## The doc test: proof

The `compile_fail` block at `stored.rs:29` carries an explicit code, `compile_fail,E0277`. Its snippet is review 2's `Bypass`. The second block, `stored.rs:70`, is `no_run` and calls `append::<MilestoneSnapshot>`, `read`, `replay` and `history` through the public API.

**Before the seal**, a worktree at `4244d07` (the tests commit) outside the repository, with its own `CARGO_TARGET_DIR`. `stored.rs` there has no `sealed`.

```
test crates/minifactory-store/src/stored.rs - stored::Stored (line 70) - compile ... ok
test crates/minifactory-store/src/stored.rs - stored::Stored (line 29) - compile fail ... FAILED
Test compiled successfully, but it's marked `compile_fail`.
test result: FAILED. 0 passed; 1 failed; ...
error: doctest failed, to rerun pass `-p minifactory-store --doc`
```

The snippet is a complete, valid implementation of the unsealed trait, so the test is red for the right reason.

**After the seal**, a worktree at `bae6fb9` (the code commit), with another target directory: both doc tests `ok`. The real error of the snippet is E0277 and only E0277 (scratch crate, case (a) above).

**The error code is not checked on this toolchain.** I changed `compile_fail,E0277` to `compile_fail,E0603` in the `bae6fb9` worktree and reran: the test still passes. Rustdoc reads error codes only on a nightly build. With `RUSTC_BOOTSTRAP=1`, so that rustdoc acts as nightly, `E0277` passes and `E0603` fails with `Some expected error codes were not found: ["E0603"]`, and `4244d07` still fails with "Test compiled successfully". So the code in the doc test is right, but on the pinned stable 1.93.0 it is not enforced (finding 1). I restored the worktree file before removing it.

One trap I hit, the same as review 2's: my first `RUSTC_BOOTSTRAP=1` run of `4244d07` shared a target directory with `bae6fb9` and reported `compile fail ... ok`, which is wrong. Cargo hashes a workspace member by its path relative to the workspace root, so both worktrees map to the same artifact, and the older files of the second checkout did not trigger a rebuild. With its own target directory the same run failed as shown above. Every result in this review comes from a separate target directory.

## Scope and history

- `git diff 6df01ac..HEAD --name-only`: `crates/minifactory-store/src/stored.rs`, `work/missions/MIS-0003-store/{fix-round-2.md, report.md, review-2.md}`. `review-2.md` is review 2's own commit `cd2bbaf`, brought in as a fast-forward rather than a merge commit. All inside the mission's touches, plus the round's reports.
- Order: `4244d07` (tests) adds only `///` lines to `stored.rs`; `bae6fb9` (code) changes one line (the supertrait) and adds the `sealed` module, 12 lines; `dd43834` is the report. Tests first, and the tests commit compiles alone (its doc test fails as shown).
- Behaviour: the five `impl Stored` blocks, `written_alone` included, are unchanged. The one change for a caller is that `Stored` can no longer be implemented outside the crate, which is the point of the round.
- Dependencies: no `Cargo.toml` and no `Cargo.lock` changed.
- Untouched: `read.rs`, `allocate.rs`, `transport.rs`, `write.rs`, `group.rs`, `tests/` and `minifactory-model` have no diff in the round. So findings 3 to 12 of the first review and findings 2 to 5 of review 2 are as they were. Finding 6 of review 2 got its optional line at `report.md:52`; the stale line 30 it also named stays, as the fixer says.

## Findings

1. **Non blocking. The error code of the `compile_fail` doc test is not checked on the project's toolchain.** `crates/minifactory-store/src/stored.rs:29`. Stable rustdoc (1.93.0, pinned in `rust-toolchain.toml`) ignores `E0277`: the test passes with `E0603` too (proof above). Review 2 asked for the code so that the test "cannot pass for an unrelated error"; on this toolchain it can. The test still does its main job: it fails as soon as the snippet compiles, so removing the seal turns it red. What it does not catch is a later change that breaks the snippet for another reason (for example a renamed type in the model) and removes the seal together. That needs two mistakes in one change and is visible in review, and the seal itself is proven above without the doc test, so it does not block. A later mission could note the limit next to the block, or keep the snippet as small as possible so it has few other ways to fail. `fix-round-2.md:48` ("The doc test pins E0277") is true of the snippet but not of what the test checks.
2. **Non blocking, older than the round. `allocate` trusts a caller's own `NumberedId`, so a counter can be moved back.** `crates/minifactory-store/src/allocate.rs:42` with `crates/minifactory-model/src/id.rs:101`. `NumberedId` is a public, open trait of the model. A caller type `Rewind` with `KIND = Mission` whose `Display` always prints `MIS-0001`:
   ```
   counter: three MissionId allocated, then Rewind took number 4, then allocate::<MissionId>() returned MIS-0002 (counter last now "MIS-0002")
   ```
   MIS-0002 is handed out twice. Creating it again over an existing ref is still a conflict, since `append` with no head expects the ref to be absent, but the number of a deleted entity can come back, against milestone 4's "a number is never reused". It writes no flow record and cannot touch a mission, milestone or fix ref: the counter ref name comes from `KIND` alone. It is the same pattern as review 2's finding 1 (a guarantee resting on a trait the caller can implement), but it was outside that review's list and this round's scope. A later mission can seal `NumberedId` in the model, or have `allocate` take an `EntityKind` and format the number itself.
3. **Non blocking, carried. Findings 2 to 5 of review 2 and 3 to 12 of the first review are open as they were.** Not regressions; they belong to later missions as those reviews say. Listed so that a reader of this file alone does not take them as closed.

## Notebook candidates

- Rustdoc checks the error code of a `compile_fail,E....` doc test only on a nightly build. On stable the code is ignored and any compile error passes. To see the check, run with `RUSTC_BOOTSTRAP=1`; to rely on it in CI, the project has to accept that. (`crates/minifactory-store/src/stored.rs:29`, `4244d07`)
- A sealed trait: a public trait in a private module as a supertrait. The compiler names the pattern itself ("`Stored` is a sealed trait") and gives E0277 to an implementor outside the crate, E0603 to one that tries to name the module. (`crates/minifactory-store/src/stored.rs`, `bae6fb9`)
- Sealing one trait does not close the traits it takes as parameters. `Stored` is sealed, but `allocate<I: NumberedId>` still accepts a caller's `NumberedId`, whose `Display` decides what the counter records. Check every generic bound of a public function, not only the one under review. (`crates/minifactory-store/src/allocate.rs:42`)
- Two worktrees of the same repository give a workspace member the same artifact hash, because cargo hashes its path relative to the workspace root. A shared `CARGO_TARGET_DIR` between them can run the other commit's build. Give each worktree its own target directory. (review method)
