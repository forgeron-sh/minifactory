+++
id = "MIS-0083"
title = "Initiatives: an initiative groups missions under one goal, and the human moves its status"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0006", "DEC-0009", "DEC-0010", "DEC-0017", "DEC-0028", "DEC-0029", "DEC-0034", "DEC-0035", "DEC-0040", "DEC-0041", "DEC-0043", "DEC-0048"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0048-an-initiative-groups-missions.md",
  "work/decisions/DEC-0010-human-gates-have-one-actor.md",
  "work/decisions/DEC-0040-the-command-surface-in-three-circles.md",
  "work/missions/MIS-0077-notes-are-kept-in-the-store-and-written-through-the-cli/report.md",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/status.rs",
]
touches = [
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/id/tests.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/flow/tests.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/tests.rs",
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-model/src/initiative/**",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/tests.rs",
  "crates/minifactory-model/src/defect/tests.rs",
  "crates/minifactory-store/src/layout.rs",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-store/src/read.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/tests/store/main.rs",
  "crates/minifactory-store/tests/store/common.rs",
  "crates/minifactory-store/tests/store/objects.rs",
  "crates/minifactory-store/tests/store/group.rs",
  "crates/minifactory-store/tests/store/initiatives.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/initiative/**",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/ui.rs",
  "crates/minifactory-cli/src/plan.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/view/app.rs",
  "crates/minifactory-cli/src/view/act_tests.rs",
  "crates/minifactory-cli/src/view/tests.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/initiatives.rs",
  "crates/minifactory-cli/tests/cli/marker.rs",
  "crates/minifactory-cli/tests/cli/race.rs",
  "crates/minifactory-cli/tests/cli/help.rs",
  "crates/minifactory-cli/tests/cli/status.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

DEC-0048 makes the initiative an entity that groups missions under one goal, and the model has none: `docs/direction.fr.md` names it, MIS-0074 left `NoteScope::Initiative` without an identifier, and nothing else knows it. After this mission an initiative (`INI-NNNN`, its own ref and counter, DEC-0009) holds a `title`, a `goal` and a `status` (`draft`, `active`, `done`, `abandoned`); `minifactory initiative new` creates it as a draft, and only the human moves it (`initiative activate`, `done`, `abandon`, DEC-0010). A mission names at most one initiative, in its plan file; `show <INI-ID>` lists the missions that name it by reading them, and `initiative done` is refused while one of them is under way. A draft initiative waits in `minifactory status` (the inbox of DEC-0048, renamed by DEC-0040) and in the view's NEEDS YOU, with `minifactory initiative activate` as its next command. Notes and questions at an initiative's scope are MIS-0084.

## Scope

**Out of scope.**
- Notes and questions at the initiative scope, and `show <INI-ID>` listing the open notes of its scope: MIS-0084. Here `--scope initiative` on `note write` and `question ask` is still refused naming DEC-0048, unchanged.
- The drive of scope `initiative` that DEC-0048 gives an active initiative: it needs the drive scopes of DEC-0047, which no mission has built. `initiative activate` creates no drive (see Accepted risks).
- Grouping missions by initiative in `view`, `view --all` or `status` (DEC-0048 says the overview *can*): a later mission. Here the view shows a draft initiative as one row and nothing else changes in it.
- An act on an initiative in the view (DEC-0028): the view shows the row and its command, and binds no key to it.
- Changing a mission's initiative after `mission new`, or an initiative's title or goal after `initiative new`, and moving a `done` or `abandoned` initiative back: missions are fixed once created, and no decision says who may change an initiative.
- `mission ready`, `run` and `orchestrate` reading a mission's initiative: a mission of a draft initiative is validated and run as any other.
- Abandoning the missions of an abandoned initiative: `initiative abandon` leaves its missions as they are; the human abandons each with `mission abandon`.
- `list missions --initiative`, a `--state` on `initiative list`, and an initiative column in `list missions`: `list initiatives --state` exists through the generic `list`, and `show <INI-ID>` lists the missions.
- The role instructions and skills naming initiatives: a later mission.

**Accepted risks.**
- The check that no mission of an initiative is under way runs under the store lock of one clone (DEC-0034). A `mission new` naming the initiative on another clone, before a `sync`, can leave a `done` initiative with a mission under way: refs from two clones are not checked together (DEC-0006), as for every cross-entity check.
- A mission ref written by hand can name an initiative that does not exist, or one that is `done`: the model cannot see other entities. `show` of that mission prints the link with state `missing`, as it does for a missing decision.
- DEC-0048's drive for an active initiative does not exist after this mission. The mission that builds DEC-0047's drive scopes decides whether initiatives activated before it get one.

**Review focus.**
- The life cycle: each of the three events on each of the four statuses, in the model and through the CLI, with nothing written by a refusal (milestones 1 and 2).
- The three gates run by each of the four agent roles, refused before the store is opened, and the role marker and store lock rows (milestone 2).
- `initiative done` against a mission of each of the eight mission states, an unreadable mission ref, and missions of another initiative (milestone 3).
- A mission and its ref written before this mission, and a plan naming an initiative that is missing, malformed, `done` or `abandoned` (milestone 3).
- A draft initiative in `status` and the view: its `next` command is not `mission ready`, and the view's `v` does nothing on it (milestone 4).

## Milestones

1. **The initiative in the model and in the store, with every match on an entity kind answering it, tests first.** A new model module `initiative.rs` holds `Initiative { id: InitiativeId, title, goal, status: InitiativeStatus }`, `InitiativeStatus` (`draft`, `active`, `done`, `abandoned`), and `InitiativeEvent::{Activated, Done, Abandoned}`, each carrying `initiative: InitiativeId` and nothing else, on the pattern of `Decision` and `DecisionEvent` in `entity.rs` (exists): only the human sends one, and the CLI checks who. `Initiative::new(id, title, goal)` refuses a title that `note::check_line("title", …)` refuses (exists, reuse) and a goal that is blank or that `note::check_body` refuses; `validate` checks the same on a stored one. `apply` accepts `Activated` on `draft`, `Done` on `active`, `Abandoned` on `draft` and `active`; every other pair is refused with a new `Refusal::InitiativeOutOfOrder { initiative, status, got }`, and an event naming another initiative with `Refusal::OtherInitiative`. `EntityKind::Initiative` (prefix `INI`, word `initiative`, folder `initiatives`, last in `ALL`), `InitiativeId` and `EntityId::Initiative` join `id.rs`; `state_names` gives the four statuses. Every exhaustive match on `EntityKind` or `EntityId` gains its arm in the same commit: the model (`id.rs`, `flow.rs`, `debt.rs`: an initiative is no claim link), the store (`layout.rs`, `transport.rs`: the counter arm, the tampering arm as `mismatch::<Initiative>`, `mission_of` none; `read.rs`'s `identity`), and the CLI (`read.rs`, `search.rs`, `shown.rs`, `logs.rs`, `note.rs`), each with the behaviour milestone 2 states; the CLI arms are proven by milestone 2's tests. `Stored for Initiative` in `stored.rs` creates it `draft` whatever its definition says, as `Decision` does, both records written alone. Unit tests first in `initiative/tests.rs` for each status × event pair, each refusal and each content rule (title 120 and 121 characters, goal 2048 and 2049 bytes, blank goal); store tests first in a new `tests/store/initiatives.rs` on the pattern of `tests/store/questions.rs` (exists). The counts in `id/tests.rs`, `debt/tests.rs` and `defect/tests.rs` that enumerate `EntityKind::ALL` grow by one and change nothing else.

2. **`minifactory initiative` creates, moves, shows and lists, tests first.** A new CLI module `initiative.rs` and an `Initiative` subcommand of `Command` with six subcommands. `initiative new --title <TEXT> --goal <TEXT>`, open to every role as `decision propose` is (DEC-0010), checks the title and goal through the model before an identifier is allocated, then allocates and creates under one `writer` with `retried` (exist, reuse); it prints `initiative <ID> draft <title>` and `next minifactory initiative activate <ID>`, and with `--json` `id`, `state`, `title`, `goal`. `initiative activate <ID>`, `initiative done <ID>` and `initiative abandon <ID>` are human gates on the pattern of `gate` in `decision.rs` (exists): `require_human` first, so an agent role exits 3 naming the subcommand and DEC-0010 and the store is not opened; the human gets the event appended after the head read under the lock, the line `initiative <ID> <status> <title>`, and the `unsent` lines of `sync::unsent` (exists) when an authority is set. A model refusal, an identifier naming nothing and an identifier of another kind exit 1, and nothing is written. `initiative show <ID>` prints exactly what `show <ID>` prints (`read::show_in`, exists), and `initiative list` exactly what `list initiatives` prints; `list` and `search --type` take `initiatives`. Through the arms of milestone 1: `show <INI-ID>` prints the generic form of another entity (kind `initiative`, its status, title, goal as its body); `log <INI-ID>` its creation and events, and `log` with no identifier includes them; `search` without `--type` reads initiatives after drives, by title and goal; a missing initiative names `minifactory list initiatives`; `note write … --link <INI-ID>` is accepted when the initiative exists and exits 1 when it does not; `note claim <INI-ID>` and the other note moves refuse it as not a note; `logs <INI-ID>` says only a session or a mission has a log. `Command::writes` classes `new`, `activate`, `done`, `abandon` as writes and `show`, `list` as reads; `help.rs` puts `initiative` in the Work circle ("Create an initiative, or activate, finish or abandon one"); `marker.rs` and `race.rs` gain a row per writing subcommand (four). End-to-end tests first in `tests/cli/initiatives.rs`. Leaves the check of missions under way to milestone 3: until then `done` accepts any active initiative.

3. **A mission names one initiative, which lists it and cannot be done while it is under way, tests first.** `Mission` gains `initiative: Option<InitiativeId>`, with the serde default and skipped when none, as `drive` and `lane` are (DEC-0029's pattern in `entity.rs`, exists); `Mission::new` sets none. The plan file of `mission new` takes an optional `initiative = "<INI-ID>"`; a malformed value is refused as any plan that cannot be read, and the plan format message names the key. In the same `retried` attempt that creates the mission, under the store lock and before any identifier is allocated, `mission new` reads the initiative: none exits 1 saying it does not exist, with `minifactory list initiatives`; `done` or `abandoned` exits 1 naming its status; `draft` and `active` are accepted. Its JSON gains `initiative` (null when none); its plain line is unchanged. `show <MIS-ID>` gains a `link initiative <INI-ID> <state> <title>` line after its other links when it names one; `show <INI-ID>` gains one `link mission <MIS-ID> <state> <title>` per mission naming it, in identifier order, read from the missions (the initiative stores no list). `initiative done`, under the lock, reads every mission and refuses with exit 1, writing nothing, when a mission naming the initiative is `draft`, `ready`, `running`, `review`, `problem` or `held` (the missions *under way*), naming each one and its state on the one line; a mission ref that cannot be read also refuses it, naming the ref, since it may be one of them. `done` and `abandoned` missions, and missions of another initiative or of none, do not stop it. `abandon` checks no mission. Model tests first in `entity/tests.rs` for a mission serialized without the field reading back equal and writing back unchanged; end-to-end tests first in `tests/cli/initiatives.rs`, one per mission state, with a mission moved to each state by the existing commands or written through the store helpers of `tests/cli/common.rs`.

4. **A draft initiative waits on the human in `status` and in the view, tests first.** `status::gather` (exists) reads initiatives and lists each `draft` one as waiting for `activate`, since its latest commit, among the other items oldest first (before the questions that block nothing, as today); `active`, `done` and `abandoned` ones are not listed. Its lines are `waits <INI-ID> draft activate <title>` and `next minifactory initiative activate <INI-ID>`; the human form ends its row with `→ minifactory initiative activate <INI-ID>`. `ui::kind_word` reads `INI` as `initiative`, and `Waiting::command` answers an initiative before it looks at the state text, so a draft initiative is never sent to `mission ready`. `waiting` and the NEEDS YOU count take a draft initiative once on its own, as a proposed decision. In the view it is a row of NEEDS YOU; `target` in `view/app.rs` gives it no act, so `keys` is empty and `v` runs nothing on it, while a draft mission keeps `v`. End-to-end tests first in `tests/cli/status.rs`; unit tests first in `view/tests.rs` (the row and the count) and `view/act_tests.rs` (no key, `v` runs nothing, the store unchanged).

## Checklist

- [ ] `Initiative::apply` accepts `Activated` on `draft`, `Done` on `active`, `Abandoned` on `draft` and on `active`, and refuses with `InitiativeOutOfOrder` the other eight pairs of the four statuses and three events; an event naming another initiative is refused with `OtherInitiative`. Shown by unit tests in `initiative/tests.rs`.
- [ ] `Initiative::new` and `validate` accept a title of 120 characters and a goal of 2048 bytes over several lines, and refuse a blank title, a title of 121 characters, a title with a line break, a blank goal and a goal of 2049 bytes. Shown by unit tests.
- [ ] `INI-0001` parses to `EntityId::Initiative`, prints back unchanged, its kind's word is `initiative`, its folder `initiatives`, and its state names are the four statuses; every other kind's prefix, word and folder is unchanged. Shown by unit tests in `id/tests.rs`, `flow/tests.rs` and `tests/store/objects.rs`.
- [ ] The store allocates `INI-0001` then `INI-0002`, creates an initiative `draft` even from a definition in another status, appends each accepted event, `read` equals the replay, `verify` finds nothing and `history` lists the records in order; a refused event and an append after a stale head leave the head unchanged; a ref pushed from one clone is read the same by a second, and a ref whose `state.json` was changed by hand is in `Fetched::tampered`. Shown by `tests/store/initiatives.rs`.
- [ ] `initiative new` by the human and by each of the four agent roles under its marker exits 0 and prints `initiative <ID> draft <title>` and `next minifactory initiative activate <ID>`; with `--json` it holds `id`, `state`, `title` and `goal`; a blank title, a title of 121 characters, a blank goal and a goal of 2049 bytes exit 1, and `state_of` is equal before and after each (no counter moved). Shown by end-to-end tests in `tests/cli/initiatives.rs`.
- [ ] `initiative activate`, `done` and `abandon` run by each of the four agent roles exit 3 with one line naming the subcommand and DEC-0010, on an existing initiative and on `INI-0099`, inside a repository and outside one, and write nothing. Shown by end-to-end tests.
- [ ] Run by the human, `activate` then `done` set an initiative `active` then `done`, and `abandon` sets a draft one and an active one `abandoned`, each printing `initiative <ID> <status> <title>`, and with an authority set ending with `unsent <authority>` and `next minifactory sync`; `activate` on an active one, `done` on a draft one, and each of the three on a done or abandoned one exit 1 naming its status; `INI-0099`, `MIS-0001` and `INI-1` exit 1. Nothing is written by a refusal (`state_of` equal). Shown by end-to-end tests.
- [ ] `show INI-0001` and `initiative show INI-0001` print the same text and the same JSON (kind `initiative`, its status, title, goal as body); `list initiatives` and `initiative list` print the same rows `initiative <ID> <status> <title>` and `none initiatives` when there is none; `list initiatives --state active` keeps the active ones; `log INI-0001` prints its creation then its events, and `log` with no identifier includes them; `search` finds an initiative by a word of its goal, with and without `--type initiatives`. Shown by end-to-end tests.
- [ ] `note write note --scope project --link INI-0001` by the human exits 0 when `INI-0001` exists and exits 1 when it does not; `note fix INI-0001` exits 1 saying it is not a note; `logs INI-0001` exits 1 saying only a session or a mission has a log; `show INI-0099` exits 1 naming `minifactory list initiatives`. Shown by end-to-end tests.
- [ ] Every `initiative` subcommand that writes (`new`, `activate`, `done`, `abandon`) refuses a malformed role marker as DEC-0035 says (`tests/cli/marker.rs`) and waits for a held store lock, then fails naming it with nothing written (`tests/cli/race.rs`); `minifactory --help` lists `initiative` in the Work circle and no other (`tests/cli/help.rs` and the unit test in `help.rs`).
- [ ] A mission serialized without `initiative` (the shape before this mission) reads back with none and serializes back byte for byte; a mission with one reads back equal. Shown by unit tests in `entity/tests.rs`.
- [ ] `mission new` with a plan naming a draft and an active initiative exits 0 and records it (`show <MIS-ID> --json` holds it in its snapshot and a link `initiative`); naming `INI-0099` exits 1 saying it does not exist; naming a done and an abandoned one exits 1 naming its status; `initiative = "INI-1"` exits 1 as a plan that cannot be read. `state_of` is equal before and after each refusal. A plan without the key creates the mission as before, its JSON holding `initiative` null. Shown by end-to-end tests.
- [ ] `show INI-0001` lists one `link mission` line per mission naming it, in identifier order, with each mission's state, and none for a mission of another initiative or of none; `show <MIS-ID>` of a mission naming it ends its links with `link initiative INI-0001 <state> <title>`. Shown by end-to-end tests.
- [ ] `initiative done` on an active initiative is refused with exit 1 and nothing written when one of its missions is in each of `draft`, `ready`, `running`, `review`, `problem` and `held` (one test per state), the line naming that mission and its state; it is refused naming the ref when a mission ref cannot be read; it exits 0 when its missions are all `done` or `abandoned`, when it has none, and when a mission of another initiative is under way. `initiative abandon` exits 0 with a mission under way and leaves that mission's state unchanged. Shown by end-to-end tests.
- [ ] `status` with a draft initiative and a draft mission lists both, the initiative as `waits INI-0001 draft activate <title>` followed by `next minifactory initiative activate INI-0001`; with an open non-blocking question asked before the initiative was created, the initiative is still listed before the question; an active, a done and an abandoned initiative are not listed; `waiting` counts the draft initiative once beside the mission. Shown by end-to-end tests in `tests/cli/status.rs`.
- [ ] In the view, a draft initiative is a row of NEEDS YOU counted once; with it selected, `keys` is empty and `v` runs nothing and leaves the store unchanged, while a draft mission selected the same way still offers `v`. Shown by unit tests in `view/tests.rs` and `view/act_tests.rs`.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from the counts over `EntityKind::ALL` in `id/tests.rs`, `debt/tests.rs` and `defect/tests.rs`, the Work list in `tests/cli/help.rs`, and the rows and counts added in `marker.rs` and `race.rs`; each change is named in the report. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0048 is the rule. DEC-0010 makes the three moves human gates, through `require_human`. DEC-0040 keeps every entity readable by `show`, `list`, `log` and `search`, which is why `initiative show` and `initiative list` are those reads and not new ones.
- MIS-0077's report is how a new kind was stored and written last time: the `Stored` impl, the transport arms, the refusal order and exit codes, the `marker.rs` and `race.rs` rows.
- `entity.rs` holds `Decision` (an entity only the human moves, events without `by`) and the optional fields of `Mission` read back by serde defaults. `stored.rs` is where `Stored for Decision` resets the status at creation. `decision.rs` has the gate pattern, including a check of other entities under the lock (`supersede`). `status.rs` is the one gathering of `status` and of the view.

**Choices made by the author.**
- Two missions. This one builds the entity, its gates, the mission's field and the inbox; MIS-0084 lets notes and questions be written at an initiative, which changes the scope check of the seven note types and every caller of it.
- `initiative show` and `initiative list` call the functions of `show` and `list`: DEC-0048 names them, DEC-0040 keeps the generic reads, and one function cannot disagree with itself.
- Creating an initiative is open to every role, as `decision propose` and `mission new` are: a draft waits on the human, which is the gate. No session is needed.
- `abandon` is allowed from `draft` as from `active`: DEC-0048 makes it a gate without saying from where, and a draft nobody wants should not wait forever. `done` only from `active`.
- *Under way* is every mission state but `done` and `abandoned`: a draft mission of a done initiative would later run in it. An unreadable mission ref refuses `done`, the safe answer when the check cannot be made.
- A mission names its initiative at creation only, in the plan file, like its other fields (DEC-0029). The initiative's status is checked under the lock in the creation's attempt so that `mission new` and `initiative done` on one clone cannot interleave.
- Title and goal reuse the note rules (`check_line`, `check_body`): "a goal in a few lines" (DEC-0048) gets the note body's cap rather than a new number.
- Exit codes follow DEC-0041 as MIS-0077 applied them: 3 for a gate refused to an agent role, 1 for a model refusal, a missing entity, a content rule and the missions under way.
- The view gives a draft initiative no act: an act there would need `Act::Activate` and the confirm flow, and DEC-0028's acts are a separate change. Without that line, the existing `"draft" => Kind::Draft` would offer `mission ready INI-…`.
- Lane `full`: a new stored kind, sync of its refs, three human gates and a check under the store lock. Difficulty `high` for the coupling across model, store, every match on an entity kind, `status` and the view; model as MIS-0077 and MIS-0080.

**Existing code to reuse.** `check_line`, `check_body` in the model's `note.rs`; `one_line` in `progress.rs`; `Decision`'s `apply` shape in `entity.rs`; `Stored for Decision` in `stored.rs`; `mismatch`, `counter_moved_back` in `transport.rs`; `require_human`, `role_of`, `Actor`; `writer`, `retried`, `now`; `gate` in `decision.rs` (copy its shape, do not make it generic); `shown::parse`, `shown::missing`, `read::show_in`, `read::list`, `link` and `links_of_mission` in `read.rs`; `sync::unsent`; `status::gather` and `Waiting`; `view::model::waiting_missions`; `state_of`, `run_as`, `Repo`, `Pair` and the marker and lock helpers in the CLI tests; `write_commit` and `Pair` in `tests/store/common.rs`.

**Stop conditions.** If a change is needed outside `touches` (an exhaustive match on `EntityKind` or `EntityId` in a file not listed, or a file of the view other than `app.rs`), stop and say so in the report. If a mission ref written before this mission does not read back unchanged with the serde default alone, stop and say why. If a decision listed above looks wrong, stop and say so; do not edit it.
