# MIS-0111 report

Skills set at 2.2.0. Final code commit 3294090, tested in full; the record is in `notes/checks.md`. Commits: e9e05b1 (tests), 3294090 (skills, version, changelog), e8b81f9 (record), then this report.

## Checklist

1. **No whole-crate run after a milestone.** `grep -n "the crate's" .claude/skills/implement-mission/SKILL.md` prints nothing. Phase 2 step 2 now reads: "Run the milestone's tests and the narrowest test modules of the files it changed, by `cargo test` filter (a narrow module such as `view::ticket_draw`, not `view::`, which is as slow as the whole binary). Not the whole crate".
2. **Record and flag.** `implement-mission` Phase 3 and `apply-fixes` step 9 name `notes/checks.md` with four fields (commit, each command, passed/failed/ignored counts per binary, wall time) and `cargo test --workspace --no-fail-fast`; both also carry the flaky-test rerun and the tests-only follow-up rule.
3. **Reviewer cases.** `review-mission` step 4: "Head is the recorded commit, the record is complete, CI on it is not red" runs fmt, clippy, the mission's tests, old-code runs and attacks, no whole suite; "Head differs from the recorded commit, `notes/checks.md` is missing or incomplete, or CI on the commit is red" runs the whole suite. It requires `review.md` to state which case applied.
4. **Budget.** `review-mission` step 4: "A test over 10 seconds with no reason in the mission or the report is a finding (DEC-0096)".
5. **Author.** `write-mission` step 4 "Find the tests the mission makes false (DEC-0094)", and a self-check line starting "Every existing test the mission makes false is named in Notes with its file".
6. **Version.** `instructions/VERSION` is `2.2.0`; `CHANGELOG.md` opens with `## 2.2.0 (2026-12-02)`. `cargo test -p minifactory-cli --bin minifactory instructions::` failed at e9e05b1 (version still 2.1.0) and gives `17 passed; 0 failed` at 3294090.
7. **Preserved.** `git diff --stat 6477d65 -- crates/minifactory-cli/instructions` is empty.
8. **Final checks.** fmt passed; clippy passed (38 s); `cargo test --workspace --no-fail-fast` passed (412 s): CLI unit 623/0/0, CLI e2e 985/0/1, model 702/0/0, store 422/0/0. Details in `notes/checks.md`. No unwrap, panic or allow added; the only Rust change is the version test.
9. This report.

## Rulings and extra edits

Two edits go beyond the sentences the mission lists, both to keep the skills consistent with the new rule:
- `implement-mission` Phase 4: a fix found by self-review reruns "the affected tests", and a non-test change after the record needs a new Phase 3 (it said "rerun phase 3 for the affected crate").
- `implement-mission` "Keeping cost down": the line "Narrow tests first, the whole workspace once at the end" now says narrow test modules while working and that the end run is recorded.

`review-mission` step 2 of "After a fix round" also points to the case rule of step 4 and the fixer's `notes/checks.md`, since it said "Run the repository's checks".

The record names 3294090 and e8b81f9 only adds it, so a reviewer at a later head that adds only report files can treat it as the recorded commit.

## Notes written

None.
