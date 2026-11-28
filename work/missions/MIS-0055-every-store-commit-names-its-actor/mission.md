+++
id = "MIS-0055"
title = "Every commit the store writes under refs/minifactory/ names its actor, and log prints it"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0010", "DEC-0012", "DEC-0032", "DEC-0035"]
context = ["CLAUDE.md", "work/decisions/DEC-0032-the-last-findings-and-the-actor-are-kept.md", "work/decisions/DEC-0010-human-gates-have-one-actor.md", "work/missions/MIS-0044-the-model-and-the-store-refuse-what-no-command-writes/report.md", "crates/minifactory-store/src/write.rs", "crates/minifactory-store/src/drive.rs", "crates/minifactory-cli/src/actor.rs", "crates/minifactory-cli/src/read.rs"]
touches = [
  "crates/minifactory-store/src/write.rs",
  "crates/minifactory-store/src/read.rs",
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/src/allocate.rs",
  "crates/minifactory-store/src/group.rs",
  "crates/minifactory-store/src/lock.rs",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-store/tests/store/main.rs",
  "crates/minifactory-store/tests/store/actor.rs",
  "crates/minifactory-store/tests/store/allocate.rs",
  "crates/minifactory-store/tests/store/append.rs",
  "crates/minifactory-store/tests/store/bodies.rs",
  "crates/minifactory-store/tests/store/caps.rs",
  "crates/minifactory-store/tests/store/clean.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-store/tests/store/diffs.rs",
  "crates/minifactory-store/tests/store/drives.rs",
  "crates/minifactory-store/tests/store/group.rs",
  "crates/minifactory-store/tests/store/lock.rs",
  "crates/minifactory-store/tests/store/merges.rs",
  "crates/minifactory-store/tests/store/names.rs",
  "crates/minifactory-store/tests/store/questions.rs",
  "crates/minifactory-store/tests/store/sessions.rs",
  "crates/minifactory-store/tests/store/sync.rs",
  "crates/minifactory-store/tests/store/unreadable.rs",
  "crates/minifactory-store/tests/store/verify.rs",
  "crates/minifactory-store/tests/store/writer.rs",
  "crates/minifactory-cli/src/actor.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/fix.rs",
  "crates/minifactory-cli/src/milestone.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/overview/screen_tests.rs",
  "crates/minifactory-cli/src/view/act_tests.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/clean.rs",
  "crates/minifactory-cli/tests/cli/create.rs",
  "crates/minifactory-cli/tests/cli/inbox.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
  "crates/minifactory-cli/tests/cli/read.rs",
  "crates/minifactory-cli/tests/cli/roles.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/run_push.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "crates/minifactory-cli/tests/cli/search.rs",
  "crates/minifactory-cli/tests/cli/sessions.rs",
  "crates/minifactory-cli/tests/cli/sync.rs",
  "crates/minifactory-cli/tests/cli/worktree.rs",
]
drives = []
+++

## Objective

Every commit the store writes is signed `minifactory <minifactory@localhost>` (`signature`, store `write.rs`), and only a drive save names who acted, with its `Saved-by: <role>` line (MIS-0044). The log cannot tell a human's step from an agent's (NB-0039, actor half). DEC-0032 (accepted), its "actor" part, decides the rest; MIS-0050 did its "last findings" part.

After this mission:
- every commit the store writes under `refs/minifactory/`, except a drive save, ends with the last paragraph `Written-by: <role>\nNonce: <nonce>\n`, the role as `Role::as_str` prints it (`human`, `author`, `coder`, `reviewer`, `fixer`). A drive save keeps its message exactly as today: `Saved-by: <role>` in that place, and no `Written-by:` line;
- the actor is read back from the last paragraph only, `None` when the line is absent or does not name a role. `Store::log` gives it on each `Logged`;
- each public store function that writes such a commit takes the actor from its caller, and the CLI passes the actor of the command (DEC-0010, DEC-0012), `human` for the records `run` writes for its session;
- `minifactory log` prints the actor as the last word of each event's text line and as `actor` in its JSON.

**The store's write paths** (the set "every write path" ranges over below):
- W1 `allocate`: the counter commit on `refs/minifactory/counters/<folder>`;
- W2 `append` of a creation; W3 `append` of an event;
- W4 `write_group`: each commit of the group, mission, milestone and fix item events and a fix item's creation;
- W5 `create_mission_with_drive`: the mission's and the drive's creation commits;
- W6 `clean_drive` and `clean_drives`: the drive's `cleaned` event commit;
- W7 `save_drive`: the content commit, the one path that writes `Saved-by:` and not `Written-by:`.

W1 to W5 exist on `Store` and on `Writer` (lock.rs); W6 on `Store`; W7 on both. The content ref deletion of a clean, `fetch` and `sync` moving refs to commits written elsewhere, and the base branch and worktree branches of `merge` and `worktree` write no commit under `refs/minifactory/` and are not paths.

**The commands and the actor they write** (the CLI set below; every other command writes no commit through the store):
- human gates, always `human`: `decision accept`, `decision reject`, `decision supersede`, `mission ready`, `mission resolve`, `mission hold`, `mission release`, `question answer`, `drive create`, `drive caps`, `drive clean`, and the session records of `run`;
- owned steps, the agent's role under a marker, `human` without: `milestone start`, `milestone tests-written`, `milestone implementation-done`, `milestone done` (coder), `review valid`, `review not-valid` (reviewer), `fix start`, `fix done` (fixer);
- open to every role, the agent's role under a marker, `human` without: `decision propose`, `mission new`;
- agent only, the agent's role: `question ask`;
- drive saves, by `Saved-by:` as today: `drive save`, the saves at a step's boundary, and the saves of `run`, which carry the session's role.

## Scope

**Out of scope.**
- The commit's git author and committer: they stay `minifactory` (DEC-0032).
- Printing the actor anywhere but `log`: `show`, `board`, `inbox`, `overview`, `view` and `drive status` are unchanged. `log` is where the human reads events.
- Printing the role of a drive save: `DriveSave::role` and every reader of it are unchanged.
- A migration or rewrite of commits stored before: they read back with no actor (DEC-0032).
- Checking that the actor line matches a rule (a `human` line on a step an agent may not take): the line is a record, not a protection (DEC-0032, DEC-0006). No refusal is added anywhere.
- Commits outside `refs/minifactory/`: the base branch moved by `merge`, the branches of `worktree`.
- A change to `Store::save_drive` or `Writer::save_drive`: their `role` parameter already is the actor.
- `view.rs` and `view/act.rs`: the acts call the commands' `*_in` functions with the actor `view` derives; those signatures do not change.
- Every notebook note other than NB-0039 (actor half) and NB-0159.

**Accepted risks.**
- A commit written with git plumbing can carry any `Written-by:` line in its last paragraph and is read as that actor (DEC-0032: a record, not a protection).
- A last paragraph with two `Written-by:` lines reads as the first, as `Saved-by:` does today: only plumbing writes that.
- A message that is a single paragraph made of the line alone (`Written-by: coder`, no subject) reads as `coder`, the rule `saved_by` already follows (`drives.rs`, the `n == 1` case). The store always writes a subject first.
- `run` passes `human` for its records without reading the marker again: `run` is a human gate (`require_human`, exists), so its actor is always the human.

**Review focus.**
- A line outside the last paragraph, or a non-role value, read as an actor (milestone 1).
- One write path, or one of its `Writer` twins, writing no line or a fixed role instead of its caller's (milestone 2).
- A drive save that gains a `Written-by:` line, or loses its `Saved-by:` line (milestone 2).
- A command that passes `human` where the agent's role is due, or the reverse (milestone 3).
- `run`'s session records naming the session's role instead of `human` (milestone 4).

## Milestones

1. **The store reads the actor line back from the last paragraph only, tests first.** New store test file `tests/store/actor.rs` (registered in `tests/store/main.rs`), written first and failing before: entity commits written with `write_commit_at` (exists, `common.rs`) on `refs/minifactory/missions/MIS-0001`, a creation then an event, read with `Store::log`. The `actor` of the record is `None` for each of these messages: `MIS-0001: created` (no trailer); `MIS-0001: created\n\nWritten-by: robot\nNonce: 1`; `MIS-0001: created\n\nWritten-by: Coder\nNonce: 1`; `MIS-0001: created\n\nWritten-by: coder\n\nNonce: 1` (the line not in the last paragraph); `MIS-0001: created\n\nSaved-by: coder\nNonce: 1` (the other key). It is `Some(Role::Coder)` for `MIS-0001: created\n\nWritten-by: coder\nNonce: 1` and `Some(Role::Human(HumanForm::Terminal))` for `... Written-by: human ...`. In each case the record, `head` and `at` are those read today. Then `Logged` (store `read.rs`, exists) gains `pub actor: Option<Role>`, filled by `log_from` from the commit's message. The rule is the one `saved_by` (store `drive.rs`, exists) applies to `Saved-by: `, written once and shared by both readers, not copied: the last paragraph is the text after the last blank line of the message with trailing whitespace trimmed, the first of its lines that starts with the key gives the actor, and its rest must parse as a `Role`. The CLI's literal `Logged { head, at, record }` in `read.rs` carries the actor through unchanged. Every existing test of `tests/store/drives.rs` passes unchanged, the `Saved-by:` forging test `a_save_records_its_role_and_a_message_cannot_forge_it` included.

2. **Every store write path writes its caller's actor, and every caller passes one, tests first.** In `tests/store/actor.rs`, first, failing before: each path W1 to W6 is run with its own role, so a fixed value fails: W1 `allocate` as `author`, W2 an `append` creation as `coder`, W3 an `append` event as `reviewer`, W4 a `write_group` that opens a round (a mission verdict and two fix item creations) as `reviewer` and one that records a milestone step as `fixer`, W5 `create_mission_with_drive` as `author`, W6 `clean_drive` as `human` and `clean_drives` as `human`; and W1 to W5 again through `Writer` with a role different from the `Store` call's. For each commit written, read with `git cat-file commit`, the message's last paragraph is exactly two lines, `Written-by: <role>` then `Nonce: <16 hex digits>`, and `Store::log` of each entity commit gives that role. W7: `save_drive` as `coder` writes a message whose last paragraph is `Saved-by: coder` then the nonce line, with no line starting with `Written-by:` anywhere in it, and `drive_history` gives `Some(Role::Coder)`. Then: `Store::allocate`, `append`, `write_group`, `create_mission_with_drive`, `clean_drive`, `clean_drives` and `Writer::allocate`, `append`, `write_group`, `create_mission_with_drive` each gain a last parameter `actor: Role`; the commit writing of `write.rs` (`write_commit`, `write_commit_of`, `write_record`, exist) writes the actor line where it writes the `Saved-by:` line today, before the nonce, and the save path keeps its `Saved-by:` line as its only actor line. The doc examples of `allocate.rs` and `stored.rs` pass the actor. Every caller is updated so the workspace builds: the CLI commands pass the actor of the command set in the Objective, turned into a `Role` by `role_of` (CLI `drive.rs`, exists); `run.rs` passes `human` for its session records; the store test helpers of `tests/store/common.rs` and the CLI test helpers of `tests/cli/common.rs` keep their signatures and write as `human`; every other test call passes `Role::Human(HumanForm::Terminal)` unless its test is about the actor. If the compiler names a caller in a file outside `touches`, stop and say so in the report.

3. **`minifactory log` prints the actor, and each command writes its own, tests first.** The text line of an event becomes `{at}  {id}  {name:<20} {head}  {actor}`: the line of today, two spaces, then `human`, `agent:<role>` (as `Actor` displays it, DEC-0010) or `unknown` when the commit names none; the finding lines of MIS-0050 follow unchanged. The JSON record of an event gains `"actor"`: `"human"`, `"agent:<role>"` or `null`; its other keys are unchanged. `actor.rs` gains the conversion from a `Role` to an `Actor` (`human` to `Actor::Human`, an agent role to `Actor::Agent`). Unit tests in CLI `read.rs`, first: an `Event` with actor `None` prints `unknown` as its last word and `null` in JSON; with `Some(Role::Coder)`, `agent:coder` and `"agent:coder"`; with the human, `human` and `"human"`. Binary tests, first, each reading the actor of the record the command wrote with `log <ID> --json` (the last record, or every record the command wrote): in `tests/cli/roles.rs`, with `run_as` and `step` (exist): `decision propose` as `coder` (`agent:coder`) and without a marker (`human`); `decision accept`, `decision reject`, `decision supersede`, `mission ready`, `mission hold`, `mission release`, `mission resolve` (on a mission from `in_problem`, exists) without a marker (`human`); `mission new` as `author` (`agent:author` on the mission, each milestone and the drive); `milestone start`, `tests-written`, `implementation-done` and `done` as `coder` (`agent:coder`, the `review_requested` mission record of the last `done` included), and `milestone start` without a marker (`human`); `review not-valid` as `reviewer` (`agent:reviewer` on the verdict and on each fix item's creation) and `review valid` as `reviewer`; `fix start` and `fix done` as `fixer` (`agent:fixer`); and, for `decision propose` as `coder` and `mission new` as `author`, the last paragraph of the counter commit (`git log -1 --format=%B refs/minifactory/counters/decisions`, and `missions`, `milestones`, `drives`) holds `Written-by: coder` or `Written-by: author`. In `tests/cli/questions.rs`, with its session helper: `question ask` as `coder` gives `agent:coder` and `question answer` without a marker `human`. In `tests/cli/clean.rs`, with its setup: `drive create`, `drive caps` and `drive clean` give `human` on the drive's records. A test runs `log` and `log MIS-0001` and asserts each event line ends with two spaces and one of `human`, `agent:author`, `agent:coder`, `agent:reviewer`, `agent:fixer`. Every existing test that reads `log` passes unchanged.

4. **`run`'s session records name the human and its saves the session's role, tests first.** In `tests/cli/run_sessions.rs`, first, with `sessioned` and the drive helpers (exist): after a run of the coder that saves its mission's drive, every record of `log SES-0001 --json` (created, each heartbeat, ended) has `"actor": "human"`, the last paragraph of the sessions counter commit holds `Written-by: human`, and the drive's content commit written by the run holds `Saved-by: coder` in its last paragraph and no line starting with `Written-by:`. After a stale session is recorded lost (as in `a_stale_session_is_recorded_lost_and_the_run_launches`, exists), the `lost` record has `"actor": "human"`. In `run.rs`, the `const UNSAVED_SHOWN` and its one-line doc move above the doc comment of `struct Recorder`, so the comment documents `Recorder` again (NB-0159); no other line of that hunk changes.

## Checklist

- [ ] An entity commit whose last paragraph has no `Written-by:` line, or one whose value is not a role (`robot`, `Coder`), or has `Saved-by: coder` instead, reads with actor `None` through `Store::log`, its record, head and time unchanged; shown by store tests in `tests/store/actor.rs` that fail before the change (milestone 1).
- [ ] A `Written-by: coder` line in a paragraph that is not the last (`...\n\nWritten-by: coder\n\nNonce: 1`) reads as `None`, and the same line in the last paragraph reads as `coder`; shown by store tests in `tests/store/actor.rs` (milestone 1).
- [ ] The `Written-by:` and `Saved-by:` readers apply one shared rule, and every existing test of `tests/store/drives.rs` passes unchanged (milestone 1).
- [ ] For each write path W1 to W6, called on `Store` and, for W1 to W5, on `Writer`, each with a distinct role, every commit written ends with the paragraph `Written-by: <that role>` then `Nonce: <16 hex digits>`, and `Store::log` gives that role for each entity commit; shown by store tests in `tests/store/actor.rs` that fail before the change (milestone 2).
- [ ] A drive save (W7) as `coder` ends with `Saved-by: coder` then the nonce line, holds no line starting with `Written-by:`, and `drive_history` reads `coder`; shown by a store test in `tests/store/actor.rs` (milestone 2).
- [ ] `minifactory log` prints each event as today's line followed by two spaces and `human`, `agent:<role>` or `unknown`, and `log --json` gives `actor` as `"human"`, `"agent:<role>"` or `null`; shown by unit tests in CLI `read.rs` and a binary test (milestone 3).
- [ ] Each command of the set in the Objective writes the actor listed for it: the human gates `human`; `milestone` steps as `coder`, `review` as `reviewer`, `fix` as `fixer` their role, and `milestone start` without a marker `human`; `decision propose` as `coder` and without a marker, `mission new` as `author`; `question ask` as `coder`; counter commits of `decision propose` and `mission new` carry the same role; shown by binary tests in `tests/cli/roles.rs`, `tests/cli/questions.rs` and `tests/cli/clean.rs` that fail before the change (milestone 3).
- [ ] The records `run` writes for its session (created, heartbeats, ended, and `lost` for a stale session) and its sessions counter commit name `human`, while the drive save `run` makes for the coder carries `Saved-by: coder` and no `Written-by:` line; shown by binary tests in `tests/cli/run_sessions.rs` that fail before the change (milestone 4).
- [ ] Every existing test that reads `log` or `drive_history`, or writes commits by plumbing, passes with only the new actor arguments added to its write calls (milestones 1 to 4).
- [ ] The doc comment above `struct Recorder` in `run.rs` documents `Recorder`, and `UNSAVED_SHOWN` keeps its own one-line doc (milestone 4).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0032 is the rule, its "actor" part only; MIS-0050 did the findings. DEC-0010 gives the two forms the log shows, `human` and `agent:<role>`. MIS-0044's report describes the `Saved-by:` line, its reader `saved_by` and the forging test this mission's reader must match. Store `write.rs` holds `signature`, `nonce`, `write_commit`, `write_commit_of` (whose `trailer` already places a line before the nonce) and `append`; store `drive.rs` holds `saved_by`, `save_drive_held`, `create_mission_with_drive_held` and `clean_locked`. CLI `actor.rs` holds `Actor` and its display; CLI `read.rs` holds `log` and `Event`.

**Choices made by the author.**
- The actor is a parameter of each public write function, `actor: Role`, last, rather than a field set on `Store` or `Writer`: DEC-0032 says the write functions take it from their caller, and a parameter lets the compiler find every caller. The cost is mechanical edits of every call, all listed in `touches`.
- The type is `Role` (model), which already holds `human` and the four agent roles and prints them as DEC-0032 wants. The CLI turns its `Actor` into a `Role` with `role_of` (CLI `drive.rs`, exists, reuse).
- Counter commits (W1) carry the line: they are under `refs/minifactory/`, which DEC-0032 names whole. Nothing reads them back; the tests read them with git.
- Line order in the last paragraph: the actor line, then `Nonce:`, the order of today's save commits, so a save's message does not change by one byte.
- `log` prints the actor as the last word of its line, after the head, so every existing test that searches the line keeps passing; `unknown` for a commit that names none, since `-` means "no value" elsewhere in `log`'s JSON tests and the human reads "who" here. The JSON key is `actor`, its values in DEC-0010's form, `null` when unknown. The triage of 2026-11-28 recommends a field in `log --json` and a word on its text line.
- `run`'s session records pass `human` (DEC-0032: `run` is a human gate); its saves already pass `Actor::Agent(self.role)` to `save_folder` and stay so.
- Test helpers keep their signatures and write as `human`, so tests about something else do not change beyond direct write calls.
- NB-0159 is taken: it is one hunk in `run.rs`, which milestone 2 touches anyway.
- Difficulty is medium: wide by size, but the line's format and reader exist (MIS-0044), no decision is left open, no concurrency changes, and the tests decide every line. It stays one mission because the four milestones share one signature change.

**Existing code to reuse.** `saved_by` and `SAVED_BY` in store `drive.rs` (make the rule shared, keep its behaviour); `write_commit_of`'s trailer slot in `write.rs`; `write_commit_at`, `mission_in`, `declare`, `not_valid`, `fix_item` and `allocated_up_to` in `tests/store/common.rs`; `free_drive` and the forging test in `tests/store/drives.rs` as the shape of the W7 test; `role_of` in CLI `drive.rs`; `run_as`, `step`, `step_as`, `in_problem`, `in_review`, `fix_all`, `plan_file` and `plan_text` in `tests/cli/common.rs`; `sessioned`, `drive_folder`, `subjects` and `a_stale_session_is_recorded_lost_and_the_run_launches` in `tests/cli/run_sessions.rs`.

**Exhaustive matches.** No enum gains a variant. `Logged` gains a field: its only literal outside the store is in CLI `read.rs`. The signature change breaks every call of the ten functions named in milestone 2; the files holding those calls were searched at `71cdc84` and are all in `touches` (`tests/store/contents.rs` calls only the helper `mission_in`, which keeps its signature, and is not).

**Stop conditions.** Stop and say so in the report when:
- a caller of a changed function lies in a file outside `touches`;
- a drive save's message would change by any byte to carry the actor;
- an existing test must change beyond the added actor arguments to pass, a `log` or `drive_history` test in particular;
- a command of the writing set of DEC-0035 writes a commit under `refs/minifactory/` and is missing from the command set in the Objective.

**Notebook.** This mission settles the actor half of NB-0039 (its findings half is done by MIS-0050) and NB-0159. NB-0018 (a new test must fail on the old code) applies; NB-0156 (`saved_by` parses `Role::as_str` back) stays true for the shared reader.
