# MIS-0090 review 2

Reviewed head: 0f79c31. The fix diff is 57767dd..0f79c31; the code is final at 0563883. Standard: `fix-brief-1.md`, as amended by 57767dd, which added `sync.rs` to `touches`. Lane full.

**Verdict: valid.** No blocking finding. No chore.

| Item | Verdict |
| --- | --- |
| 1.1 `init` reports the refs its fetch flagged, as `sync` does | fixed |

## Item 1.1: proof of done

- **Review 1's reproduction, at 0563883.** I reran it in its original order: clone b runs `init` after a binary content commit lands on the authority. `init` now prints `content refs/minifactory/drive-content/DRV-0002 cannot be restored: …` right after `drive DRV-0001 kept project project`, and exits 0. At 661ff4d the same `init` printed nothing about it.
- **`cargo test -p minifactory-cli --test cli -- init:: boundary:: sync:: logs::`** at 0f79c31: 78 passed. As uid 65534 (`setpriv --reuid=65534 --regid=65534 --clear-groups`, on a copy of the binaries): also 78 passed.
- **The new tests against the code before the fix.** I used the sources of 57767dd with the tests of 501f5c1, in their own build directory. These 5 tests fail there:
  - `boundary::sync_reports_content_that_cannot_be_restored`
  - `init::init_reports_a_tampered_ref_its_fetch_forwarded`
  - `init::init_reports_a_board_that_does_not_read_back_yet`
  - `init::init_with_nothing_flagged_says_nothing_of_it_and_gives_empty_lists`
  - `init::a_failed_fetch_gives_empty_flag_lists`

  The other 73 tests in that set pass.
- **Each kind the brief names has a test.**
  - Content: the boundary test checks the plain line, and the JSON `contents` of a third joining clone.
  - Tampered: the plain line ending `minifactory log DEC-0001 shows its history`, JSON `tampered`, and the human `! tampered` line.
  - Board: the plain line, and JSON `boards`.
  - Nothing flagged: with an authority, on a joining clone, with no authority, bare, and after a failed fetch. Each gives empty arrays and no flag line, and the line count stays 5.
- **Exit codes.** Exit 0 is asserted in the content, tampered and board tests.
- **The two other moved tests.** `boundary::sync_carries_a_drive_to_a_second_clone_whose_restore_equals_it` and the `logs.rs` test are as they were at f9756e5, as the brief asks.

## Checks at 0f79c31

- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo test --workspace`: 0 failed.

  | Suite | Passed |
  | --- | --- |
  | CLI unit tests | 519 |
  | CLI end to end | 916, 1 ignored |
  | model | 676 |
  | store | 401 |
  | doc tests | 1 and 2 |

- **Commits since the reviewed head.** My own review commits b382f01 and 0772eba come first. Then:
  - 57767dd: `sync.rs` added to `touches`, and the brief's scope amended.
  - 501f5c1: tests.
  - 0563883: the fix.
  - 0f79c31: `fix-round-1.md`.

  Tests come before code. The fix touches `init.rs`, `sync.rs`, `boundary.rs`, `init.rs` of the tests and `docs/getting-started.md`. All are inside item 1.1's scope.
- **Assertions.** No existing assertion was weakened. The only existing test that changed is `sync_reports_content_that_cannot_be_restored`, and the brief allows it. Its check of the report moves from the first `sync` to `init`. Its later `sync --json` and `drive restore` assertions stay. Inside the code commit, 0563883 changes the new tests of 501f5c1: `step` becomes `run` plus `assert_eq!(code, 0)`. `step` also asserts one line of output, which a report of flags cannot meet. The commit message says so. The exit code is still asserted.
- **`sync`'s own output.** The three blocks of `sync`'s report moved word for word into `flag_lines`, and `report` calls that function at the same place. Every `sync::`, `flow::` and `boundary::` test passes unchanged.

## The fix diff

The diff is read in full; nothing in it blocks.
- **Order of the lines.** The flags are pushed after the drive's lines and notes, on all three paths:
  - a drive is placed;
  - `keep_or_create` fails;
  - the push is refused (the flags come after the note).

  After a failed fetch, the `Fetched` stays empty.
- **The three JSON keys.** They come from `flags_json`, so their shape is the one `sync` gives. `init` reads `flags_json` by position (`flags[0].1` and so on), which is note 1 below.

## Notebook candidates

The numbers are provisional, after the NB-0261 to NB-0265 that review 1 proposed.

```markdown
+++
id = "NB-0266"
status = "open"
source = "MIS-0090 review 2, note 1"
file = "crates/minifactory-cli/src/init.rs"
commit = "0563883"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`sync::flags_json` returns `[(&'static str, Value); 3]`, each value paired with its key name. `init::run` ignores the names and reads the values by position: `"tampered": flags[0].1`, `"boards": flags[1].1`, `"contents": flags[2].1`. A later change to the order inside `flags_json` would put boards under `tampered` without any compile error. The tests would catch it only for the kinds they flag.

`init` could insert the pairs by their own names, or `flags_json` could return a struct or a `serde_json::Map`. A few lines.
```

## Notebook upkeep

The fix touched `sync.rs`, `init.rs`, `boundary.rs`, the test `init.rs` and `docs/getting-started.md`. None of the open notes on them is fixed or made obsolete by the fix. NB-0182 and NB-0259, on the test `init.rs`, stay with MIS-0094.
