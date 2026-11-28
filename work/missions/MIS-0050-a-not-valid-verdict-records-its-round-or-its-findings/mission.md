+++
id = "MIS-0050"
title = "A not valid verdict records the fix items of its round, or the findings that send the mission to problem"
status = "draft"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0009", "DEC-0031", "DEC-0032"]
context = ["CLAUDE.md", "work/decisions/DEC-0031-a-verdict-records-the-fix-items-it-opens.md", "work/decisions/DEC-0032-the-last-findings-and-the-actor-are-kept.md", "work/notebook/NB-0023-a-fix-item-that-cannot-be-read-must-not-read-as-complete.md", "crates/minifactory-model/src/flow.rs", "crates/minifactory-store/src/read.rs", "crates/minifactory-store/tests/store/unreadable.rs", "crates/minifactory-cli/src/review.rs"]
touches = [
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/tests.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/entity/tests.rs",
  "crates/minifactory-store/src/read.rs",
  "crates/minifactory-store/tests/store/allocate.rs",
  "crates/minifactory-store/tests/store/append.rs",
  "crates/minifactory-store/tests/store/bodies.rs",
  "crates/minifactory-store/tests/store/clean.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-store/tests/store/group.rs",
  "crates/minifactory-store/tests/store/lock.rs",
  "crates/minifactory-store/tests/store/names.rs",
  "crates/minifactory-store/tests/store/sync.rs",
  "crates/minifactory-store/tests/store/unreadable.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/overview/screen_tests.rs",
  "crates/minifactory-cli/src/view/act_tests.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/orchestrate/tests.rs",
  "crates/minifactory-cli/src/orchestrate/queue/tests.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/clean.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/search.rs",
  "crates/minifactory-cli/tests/cli/review.rs",
]
drives = []
+++

## Objective

Two accepted decisions change `MissionEvent::Verdict` (`crates/minifactory-model/src/flow.rs`), which today holds only the mission and the verdict.

- DEC-0031, settling NB-0033: the round a `not valid` verdict opens is whatever fix item refs exist with that round, so a fix item ref deleted with `git update-ref -d` is not seen as missing and the round can read as complete. After this mission the verdict lists the identifiers of the fix items it opens, the model refuses a group whose list and `NewFix` changes differ, the mission's snapshot keeps the open round's identifiers, and a board whose open round lacks one of them is refused, naming it.
- DEC-0032, its "last findings" part, settling the first half of NB-0039: after the last round (`MAX_FIX_ROUNDS`, 3), `Board::declare` drops the reviewer's findings. After this mission the `not valid` verdict that sends the mission to problem keeps them, each its title and its body, and `minifactory log <MIS-ID>` prints them for the human who must decide.

A verdict stored before reads back with an empty list and no findings, and its round is checked as today.

## Scope

**Out of scope.**
- The `Written-by:` actor trailer of DEC-0032: a later mission takes it after this one. NB-0039 stays open for its actor half.
- Printing the findings in `show`, `board`, `inbox` or the view: `log` is where the human reads events, and the findings live in an event (DEC-0032).
- The text and JSON that `minifactory review not-valid` prints today: unchanged, the last round's line included.
- A stronger check for rounds opened before this mission: DEC-0031 accepts the weaker one.
- The fix brief file in the mission's drive: the model checks identifiers only (DEC-0031).
- `Store::unreadable_items` and the NB-0023 refusals: unchanged. `Board::from_snapshots` keeps its signature.
- A migration of stored events or snapshots.

**Accepted risks.**
- A listed fix item whose ref exists but cannot be read is left to NB-0023's path: the board reads without it, and every write that advances the mission is refused naming it (`Store::unreadable_items`, exists). Only a listed item with no ref, or whose ref holds no item of this mission and round, refuses the read. Accepted because NB-0023's tests stay unchanged and both paths name the item.
- A fix ref of the open round created with git plumbing and not listed by the snapshot is read as an item of the round: it adds work, never lets a round read as complete. The store trusts refs it did not write no further than DEC-0006 says.
- The model does not check a finding's title for control characters; `review not-valid` takes it from one trimmed line of the reviewer's text, and `log` prints it as given.

**Review focus.**
- A deleted listed item reported as `ReviewNotRequested` or `EmptyRound`, or not reported, when the other items of the round are done (milestone 2).
- A listed item whose ref is broken, not deleted, now stopping the read, so an NB-0023 test changes (milestone 2).
- A verdict or snapshot stored before that no longer reads, or that writes back with a new key (milestone 1).
- The group rule checked in `declare` only, so a hand-built group given to `Store::write_group` passes (milestone 1).
- Findings kept on a verdict that opens a round or on a `valid` verdict, or dropped at the last round (milestones 1 and 3).

## Milestones

1. **The verdict records its fix items or its findings, and the model refuses a group where they disagree, tests first.** In `flow.rs` (exists): a new `pub struct Finding { pub title: String, pub body: String }`, exported from `lib.rs`. `MissionEvent::Verdict` gains `fixes: Vec<FixId>` and `findings: Vec<Finding>`, each `#[serde(default, skip_serializing_if = "Vec::is_empty")]`. `MissionSnapshot` gains `round_fixes: Vec<FixId>` with the same attributes: a `not valid` verdict that opens a round sets it to the verdict's `fixes`; every other event keeps it. `Declaration::NotValid` becomes `{ findings: Vec<Finding>, fixes: Vec<FixId> }`: when a round opens, `fixes` gives each finding's item identifier in order and `declare` builds each item with `FixItem::new(id, mission, round, title).with_body(body)`; when none opens, the findings go into the verdict. A `fixes` length other than the findings' when a round opens, or non-empty when none opens, is `Refusal::FixesForFindings { findings: usize, fixes: usize }`. `apply_changes` (so both `declare` and `apply`) refuses a group whose verdict and `NewFix` changes differ: `Refusal::FixNotCreated { item }` (listed, not created; a `valid` verdict listing any item included), `Refusal::FixNotListed { item }`, `Refusal::FixListedTwice { item }`, and `Refusal::FindingsOutsideProblem` for findings on a verdict that does not send the mission to problem. New refusals live in `progress.rs`. Every construction of `Declaration::NotValid`, `MissionEvent::Verdict` and `MissionSnapshot` in `touches` is updated so the tree builds; `review.rs` passes the findings (title its first non-empty trimmed line, body the whole text, as `item` does today) at every round and the allocated identifiers as `fixes`. Unit tests in `flow/tests.rs`, written first and failing before: each refusal above with nothing changed; a round-opening group lists its items in finding order and the snapshot's `round_fixes` equals it; at round 3 two findings are kept in order with no `NewFix`; the JSON `{"verdict":{"mission":"MIS-0001","verdict":"not_valid"}}` reads with empty lists and writes back to the same text, and a mission snapshot JSON without `round_fixes` reads empty and writes back without the key. A store test in `tests/store/group.rs`: the three refused groups given to `Store::write_group` return `StoreError::Refused` with the minifactory refs and `git count-objects -v` unchanged. Leaves the board read to milestone 2 and `log` to milestone 3.

2. **A board whose open round lacks a listed fix item is refused, naming it, tests first.** The model gains `Board::from_read(mission, milestones, fixes, unreadable: &[FixId]) -> Result<Board, BoardError>`; `Board::from_snapshots` keeps its signature and calls it with `&[]`. The board check gains `FlowIssue::MissingFix { mission: MissionId, round: u8, item: FixId }`, text `{mission} is at round {round} but {item} of that round is missing`: for a mission whose state (or held-from state) is running at round > 0, review, done, problem or abandoned, each identifier of `round_fixes` must be a fix snapshot of the board with that id and the mission's round, or be in `unreadable`. It is checked before every other flow issue, so a missing item is named rather than `ReviewNotRequested` or `EmptyRound`. An empty `round_fixes` checks nothing new. `Store::read_board` (store `read.rs`, exists) passes as `unreadable` the fix identifiers of `unreadable_items(mission)` (exists, reuse), and calls it only when a listed identifier is absent from the fixes it read. Unit tests in `flow/tests.rs`, first: with FIX-0002 absent, the board is refused naming it in running with FIX-0001 pending, in running with FIX-0001 done, in review, and in held from review; FIX-0002 present with round 2 on a round-1 board is refused too. Store tests in `tests/store/unreadable.rs`, first, with `round_of_two` (exists): after `git update-ref -d` of FIX-0002's ref, `read_board` gives `StoreError::Board(BoardError::Flow(FlowIssue::MissingFix { .. }))` naming FIX-0002; a round whose verdict and snapshot are written with `Repo::write_history` (exists) without a list (`mission_history`, `milestone_history` and `fix_history` in `common.rs` build one), with one of its two fix refs then deleted, reads without refusal and its board holds the other item. Every existing test of `unreadable.rs` passes with only its `Declaration::NotValid` literals changed. If a store change outside `read.rs` is needed, stop and say so in the report.

3. **The human reads the last findings with `minifactory log`, and the binary refuses a deleted fix item, tests first.** `log` (CLI `read.rs`, exists): after the text line of a `verdict` event with findings, one line `  finding N: <title>` per finding (N from 1), then each line of its body prefixed by four spaces. Every other text line and the JSON are unchanged; the JSON carries `fixes` and `findings` in the record as serialization gives them. Binary tests in `tests/cli/review.rs`, first, with `in_review`, `fix_all`, `refs` and `assert_one_line_error` (exist): (a) a round opened with two findings shows `round_fixes` `["FIX-0001","FIX-0002"]` in `show MIS-0001 --json` under `snapshot`, and its verdict's record in `log MIS-0001 --json` has `fixes` and no `findings`; (b) after `git update-ref -d refs/minifactory/fixes/FIX-0002`, `fix start FIX-0001` as the fixer and `board MIS-0001` each fail with one line naming FIX-0002, refs unchanged; (c) both items done, review requested, then FIX-0002 deleted: `review valid` fails with one line naming FIX-0002, refs unchanged; (d) after three rounds, `review not-valid` with `The parser panics\n\nOn an empty input.` and `A test is missing` leaves the mission in problem, allocates no fix item, and `log MIS-0001` prints both findings in that order in the format above; the last record of `log MIS-0001 --json` has `findings` `[{"title":"The parser panics","body":"The parser panics\n\nOn an empty input."},{"title":"A test is missing","body":"A test is missing"}]` and no `fixes`. Every existing test of `tests/cli/review.rs` passes unchanged.

## Checklist

- [ ] A `not valid` verdict that opens a round lists the identifiers of its fix items in the order of the findings, and the mission snapshot's `round_fixes` equals that list; shown by unit tests in `flow/tests.rs` and by `show MIS-0001 --json` in a binary test of `tests/cli/review.rs` (milestones 1 and 3).
- [ ] A group whose verdict lists an item not created, creates an item not listed, or lists an item twice, is refused with `FixNotCreated`, `FixNotListed` or `FixListedTwice` naming the item, through `Board::apply` and through `Store::write_group`, with the minifactory refs and `git count-objects -v` unchanged; shown by unit tests in `flow/tests.rs` and store tests in `tests/store/group.rs` that fail before the change (milestone 1).
- [ ] A `valid` verdict listing an item is refused with `FixNotCreated`, a verdict that does not send the mission to problem carrying findings with `FindingsOutsideProblem`, and a `NotValid` declaration whose identifiers do not match its findings (a round opens and the counts differ, or no round opens and identifiers are given) with `FixesForFindings`; shown by unit tests in `flow/tests.rs` (milestone 1).
- [ ] A verdict stored before, `{"verdict":{"mission":"MIS-0001","verdict":"not_valid"}}`, and a mission snapshot without `round_fixes` read back with empty lists and write back byte-identical; a round opened by such a verdict, with one of its fix refs deleted, reads without refusal; shown by unit tests in `flow/tests.rs` and a store test in `tests/store/unreadable.rs` (milestones 1 and 2).
- [ ] With FIX-0002's ref deleted with `git update-ref -d`, the board of its mission is refused with `FlowIssue::MissingFix` naming FIX-0002 in each of these scenarios: running with FIX-0001 pending, running with FIX-0001 done, review, and held from review; and a listed item read with another round is refused the same way; shown by unit tests in `flow/tests.rs` and a store test of `read_board` in `tests/store/unreadable.rs` that fail before the change (milestone 2).
- [ ] With FIX-0002's ref deleted with `git update-ref -d`, `minifactory fix start FIX-0001` (fixer), `minifactory board MIS-0001` and, once review was requested, `minifactory review valid MIS-0001` (reviewer) each exit non-zero with one stderr line naming FIX-0002 and leave every ref unchanged; shown by binary tests in `tests/cli/review.rs` (milestone 3).
- [ ] A listed fix item whose ref exists but cannot be read still lets the board read and still blocks the writes that advance the mission: every existing test of `tests/store/unreadable.rs` and `tests/cli/review.rs` passes, with only `Declaration::NotValid` literals changed in the first (milestones 2 and 3).
- [ ] The `not valid` verdict after round 3 keeps the reviewer's findings, each title and body, in order, opens no round and allocates no fix item; `minifactory log MIS-0001` prints each as `  finding N: <title>` followed by its body lines indented by four spaces, and `log --json` carries them as `findings` with no `fixes`; the verdicts of rounds 1 to 3 carry `fixes` and no `findings`; shown by a unit test in `flow/tests.rs` and a binary test in `tests/cli/review.rs` (milestones 1 and 3).
- [ ] `minifactory log` still prints one line per event for every event that is not a verdict with findings, and its JSON for an event stored before is unchanged; the existing tests that read `log` pass unchanged (milestone 3).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0031 and DEC-0032 are the rules; only DEC-0032's "last findings" part is in scope. NB-0023 explains why a fix ref that cannot be read drops out of a board and how writes that advance a mission are refused for it; milestone 2 must leave that path as it is. `flow.rs` holds the event, the snapshot, `Board::declare`, `apply_changes` and `flow_issue`. Store `read.rs` holds `read_board`, `fixes_of` and `unreadable_items`. `tests/store/unreadable.rs` holds `round_of_two` and the NB-0023 tests that must keep passing. `review.rs` is the only command that writes a verdict.

**Choices made by the author.**
- `Declaration::NotValid` takes `findings: Vec<Finding>` and `fixes: Vec<FixId>` rather than keeping `Vec<FixItem>`: after the last round there is no identifier and no round to give a fix item, and DEC-0032 says the last findings get none. The cost is mechanical edits of every literal, all listed in `touches`.
- Field names: `fixes` on the event, as the JSON of `review not-valid` already names them; `round_fixes` on the snapshot, so it is not read as the board's fixes; `findings`, each `title` and `body`, as DEC-0032 words it. Empty lists are not written, so a stored-before event or snapshot and a new one without them are the same bytes (DEC-0031's last bullet).
- The group rule lives in `apply_changes`, so it holds for a group read back or built by hand, as `write_group` applies it. Old verdicts are never re-applied as groups: `Store::verify` and replays fold mission events through `MissionSnapshot::apply`, which copies the lists and refuses nothing new.
- The board check is a model rule (DEC-0031: "a flow issue"). A listed item whose ref exists but cannot be read is passed in `unreadable` and left to NB-0023, so a broken ref and a deleted one each stop the mission, naming the item, without changing NB-0023's tests. `unreadable_items` runs only when an identifier is missing, so a normal board read costs no extra walk.
- The human reads the last findings with `minifactory log <MIS-ID>` (exists, `log` in CLI `read.rs`): it prints events, and the findings are kept in the event, not in the snapshot `show` prints. Its JSON already carries each record whole.
- `round_fixes` is replaced only by a verdict that opens a round, and kept through problem, resolution, holds and releases, so a done or abandoned mission still checks its last round as `flow_issue` does today for unfinished items.
- Difficulty is high for coupling: the change crosses a stored event format read by every clone, the model's group rule, the store's board read and the CLI, with an adversary in the checklist. The coder's model follows `work/FLOW.md`.

**Existing code to reuse.** `item` in `review.rs` (title from the first non-empty trimmed line; becomes the building of a `Finding`); the provisional identifiers of `review.rs` for the dry run; `Repo::write_history`, `Repo::write_foreign`, `mission_history`, `minifactory_refs` and `ref_target` in `tests/store/common.rs`; `round_of_two` and `break_latest` in `tests/store/unreadable.rs`; `in_review`, `fix_all`, `refs`, `step_as`, `run_as` and `assert_one_line_error` in `tests/cli/common.rs`; the round-3 test `a_refusal_after_the_third_round_leaves_the_mission_in_problem` in `tests/cli/review.rs` as the shape of test (d).

**Exhaustive matches.** No variant is added to `MissionEvent`, `Change` or `Declaration`; every existing match on them uses `{ .. }` or binds no new field (`advanced` in store `group.rs`, `matches!` in `orchestrate.rs`) and stays unchanged. New variants are added to `Refusal` and `FlowIssue`, which no code outside the model matches exhaustively (searched at `4acb424`). Struct literals that break: `Declaration::NotValid` in `review.rs`, `overview/screen_tests.rs`, `view/act_tests.rs`, `flow/tests.rs`, store tests `allocate.rs`, `append.rs`, `bodies.rs`, `group.rs`, `lock.rs`, `names.rs`, `unreadable.rs`, CLI tests `common.rs`, `clean.rs`, `run.rs`, `search.rs`; `MissionEvent::Verdict` in `flow/tests.rs`, `entity/tests.rs`, store tests `append.rs`, `clean.rs`, `common.rs`, `sync.rs`; `MissionSnapshot` in `run/tests.rs`, `orchestrate/tests.rs`, `orchestrate/queue/tests.rs`. If the compiler names a file outside `touches`, stop and say so in the report.

**Stop conditions.** Stop and say so in the report when:
- an existing test outside the literal edits above must change to pass, NB-0023's tests in particular;
- the board check needs a change to `Board::from_snapshots`'s signature or to a store file other than `read.rs`;
- a stored-before verdict or snapshot cannot read back byte-identical.

**Notebook.** This mission settles NB-0033, and NB-0039 for its findings half only: NB-0039 stays open for the actor. NB-0018 (a new test must fail on the old code) and NB-0097 (matches on project enums) apply. NB-0023 stays settled as it is.
