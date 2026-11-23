# MIS-0003 fix round 2

Fixer, round 2 of at most 3, under DEC-0002. I worked on `claude/mis-0003-store` after merging `origin/claude/mis-0003-review-2`. The work items were the two in the section "What the fixer must change" of `review-2.md`: sealing `Stored`, and the optional note in `report.md`. I did not touch findings 2 to 6 of the second review or findings 3 to 12 of the first. The round has a tests commit, `4244d07`, then a code commit, `bae6fb9`, then this report.

## Item 1: `Stored` is sealed

`crates/minifactory-store/src/stored.rs` now has a private module `sealed` holding a public trait `Sealed`, implemented for exactly the five store types: `MissionSnapshot`, `MilestoneSnapshot`, `FixSnapshot`, `Decision` and `Drive`. `Stored` takes `sealed::Sealed` as its first supertrait. A caller can still name `Stored`, use it in bounds and call `append`, `read`, `history` and `replay` with the store's types, but cannot implement it, because the bound cannot be met outside the crate and the module that would let it be met cannot be named. `append`, `read`, `history`, `replay`, `write_group` and the test helpers keep their `S: Stored` bounds as they were. No behaviour changed: the five implementations, `written_alone` included, are untouched, and the diff of the code commit is the supertrait and the module, twelve lines.

The gate `written_alone` therefore stays a method of `Stored`, but the only answers it can give now are those of the crate.

## The tests

Both are doc tests on `Stored`, so no dependency was added (no trybuild). They use `serde` and the model, which are already dependencies of the crate.

- `compile_fail,E0277`: the `Bypass` wrapper of the second review, written as a caller outside the crate would. It derives `Serialize` and `Deserialize` transparently over `MilestoneSnapshot`, implements `Snapshot` by delegation, and implements `Stored` with `Id = MilestoneId` and `written_alone` returning `true`.
- `no_run`: functions that call `append::<MilestoneSnapshot>`, `read`, `replay` and `history` through the public API. It checks that the seal did not close the legitimate path at compile time. It is `no_run` because a running store needs a git repository on disk, and the 46 integration tests already exercise these calls at run time on every type.

**Before the seal**, at `4244d07`, `cargo test -p minifactory-store --doc`:

```
test crates/minifactory-store/src/stored.rs - stored::Stored (line 70) - compile ... ok
test result: ok. 1 passed; 0 failed; ...
test crates/minifactory-store/src/stored.rs - stored::Stored (line 29) - compile fail ... FAILED
---- crates/minifactory-store/src/stored.rs - stored::Stored (line 29) stdout ----
Test compiled successfully, but it's marked `compile_fail`.
test result: FAILED. 0 passed; 1 failed; ...
error: doctest failed, to rerun pass `-p minifactory-store --doc`
```

So the snippet is a complete, valid implementation of the unsealed trait, and the test cannot pass on a typo.

**After the seal**, at `bae6fb9`, the same command:

```
test crates/minifactory-store/src/stored.rs - stored::Stored (line 70) - compile ... ok
test crates/minifactory-store/src/stored.rs - stored::Stored (line 29) - compile fail ... ok
```

**The real error.** `rustdoc` does not print the error of a `compile_fail` test, so I extracted the snippet into a scratch crate outside the repository, depending on both crates by path. It fails with E0277 and nothing else (two reports of the same error, on `impl Stored for Bypass` and on its method):

```
error[E0277]: the trait bound `Bypass: minifactory_store::stored::sealed::Sealed` is not satisfied
note: required by a bound in `Stored`
   = note: `Stored` is a "sealed trait", because to implement it you also need to implement
     `minifactory_store::stored::sealed::Sealed`, which is not accessible
```

Adding `impl minifactory_store::stored::sealed::Sealed for Bypass {}` to the snippet, as a caller trying to meet the bound would, gives `error[E0603]: module 'stored' is private`. The doc test pins E0277 because that is what a plain implementation of `Stored` produces.

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. `minifactory-model`: 140 passed. Store integration binary `store`: 46 passed. `minifactory-cli` and store unit tests: 0. Doc tests: 2 run, both in `minifactory-store` (one `no_run` compiled, one `compile_fail`), both passed; `minifactory-model` has none. |
| `cargo test -p minifactory-store`, 5 times in a row | 46 passed and 2 doc tests passed each time, in 3.12 s, 3.38 s, 3.63 s, 4.41 s and 4.84 s. |

## Where the review left room

- *Where the tests live.* On `Stored` itself, in its doc comment, so the reason for the seal and its proof sit next to the trait. The doc comment says why the trait is closed: `append` trusts `written_alone`, `create` and `apply`.
- *Fully qualified paths in `sealed`.* The five `impl Sealed` lines name `minifactory_model::...` rather than reusing the file's imports, so the module reads alone.
- *The second doc test is `no_run`*, for the reason given above.

## Item 2: the coder's report

`report.md` gets one line under "`append` is per entity", pointing to `fix-round-1.md` and this file. The rest of the coder's report is unchanged, including the stale test name the second review lists at its line 30, which is outside this round.

## Not done

Nothing of the round is left. The commits split as tests then code, and the tests commit compiles alone this time (finding 4 of the second review): at `4244d07` the doc test fails as shown, rather than the crate failing to build.
