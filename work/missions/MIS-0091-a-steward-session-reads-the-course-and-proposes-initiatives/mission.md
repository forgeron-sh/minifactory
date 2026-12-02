+++
id = "MIS-0091"
title = "Steward: a fifth role, launched by `run --steward`, writes only draft initiatives that gather notes and non-blocking project questions"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0010", "DEC-0011", "DEC-0012", "DEC-0013", "DEC-0016", "DEC-0035", "DEC-0037", "DEC-0045", "DEC-0046", "DEC-0048", "DEC-0049", "DEC-0050", "DEC-0051", "DEC-0052"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0051-a-steward-proposes-initiatives-every-n-missions.md",
  "work/decisions/DEC-0052-drives-are-created-with-what-they-serve.md",
  "work/decisions/DEC-0046-notes-are-typed-entities-on-a-shared-base.md",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/instructions/author.md",
  "work/missions/MIS-0082-the-role-instructions-write-typed-notes/mission.md",
  "work/missions/MIS-0090-init-creates-the-project-drive-and-each-session-starts-with-its-drive/mission.md",
]
touches = [
  "crates/minifactory-model/src/role.rs",
  "crates/minifactory-model/src/role/**",
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-model/src/session/**",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/**",
  "crates/minifactory-model/src/question.rs",
  "crates/minifactory-model/src/question/**",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/**",
  "crates/minifactory-model/src/defect/**",
  "crates/minifactory-model/src/alert/**",
  "crates/minifactory-model/src/plain_note/**",
  "crates/minifactory-model/src/risk/**",
  "crates/minifactory-model/src/trap/**",
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-model/src/initiative/**",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-store/src/drive.rs",
  "crates/minifactory-store/tests/store/sessions.rs",
  "crates/minifactory-store/tests/store/initiatives.rs",
  "crates/minifactory-cli/src/actor.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/view/model.rs",
  "crates/minifactory-cli/instructions/steward.md",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/steward.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/tests/cli/instructions.rs",
  "crates/minifactory-cli/tests/cli/initiatives.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "instructions/VERSION",
  "instructions/CHANGELOG.md",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

DEC-0051 adds a fifth agent role, `steward`, that reads the open notes, the initiatives, the decisions and the direction, and writes only draft initiatives gathering notes and non-blocking questions at the project scope. Today `Role` has four agent roles, a session always belongs to a mission (DEC-0016), an initiative holds no link to a note (MIS-0083, MIS-0084), and `decision propose`, `mission new` and `initiative new` are open to every agent role. After this mission `Role::Steward` exists with its own answer at every match on a role; under `MINIFACTORY_ROLE=steward` every writing command but `initiative new` and `question ask` exits 3; `initiative new --link <ID>` gathers notes; `minifactory run --steward`, run by the human, launches one steward session bound to the project, with its session drive (DEC-0052); and `minifactory instructions steward` prints the steward's text, part of the instruction set 2.1.0. This mission comes after MIS-0090, which gives every session `run` launches its session drive, and builds on it.

## Scope

**Out of scope.**
- The launch by `orchestrate` every N done missions, the `[steward]` table of `.minifactory/rules.toml` and its commented example in `init`: MIS-0092.
- A steward skill in `.claude/skills/`, a line in `work/FLOW.md` or in `instructions/README.md`: this repository does not run on Minifactory (DEC-0001) and has no store for a steward to read; the CHANGELOG entry records the new text.
- Showing steward sessions in `view`, `view --all` or `status`: they list sessions by mission; `list sessions`, `show` and `logs` show a steward session.
- Adding, removing or changing the links of an existing initiative: links are written once, at creation, as a mission's `links` are (MIS-0088).
- Moving the initiative's human gates into the model or the store (NB-0248): DEC-0010 keeps them in the CLI.
- Any change to what the author, coder, reviewer, fixer or the human may run, beyond the new `--link` of `initiative new`.
- The test of NB-0232 looping over the agent roles in `tests/cli/notes.rs`: a hardening mission.

**Accepted risks.**
- The steward gate trusts `MINIFACTORY_ROLE`, as every role check does (DEC-0012): an agent that unsets it is the human. `run` sets it.
- `initiative new` by the steward needs its marker, not a live steward session, as `initiative new` and `decision propose` need none for the other roles; a question needs one, as today.
- After a steward's `question ask`, the rules run (DEC-0050) and what they write carries the steward as author, as MIS-0088 decided for every actor. Those entities carry their `rule`, and each waits on a human gate.
- A steward session's drive reads as bound to nothing (`BoundState::None`), so `drive clean` may clean it while the steward still runs: DEC-0052 leaves the cleaning of that drive to the human.
- Two clones may each gather the same note into an initiative before a `sync`: refs from two clones are not checked together (DEC-0006). On one clone the check runs under the store lock (DEC-0034).

**Review focus.**
- The gate: every writing command of the list in milestone 2, run under the steward's marker, exits 3 and leaves every ref unchanged, and the two allowed ones still write (milestone 2).
- A session snapshot stored before this mission reads back equal and writes back byte for byte; a stored steward session with a mission, or a mission session without one, is refused (milestone 1).
- Two `run --steward` at once: one launches, the other exits 1 naming the running session (milestone 4).
- Every refusal of `initiative new --link` writes nothing and moves no counter (milestone 3).
- The placeholders of the agent's prompt for a session that has no mission (milestone 4).

## Milestones

1. **The steward role and a session bound to the project exist in the model, and every match on a role and every reader of a session's mission answers them, tests first.** `Role::Steward`, written `steward`, after `Fixer` in `Role::ALL` (six roles), `is_human` false; it parses wherever a role parses (marker, `--launch`, `instructions`, a snapshot). The model refuses it every note move and write that `is_reviewer_or_human`, the claim checks and the scope checks of `note.rs` decide: a note of the six `note write` types by a steward is refused at the project, a mission and an initiative. A question by a steward is accepted only at the project scope and not blocking; at a mission or an initiative it is refused with an error naming the steward and the project scope. `Session.mission` becomes `Option<MissionId>`, with the serde default and skipped when none (the pattern of `Mission.initiative`, exists in `entity.rs`); `Session::start` keeps its signature and refuses `Role::Steward`; a new `Session::for_steward(id, host, started_at, interval_seconds)` gives a session with no mission; `validate` refuses a steward session with a mission and any other role's session without one. Every exhaustive match on `Role` gains an arm (`role.rs`, `debt.rs`, `note.rs`, the four note test files, `instructions.rs`, `orchestrate.rs`'s `next_step` and `human_turn`, `run.rs`'s `entry`, `model_of`, `in_lineage`, `fits`, `outside_worktree_line`): the steward is never a mission's turn, never in a lineage, has no worktree, and `entry` answers none until milestone 4. `instructions::run(Role::Steward)` prints `STEWARD`, from `crates/minifactory-cli/instructions/steward.md`, which this milestone creates holding its title line only. The marker refusal of `actor.rs` lists `author, coder, reviewer, fixer, steward`. Every reader of a session's mission (the files the compiler names: store `drive.rs`, CLI `drive.rs`, `live.rs`, `logs.rs`, `mission.rs`, `note.rs`, `orchestrate.rs`, `question.rs`, `read.rs`, `run.rs`, `shown.rs`, `view/model.rs`) answers a steward session: `list sessions` prints `project` in its mission field and `--mission <MIS-ID>` leaves it out; `show <SES-ID>` titles it `steward on project` with no `link mission` line; JSON `mission` is null; `logs <SES-ID>` without a local log names `minifactory show <SES-ID>`; view and status list it under no mission; the store's `bound_of` gives `BoundState::None`, and MIS-0090's `session_drives(<MIS-ID>)` leaves a steward session's drive out. Model unit tests first in `role/tests.rs`, `session/tests.rs` (a snapshot written before this mission reads back equal and serializes to the same bytes), `question/tests.rs` and one note test file per type; store test in `tests/store/sessions.rs`; end-to-end tests in a new `tests/cli/steward.rs` on a steward session written through the store.

2. **Under the steward's marker every writing command but `initiative new` and `question ask` exits 3, and a steward asks a non-blocking project question, tests first.** `Command::steward_may(&self) -> bool` in `cli.rs`, one exhaustive match beside `writes` (exists): true for every command `writes` says false for, and for `initiative new` and `question ask`; false for every other writing command. In `execute` (`main.rs`), after the marker is read for a writing command, the actor `agent:steward` on a command `steward_may` refuses exits 3 before the store is opened, on one line: `cannot run minifactory <command words> as agent:steward`, the cause `the steward writes only draft initiatives and non-blocking questions at the project (DEC-0051)`, and a fix naming the human or the role that owns it. `question ask` by the steward reads its live steward session from `MINIFACTORY_SESSION` (`live_session`, exists, reuse): with `--scope project` it writes an open question, not blocking, with that session and no mission; `--blocking true` exits 1; `--scope <MIS-ID>` or `<INI-ID>` exits 1; no `--scope` exits 2 as today; an unset, ended or another role's session is refused as for the other roles. The rules then run as after any question (MIS-0088). `WRITING` of `tests/cli/marker.rs` becomes `pub(crate)` so `tests/cli/steward.rs` reuses it. End-to-end tests first in `tests/cli/steward.rs`.

3. **An initiative gathers notes by link, and the steward's initiative gathers at least one, tests first.** `Initiative` gains `links: Vec<EntityId>`, serde default and skipped when empty, so an initiative stored before reads back the same; `Initiative::with_links(self, links) -> Result<Self, InitiativeError>` refuses an entity of a kind other than the seven note kinds (`Note`, `Debt`, `Defect`, `Risk`, `Trap`, `Question`, `Alert`) and a link given twice; `validate` checks the same. `initiative new` takes `--link <ID>`, repeated. Under the lock and before an identifier is allocated, in the `retried` attempt (exists), each link must exist (else exit 1 naming the link and `minifactory notes`), be live as `notes` lists by default (exists in `notes.rs`, reuse; else exit 1 naming its status), and be linked from no `draft` or `active` initiative (else exit 1 naming that initiative); an initiative ref that cannot be read refuses, naming the ref, as `under_way` does (exists). A value that is no identifier is refused as `note write --link` refuses one. The steward with no `--link` exits 3 saying it gathers notes (DEC-0051); the other actors may give none, as today. `initiative new`'s JSON gains `links`; its plain lines do not change. `show <INI-ID>` prints, after its `link mission` lines and before the live notes of its scope, one `link <type> <ID> <status> <title>` per gathered note in the order given; a gathered note also at that initiative's scope is printed once, among the gathered; JSON `links` holds them. Model tests first in `initiative/tests.rs`, a store round trip in `tests/store/initiatives.rs`, end-to-end tests in `tests/cli/initiatives.rs` and, for the steward, `tests/cli/steward.rs`.

4. **`minifactory run --steward` launches one steward session bound to the project, tests first.** A `--steward` flag on `Run`, in conflict with `MIS-ID`, `--step`, `--launch` and `--lane` (exit 2), taking `--timeout` and `--dry-run`. It is a human gate: an agent marker exits 3 before anything is read. In a repository with no working tree it exits 1. `[models]` of `agent.toml` reads `steward`, a model name only; a table there exits 1 naming `models.steward` and that the steward has no mission, hence no difficulty. The prompt renders `{mission}` as `project`, `{role}`, `{model}` and `{agent_session}` as for the other roles; `{lane}` or `{difficulty}` exits 1 naming the key and that the steward has no mission. A steward session is never resumed. Under the writer, as `Recorder::start` does (exists): a running steward session exits 1 naming it, its host and its start; a stale one is recorded lost; then the session is created with `Session::for_steward` and its drive `Drive::for_session(<DRV-ID>, <SES-ID>, <SES-ID>, Role::Steward)` in one transaction, through MIS-0090's `create_session_with_drive`. Unlike a mission session's, the steward's drive folder is neither restored nor watched, so nothing is saved into it: DEC-0051 closes what the steward writes. The agent runs from the root of the main working tree, with `MINIFACTORY_ROLE=steward`, `MINIFACTORY_SESSION`, and `MINIFACTORY_ANSWERS` removed; heartbeat, log, pushes, timeout (exit 124) and end as for a mission session, through the launch code of `run.rs` (exists, reuse, made to take no mission). JSON: `mission` null, `role` `steward`, `session`, `status`; exit code the agent's. `--dry-run` prints the plan and records nothing. `run <MIS-ID> --launch steward` exits 3, its fix naming `minifactory run --steward`. End-to-end tests first in `tests/cli/steward.rs` with the fake agent of `tests/cli/run.rs` (`Setup`, exists). If MIS-0090 is not merged at the start, stop and say so in the report.

5. **The steward's instructions are part of the set 2.1.0, tests first.** `crates/minifactory-cli/instructions/steward.md` in the shape of the four others (`author.md` is the model): the role; the rules that hold all along (every read and write through `minifactory`; never moves a status of any entity; never edits code, a mission or a decision; runs only `initiative new`, `question ask` and the read commands; every other command is refused to it); the procedure (read `minifactory notes`, `minifactory list initiatives` and `minifactory show <INI-ID>`, `minifactory list decisions` and `minifactory show <DEC-ID>`, the project's `AGENTS.md` and its direction; group live notes not linked from a draft or active initiative into a draft with `minifactory initiative new --title --goal --link <ID>...`; where the course and an accepted decision or the direction disagree, `minifactory question ask "<text>" --scope project --blocking false`; end the session). `instructions/VERSION` goes from `2.0.0` to `2.1.0` and `CHANGELOG.md` opens with `## 2.1.0 (<date>)`: a role added, no change to the four others, in the shape of the 2.0.0 entry. The unit tests of `instructions.rs` take the steward's text: no wrong command, its required commands, no file of this repository, the version test at 2.1.0. `tests/cli/instructions.rs`'s roles gain `steward`. `docs/getting-started.md` gains a short paragraph on `run --steward` and `[models] steward`. If `VERSION` is not `2.0.0` at the start, bump the minor of what it holds and say so.

## Checklist

- [ ] `Role::Steward` parses from and prints as `steward`, is in `Role::ALL` after `fixer`, and is not human; a session snapshot serialized before this mission reads back equal and serializes to the same bytes; `Session::start` with `Role::Steward` is refused; a stored steward session with a mission, and a coder session with none, are refused by `validate`. Shown by unit tests in `role/tests.rs` and `session/tests.rs`.
- [ ] The model refuses a steward's note of each of the six `note write` types at the project, at a mission and at an initiative, and a steward's `fixed` or `obsolete` on a debt and a defect; it accepts a steward's question at the project, not blocking, and refuses it blocking, at a mission and at an initiative. Shown by unit tests in the note test files and `question/tests.rs`.
- [ ] A steward session written through the store: `list sessions` prints it with `project` as its mission and `list sessions --mission MIS-0001` leaves it out; `show <SES-ID>` prints `steward on project` and no `link mission`; `show <SES-ID> --json` has `mission` null; the store reads its drive as bound to nothing. Shown by end-to-end tests in `tests/cli/steward.rs` and a store test in `tests/store/sessions.rs`.
- [ ] Under `MINIFACTORY_ROLE=steward` with a live steward session, each command of `WRITING` in `tests/cli/marker.rs` other than `initiative new` and `question ask`, and `mission abandon MIS-0001`, exits 3 with one line naming the command and `agent:steward`, and `state_of` is equal before and after; `list`, `show`, `search`, `log`, `notes`, `status`, `rules check` and `instructions steward` exit 0 under the same marker. Shown by end-to-end tests in `tests/cli/steward.rs`.
- [ ] A steward's `question ask "<text>" --scope project` exits 0 and writes an open, non-blocking question naming the steward's session and no mission; with `--blocking true`, `--scope MIS-0001` or `--scope INI-0001` it exits 1; with no `--scope` it exits 2; with `MINIFACTORY_SESSION` unset, naming an ended session or naming a coder's session it is refused as for a coder; `state_of` is unchanged after each refusal. Shown by end-to-end tests.
- [ ] `initiative new --link` with two live notes (a debt and a question) writes a draft initiative whose JSON and `show --json` hold both links; `show <INI-ID>` prints them as `link debt …` and `link question …` in the order given. A link to a missing note, to a fixed debt, to a mission, given twice, or to a note already gathered by a draft and by an active initiative exits 1 naming the cause, writes nothing and allocates no identifier (`state_of` equal); a note gathered only by a done or abandoned initiative is accepted. Shown by end-to-end tests in `tests/cli/initiatives.rs`.
- [ ] The steward's `initiative new` with one `--link` exits 0 and writes a draft; without `--link` it exits 3; the human's `initiative new` without `--link` still prints what it printed before this mission. An initiative stored before this mission reads back equal and serializes to the same bytes. Shown by end-to-end tests, a model test and a store test.
- [ ] `run --steward` by the human, with a fake agent, records one steward session with no mission, `started` then `ended` with the agent's exit code, and one drive of scope `session` bound to it, never saved, which `show <SES-ID>` lists as `link drive` with no `link mission`; the agent sees `MINIFACTORY_ROLE=steward`, `MINIFACTORY_SESSION=<SES-ID>`, no `MINIFACTORY_ANSWERS` though the caller set one, the root of the main working tree as its directory, and a prompt where `{mission}` is `project` and `{model}` the `[models] steward` name. The JSON has `mission` null and `role` `steward`. Shown by end-to-end tests in `tests/cli/steward.rs`.
- [ ] `run --steward` under any agent marker exits 3 and records nothing; with `MIS-0001`, `--step` or `--launch coder` it exits 2; a prompt with `{lane}` or `{difficulty}`, or a `[models] steward` table, exits 1 naming the key and records nothing; `--dry-run` prints the command and records nothing; `run MIS-0001 --launch steward` exits 3 naming `minifactory run --steward`. Shown by end-to-end tests.
- [ ] While a steward session runs (fake agent waiting on a file), a second `run --steward` exits 1 naming the running session and records no session; after a steward session made stale through the store, `run --steward` records it lost and launches. Shown by end-to-end tests.
- [ ] `instructions steward` prints `steward.md`; the text names `initiative new` with `--link`, `question ask` with `--scope project --blocking false`, and `notes`, names no command the binary lacks and no file of this repository; `instructions/VERSION` holds `2.1.0` and the changelog opens with its entry; `instructions human` lists `steward` among the agent roles. Shown by unit tests in `instructions.rs` and `tests/cli/instructions.rs`.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from the version test of `instructions.rs`, the role lists of `tests/cli/instructions.rs`, and the struct literals and mission comparisons the type of `Session.mission` changes, each named in the report. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0051 is the role and its closed list of writes; DEC-0052 the session drive every session gets. DEC-0046 holds the project-scope rule the steward joins for questions only. `run.rs` is where a session is launched, recorded (`Recorder::start`), configured (`Models`, `render`) and refused (`fits`). `initiative.rs` holds `initiative new` and `under_way`, the pattern for reading every initiative under the lock. `tests/cli/marker.rs` holds the list of writing commands the gate test reuses. `author.md` is the shape of an instruction text; MIS-0082 shows how the set version and its tests were bumped. MIS-0090's mission gives `create_session_with_drive`, `session_drives` and the drive line of `show <SES-ID>`; read its report too once it is written.

**Choices made by the author.**
- The steward gate is one exhaustive match in `cli.rs` checked in `execute`, rather than a check in each command: the closed list of DEC-0051 is then one place, and a new command must be classed there, as `writes` is. Each command's own checks stay as they are; the model's answers of milestone 1 hold for a caller that bypasses the CLI.
- `Session.mission` becomes an `Option` rather than an enum of places: a stored mission session reads back the same, and the compiler finds every reader. The probe of this change on the starting commit broke exactly the files listed in milestone 1.
- `{mission}` renders as `project` for the steward, the word the CLI prints for a question with no mission, so one prompt in `agent.toml` serves every role; `{lane}` and `{difficulty}` have no value and are refused, as a missing lane is today.
- The steward session runs from the root of the main working tree: it works in no worktree of its own (DEC-0051), and must not read a mission branch.
- A note already gathered by a draft or active initiative is refused for every actor, not only the steward: DEC-0051's "once per set" is then a rule, and the human who wants to regroup abandons the earlier initiative first.
- The set goes to 2.1.0: a role is added, no existing role behaves differently (`instructions/README.md`'s versioning).
- After a steward's question the rules run, as DEC-0050 says after any note written; MIS-0088's choice that their author is the command's actor stands. The other reasonable choice, not running the rules after a steward's write, would leave DEC-0050's point unmet.

**Existing code to reuse.** `Command::writes` (the shape of `steward_may`); `Actor`, `require_human`, `role_of`; `live_session`, `session_of_env`, `FromSession`; `writer`, `retried`, `now`; `under_way` and `read::listed` in `initiative.rs`; `parse_link`, `point_at` and the live filter of `notes.rs`; `link` and `links_of_initiative` in `read.rs`; `Recorder`, `launch`, `launch_session`, `plan_of`, `render`, `Models`, `dry_run`, `timed_out` in `run.rs`; `Setup`, `PROMPT` of `tests/cli/run.rs`; `state_of`, `run_as`, `Repo`, `with_initiatives` of `tests/cli/common.rs`.

**Stop conditions.** If MIS-0090 is not merged, stop. If a match on `Role` or a reader of `Session.mission` lies outside `touches`, stop and say which. If a decision listed above looks wrong, stop and say so; do not edit it. No note of `work/notebook/` is closed by this mission; NB-0232 and NB-0248 touch the same code and stay open.
