+++
id = "MIS-0094"
title = "Hardening: initiative gates held by the store, rules that never select their own entities, drive names checked at every depth"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0010", "DEC-0011", "DEC-0047", "DEC-0048", "DEC-0050", "DEC-0053"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0053-answers-to-the-open-notebook-questions.md",
  "work/decisions/DEC-0048-an-initiative-groups-missions.md",
  "work/decisions/DEC-0010-human-gates-have-one-actor.md",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-model/src/drive/content.rs",
  "crates/minifactory-model/src/rule.rs",
]
touches = [
  "crates/minifactory-model/src/drive/content.rs",
  "crates/minifactory-model/src/drive/content/tests.rs",
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/parse.rs",
  "crates/minifactory-model/src/rule/evaluate.rs",
  "crates/minifactory-model/src/rule/tests.rs",
  "crates/minifactory-store/src/stored.rs",
  "crates/minifactory-store/src/write.rs",
  "crates/minifactory-store/tests/store/initiatives.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/question.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/drive.rs",
  "crates/minifactory-cli/tests/cli/init.rs",
  "crates/minifactory-cli/tests/cli/initiatives.rs",
  "crates/minifactory-cli/tests/cli/notes.rs",
  "crates/minifactory-cli/tests/cli/questions.rs",
  "crates/minifactory-cli/tests/cli/rules.rs",
  "work/notebook/NB-0047-the-secret-name-rule-judges-only-the-file-name.md",
  "work/notebook/NB-0182-the-init-no-working-tree-test-accepts-an-absent-key.md",
  "work/notebook/NB-0247-a-stray-ref-blocks-initiative-done.md",
  "work/notebook/NB-0248-initiative-gates-are-checked-only-in-the-cli.md",
  "work/notebook/NB-0249-done-on-a-draft-initiative-names-the-mission.md",
  "work/notebook/NB-0251-a-mistyped-initiative-id-is-exit-3-for-an-agent.md",
  "work/notebook/NB-0252-mis-0085-preserved-behaviour-line-omits-listed-output-changes.md",
  "work/notebook/NB-0253-drive-bound-to-does-not-check-the-session-role.md",
  "work/notebook/NB-0254-a-file-named-only-png-is-an-image.md",
  "work/notebook/NB-0255-a-rule-table-not-a-list-reads-as-not-toml.md",
  "work/notebook/NB-0256-rule-fields-are-public-and-bypass-parse.md",
  "work/notebook/NB-0258-the-inbox-rule-feeds-on-its-own-questions.md",
  "work/notebook/NB-0259-bare-init-test-passes-without-the-rules-key.md",
  "work/notebook/NB-0260-is-note-skips-rules-lines-beyond-the-allowed-tests.md",
]
drives = []
+++

## Objective

Fourteen open notebook notes on initiatives, rules and drives say the same thing in different places: a rule is held by one caller and trusted everywhere else. Today an initiative's three human gates are checked only by the CLI, so `Writer::append::<Initiative>` moves one for any role (NB-0248); `initiative done` refuses on a misnamed ref and names a mission instead of a draft status (NB-0247, NB-0249); an agent that mistypes an initiative gets a refusal that does not say so (NB-0251); a drive save trusts the session named by the environment whatever its role (NB-0253), judges secret names on the last segment only (NB-0047) and takes a file named `.png` for an image (NB-0254); a rule can be built by hand around `parse` (NB-0256), a `[rule]` table reads as bad TOML (NB-0255), and the inbox rule selects its own questions (NB-0258). After this mission each of those rules is held where DEC-0053 and the notes ask, three tests that a missing JSON key passes are tightened (NB-0182, NB-0259, NB-0260), NB-0252 is closed as obsolete because the `write-mission` skill 2.2.0 already asks the author to name every test a mission makes false (DEC-0064, MIS-0111), and the fourteen notes are closed. The tests named in the checklist show each result.

## Scope

**Out of scope.**
- The project drive of `init` (MIS-0090) and the session drives of `run` and `orchestrate` (DEC-0052): other missions. This one does not touch `crates/minifactory-cli/src/init.rs` or `crates/minifactory-cli/src/run.rs`; it edits `tests/cli/init.rs` only in the two assertions of milestone 5.
- Moving `initiative done`'s check of missions under way into the store: it stays in the CLI, as DEC-0010 places checks; see Accepted risks.
- A store-level gate on `Decision` events (`accept`), which has the same shape as NB-0248: no note of this mission names it. A later note, if wanted.
- Requiring a live session in `bound_to` (NB-0253's second point): DEC-0053 asks for the role only.
- Making `Proposal`'s fields private: NB-0256 names `Rule` and `Action`; see Accepted risks.
- Changing which notes a rule selects beyond NB-0258: the rest of the selection was settled by MIS-0087.
- A scan of drive file contents for secrets: DEC-0053 says the rule is a guard on names.
- A sentence in the shipped `crates/minifactory-cli/instructions/author.md` or a new version of the instructions set for NB-0252: the 2.2.0 changelog leaves the shipped texts to a mission of their own, and the skill already holds the rule (see Notes).

**Accepted risks.**
- A human, or code that passes `Role::Human`, through the store library can still append `Done` to an initiative with a mission under way: the store refuses the gate to every other role, and the under-way check stays in the CLI. Only a caller written to bypass its own CLI takes this path.
- A ref written with git plumbing still bypasses the store's gate (DEC-0006, DEC-0010: detected, not prevented).
- A drive saved before this mission with a file the wider secret rule now refuses (for example `findings/.env/notes.md` or `findings/id_ed25519`) can no longer be restored: the restore refusal names the file, and a new save without it repairs the drive. Refusing is the conservative answer for a likely secret.
- A hand-built `Proposal` can still carry an `Action::Propose` over notes that are not debts or defects: only code written to defeat the model does it, as NB-0256 says of `Rule`, and `evaluate` is the one path that builds proposals.

**Review focus.**
- The store gate covers both write paths, `append` and `activate_initiative`, for each of the five agent roles (`Author`, `Coder`, `Reviewer`, `Fixer`, `Steward`), and still lets the human through and lets any role create an initiative (milestone 3).
- Secret names at depth: a folder segment such as `.env/` is refused, and every name refused today is still refused (milestone 1).
- `initiative done` still refuses on a well-named mission ref that cannot be read, while ignoring a misnamed one (milestone 4).
- An entity a rule wrote is never counted by a rule, including by the rule that wrote it, while notes written by a person are counted as before (milestone 2).
- `Rule` cannot be built or changed outside the model crate, and `rules check` and the runs after a write print the same lines as before (milestone 2).

## Milestones

1. **Drives refuse secret names at every depth, refuse an image with no name, and bind an agent to its session only under its own role, tests first.** In `drive/content.rs` (exists), the secret rule judges every segment of a path, folders included, case-insensitively as today: a segment is refused when it starts with `.env`, starts with `id_rsa`, `id_dsa`, `id_ecdsa` or `id_ed25519`, or ends with `.pem`, `.key`, `.p12` or `.pfx`. This contains DEC-0053's list and keeps every refusal of today (`.env.local`, `id_rsa.pub`, `id_rsa.png`); the issue stays `ContentIssue::Secret` naming the full path. An image's name must have at least one character before its extension: `.png`, `.jpg`, `.jpeg` and `.webp` (any case) are judged as non-images, so PNG bytes under the name `.png` are refused as binary; `a.png` stays an image. In `crates/minifactory-cli/src/drive.rs`, `bound_to` binds an agent to the session `MINIFACTORY_SESSION` names only when that session's `role` is the agent's role; otherwise it binds to nothing, the safe answer that exists today for a missing session. A steward under its own session binds to its session and to no initiative, as today (its session has no mission, MIS-0091). Unit tests first in `drive/content/tests.rs` for `findings/.env/notes.md`, `findings/id_ed25519`, `a/b.p12/c.md`, `cert.pfx`, `findings/id_ecdsa_sk`, the five image names; end-to-end tests first in `tests/cli/drive.rs`: a `drive save` of `findings/id_ed25519` is refused naming it; a reviewer whose environment names a coder's session of a mission of the initiative is refused the initiative drive with today's save refusal and exit 3, and the same reviewer under a reviewer session of that mission saves; a reviewer naming a coder's session is refused that session's drive, and the coder saves it.

2. **No rule selects an entity a rule wrote, a `[rule]` table has its own refusal, and a `Rule` is built only by `parse`, tests first.** In `rule/evaluate.rs`, a note whose facts carry a `rule` (an alert or a question a rule wrote) is never selected by any rule (DEC-0053); every other note is selected as before. In `rule/parse.rs` and `rule.rs`, a new variant `RuleError::NotAList { found: &'static str }` replaces `NotToml` when the `rule` key holds anything but an array, with the text `rule must be a list of [[rule]] tables, not {found}`, `found` being `a [rule] table` for a table and `a single value` for every other kind; `NotToml` stays for text that is not TOML. `Rule`'s fields and `RuleSet`'s `rules` field become private to the `rule` module; read accessors give what a caller outside the model reads (`Rule::name`, `Rule::action`, `RuleSet::rules` returning a slice), and `crates/minifactory-cli/src/rules.rs` uses them. A `compile_fail` doctest on `Rule`, in the style of the one on `Stored` in `crates/minifactory-store/src/stored.rs` (exists), shows that a `Rule { .. }` literal does not compile outside the crate. Unit tests first in `rule/tests.rs` (the exhaustive `refusal` helper gains the arm); an end-to-end test first in `tests/cli/rules.rs` reproduces NB-0258 (an inbox rule with `types = ["question"]`, `blocking = false`, `missions_since = 1`, three missions taken to `review valid` one after the other) and asserts exactly one inbox question is written, linking only the question the human asked; another runs `rules check` on a `[rule]` file and finds `[[rule]]` in its error line.

3. **The store refuses an initiative's human gate to every role but the human, tests first.** In `crates/minifactory-store`, writing an `Activated`, `Done` or `Abandoned` event of an initiative with an actor for which `Role::is_human` (exists) is false is refused with `StoreError::WrongRecord` (exists, no new variant), its reason naming DEC-0010, and nothing is written: no ref moves and, for `activate_initiative`, no drive is created. The check sits in the path both `Store::append` and `Writer::activate_initiative` go through (`prepare_append` in `write.rs`), through a hidden hook of `Stored` beside `refused_by_append`, so no write path skips it. Creating an initiative stays open to every role (DEC-0010: a draft waits on the human). Store tests first in `tests/store/initiatives.rs`: for each of `Author`, `Coder`, `Reviewer`, `Fixer` and `Steward`, `append` of each of the three events and `activate_initiative` with a drive are refused, and the refs and the drive counter are unchanged; the human's three moves still succeed; each of the five agent roles still creates a draft initiative (the steward does, MIS-0091). Every existing caller already passes the human (checked at ffe1501: `initiative.rs` of the CLI through `role_of(actor)` after `require_human`, and every store, view and CLI test through `HUMAN_ACTOR` or plumbing); if one does not, stop and say so in the report.

4. **`initiative done` checks the life cycle first and ignores misnamed refs, and an agent's refusal at another initiative names a missing or inactive one, tests first.** In `crates/minifactory-cli/src/initiative.rs`, `done` checks the event against the initiative's status before it reads missions: on a draft, done or abandoned initiative with missions under way it exits 1 naming the status, as it does without missions (NB-0249). Its check of mission refs refuses only on strays whose reference is exactly the ref the layout gives a mission identifier (`refs/minifactory/missions/MIS-NNNN`); a misnamed ref under `refs/minifactory/missions/` (`junk`, `MIS-1`) is ignored (NB-0247). In `note.rs` and `question.rs`, when the model refuses an agent the scope of an initiative that is not its session mission's, the exit stays 3 and the refusal's line gains `; <INI> does not exist in this repository` with the fix `minifactory list initiatives` when the initiative is missing, or `; <INI> is <status>` when it is draft, done or abandoned; at an active initiative the line is unchanged (DEC-0053, NB-0251). End-to-end tests first in `tests/cli/initiatives.rs`, `tests/cli/notes.rs` and `tests/cli/questions.rs`, each failing before the change.

5. **The tests that a missing key passes are tightened, and the fourteen notes are closed, tests first.** In `tests/cli/init.rs`, `a_repository_with_no_working_tree_gets_no_line_and_null` and `a_bare_repository_gets_no_rules_file_and_the_json_says_null` assert that the key (`checks_tracked`, `rules`) is present in the JSON object, then that it is null. In `tests/cli/common.rs`, `is_note` skips only the two exact lines `rules written .minifactory/rules.toml` and `rules kept .minifactory/rules.toml`, not every line starting with `rules `. NB-0252 asked for one author sentence on changed outputs; `.claude/skills/write-mission/SKILL.md` (2.2.0) already requires the author to name each existing test the mission makes false, with its file and new result, in a checklist line or in Notes (DEC-0064), so no skill, shipped text or instructions version changes here. Then each of the thirteen other notes in `touches` gets `status = "fixed"` and `disposition = "fixed by MIS-0094"`, with ` (DEC-0053)` added for NB-0047, NB-0251, NB-0253, NB-0254 and NB-0258; NB-0047, which has no `disposition` key, gains one; NB-0252 gets `status = "obsolete"` and `disposition = "obsolete: the write-mission skill 2.2.0 asks the author to name every test a mission makes false (DEC-0064, MIS-0111); MIS-0094"`. If the code prints no `checks_tracked` or no `rules` key, stop and say so in the report.

## Checklist

- [ ] `DriveLimits::check` refuses as `Secret`, naming the full path, `findings/.env/notes.md`, `findings/id_ed25519`, `a/b.p12/c.md`, `cert.pfx`, `findings/id_ecdsa_sk` and `X.PEM`, and still refuses every path of `a_file_named_like_a_secret_is_refused_naming_it`; it still accepts `env.md`, `environment.md`, `keys.md`, `pem/notes.md`, `rsa.md` and `id.md`. Shown by unit tests in `drive/content/tests.rs`.
- [ ] `DriveEntry::file` gives a non-image kind for PNG, JPEG and WebP bytes named `.png`, `.PNG`, `.jpg`, `.jpeg` and `.webp`, and still gives `Image` for `a.png`, `b.jpg` and `c.webp`. Shown by unit tests in `drive/content/tests.rs`.
- [ ] `drive save` of a folder holding `findings/id_ed25519` exits 1 naming that path and moves no ref. Shown by an end-to-end test in `tests/cli/drive.rs`.
- [ ] A reviewer (`MINIFACTORY_ROLE=reviewer`) whose `MINIFACTORY_SESSION` names a coder's session of a mission of an active initiative is refused `drive save` of that initiative's drive, exit 3, no ref moved; the same reviewer naming its own reviewer session of that mission saves it. A reviewer naming a coder's session is refused that session's drive, and the coder under its own marker saves it. Shown by end-to-end tests in `tests/cli/drive.rs`.
- [ ] With an inbox rule of `types = ["question"]`, `blocking = false`, `missions_since = 1`, one question asked by the human, then three missions taken to `review valid` one after the other, exactly one inbox question is written over the whole run, linking only the human's question; `rules check` after it lists `rule <name> none`. Shown by an end-to-end test in `tests/cli/rules.rs` that fails before the change.
- [ ] `evaluate` never selects a note whose facts carry a `rule`, for an alert rule over alerts and an inbox rule over questions, and still selects the same alerts and questions with no `rule`. Shown by unit tests in `rule/tests.rs`.
- [ ] `parse("[rule]\nname = \"a\"\n")` returns `RuleError::NotAList` whose text contains `[[rule]]` and `a [rule] table`; `parse("rule = 3\n")` returns `NotAList` with `a single value`; `parse("[[rule]\nname =")` still returns `NotToml`. `rules check` on a `[rule]` file exits 1 with one line containing `[[rule]]`. Shown by unit tests in `rule/tests.rs` and an end-to-end test in `tests/cli/rules.rs`.
- [ ] A `Rule { .. }` struct literal outside `minifactory-model` does not compile, shown by a `compile_fail` doctest run by `cargo test --doc -p minifactory-model`; the workspace builds with `Rule`'s and `RuleSet`'s fields private, so `crates/minifactory-cli` reads rules only through the accessors (`cargo check --workspace`).
- [ ] Through the store, for each role of `Author`, `Coder`, `Reviewer`, `Fixer` and `Steward`, `append::<Initiative>` of `Activated`, `Done` and `Abandoned`, and `activate_initiative` with a drive, return `StoreError::WrongRecord` naming DEC-0010; every ref, the drive counter and the drive refs are unchanged. The human still activates, finishes and abandons, and each of the five agent roles still creates a draft initiative. Shown by store tests in `tests/store/initiatives.rs` that fail before the change.
- [ ] `initiative done` on a draft initiative with a draft mission naming it exits 1 naming `draft` and not the mission; on a done and on an abandoned initiative with a mission under way, it names `done` and `abandoned`; on an active one with a mission under way the refusal is unchanged. Shown by end-to-end tests in `tests/cli/initiatives.rs`.
- [ ] `initiative done` with `refs/minifactory/missions/junk` and `refs/minifactory/missions/MIS-1` planted, and no mission under way, exits 0 and the initiative is `done`; with an unreadable `refs/minifactory/missions/MIS-0002` it still refuses naming it (`done_is_refused_naming_a_mission_ref_that_cannot_be_read` passes unchanged). Shown by end-to-end tests in `tests/cli/initiatives.rs`.
- [ ] An agent under its session writing a note (each of the seven types) or asking a question at `INI-0099`, missing, exits 3 with one line containing `INI-0099 does not exist in this repository` and the fix `minifactory list initiatives`; at a draft, a done and an abandoned initiative not its mission's, exit 3 naming `draft`, `done` and `abandoned`; at an active initiative not its mission's, exit 3 with the line of today. No counter moves in any case. Shown by end-to-end tests in `tests/cli/notes.rs` and `tests/cli/questions.rs`.
- [ ] The two `init` tests assert the presence of `checks_tracked` and of `rules` before their null, and each fails if the key is removed from the output (checked by hand once, written in the report). `is_note` no longer skips a line `rules none` or `rules other`. Shown by `tests/cli/init.rs`, and a unit check of `is_note` in `tests/cli/common.rs`.
- [ ] The thirteen notes of `touches` other than NB-0252 have `status = "fixed"` and a `disposition` naming MIS-0094, and DEC-0053 for the five it answered; NB-0252 has `status = "obsolete"` and a `disposition` naming MIS-0111 and MIS-0094. Shown by `grep -H "^status\|^disposition"` on the fourteen, in the report.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, except the `refusal` helper's new arm in `rule/tests.rs` and the two `init.rs` tests above, each named in the report (the tests of `rule/tests.rs` are a child module of `rule` and read the private fields as they are: they do not change). Outputs changed by this mission: `initiative done` on a draft, done or abandoned initiative with missions; the agent refusal at a missing or inactive initiative; `rules check` on a non-list `rule`; if an existing test asserts one of them, the report names it. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Read each note in `touches` in full before its milestone**: NB-0047 and NB-0254 (milestone 1, with NB-0253), NB-0255, NB-0256 and NB-0258 (milestone 2), NB-0248 (milestone 3), NB-0247, NB-0249 and NB-0251 (milestone 4), NB-0182, NB-0259 and NB-0260 (milestone 5); NB-0252 only to close it. Each holds its reproduction.

**Why the context entries are there.** DEC-0053 answers NB-0047, NB-0251, NB-0253, NB-0254 and NB-0258; its table is the authority on them. DEC-0048 and DEC-0010 are the initiative's gates and where checks live. `stored.rs` holds the `refused_by_append` hook and the `compile_fail` doctest whose pattern milestones 2 and 3 follow. `initiative.rs`, `content.rs` and `rule.rs` are the main files changed.

**Choices made by the author.**
- NB-0248's gate goes in the store, not the model: the model's `apply` has no actor, and adding one to `InitiativeEvent` would change the stored format. The store already refuses by record (`refused_by_append`); this adds the actor. The under-way check stays in the CLI (Accepted risks).
- The secret rule is DEC-0053's list widened to keep today's refusals (`starts_with(".env")`, `starts_with("id_rsa")`), so no existing assertion loosens: DEC-0053 asks for the conservative answer, and allowing `id_rsa.pub` or `.envrc` again would be a loosening it does not ask for. "At any depth" is read as every segment, so a folder named `.env` is refused (NB-0047's first case).
- NB-0251 keeps exit 3: an agent at another initiative is refused for who it is, whatever the initiative's state; DEC-0053 asks that the refusal name the cause, not that it change class.
- NB-0256: private fields with accessors, not a checked constructor, because `parse` is the only legitimate builder and nothing outside the model builds a `Rule` today.
- NB-0258 is applied in the model's selection, not in the CLI's facts, so `rules check` and the runs after a write agree and the rule is unit-tested.
- NB-0252 closes `obsolete`, not `fixed`: when this mission was written the skill lacked its sentence; MIS-0111 (2.2.0, DEC-0064) then made the author list every test a mission makes false, which covers the note's case (MIS-0085's preserved-behaviour line missed five tests that assert a changed output). The shipped `author.md` still lacks DEC-0064; the 2.2.0 changelog leaves the shipped texts to a later mission, so this one adds no sentence and no version.

**Tests this mission makes false (DEC-0064).** None needs a new expected result except the two `init.rs` assertions of milestone 5 (tightened, not reversed) and the `refusal` helper's new arm. Searches run, with hits:
- Secret names and images: `git grep -n 'id_rsa\|\.pem\|\.p12\|\.pfx\|ContentIssue::Secret'` outside `content.rs`: `cli/src/drive.rs:1119` (matches every `ContentIssue`, no name) and `tests/cli/boundary.rs:145-159` (`findings/.env` refused: still refused). `a_file_named_like_a_secret_is_refused_naming_it` (`drive/content/tests.rs:258`) keeps every path of both its lists; the image names of `drive/content/tests.rs:517-540` keep theirs.
- `bound_to`: `git grep -n 'MINIFACTORY_SESSION' -- crates/minifactory-cli/tests` 32 hits; the drive tests that name a session under a role (`an_initiative_drive_is_saved_by_...`, `a_session_drive_is_saved_from_its_session_only`, `a_project_and_a_mission_drive_do_not_read_the_session_variable` in `tests/cli/drive.rs`) name a session of the same role wherever they expect a save, so none is false. The refusal of a reviewer naming a coder's session drive already holds (`saves(.., "reviewer", Some(&mine), false)` in `a_session_drive_is_saved_from_its_session_only`): milestone 1's end-to-end tests fail before the change only for the initiative drive.
- Rules: `git grep -n 'NotToml\|must be a list' -- crates/minifactory-model` 6 hits, in `rule.rs`, `rule/parse.rs` and `rule/tests.rs` (`text_that_is_not_toml_is_refused` keeps `NotToml`; `a_rule_table_that_is_not_an_array_of_tables_is_refused` asserts only `is_err()`), none in the CLI tests; `git grep -n 'Rule {\|rule::Rule'` outside `rule/`: 0 hits; `rule.rs` of the CLI is the only reader of `Rule` and `RuleSet` fields outside the model (`plan.rs:109` reads a `Proposal`'s field, which stays public). No unit test of `rule/tests.rs` builds a rule that selects an alert or a question carrying a `rule`; the three inbox tests of `tests/cli/rules.rs` (lines 347, 670, 723) count questions with none: confirm by running them.
- Initiative gates: `git grep -n 'InitiativeEvent::\(Activated\|Done\|Abandoned\)'` 47 hits, in the model, `initiative.rs` of the CLI, `view/ledger_tests.rs`, `tests/cli/drive.rs:807` and the store tests: each store or CLI append passes the human or writes with plumbing (`tests/store/clean.rs:1020` through `write_history_at`).
- `initiative done`: `done_is_refused_by_a_mission` and the six macro tests run on an active initiative, `done_is_refused_naming_a_mission_ref_that_cannot_be_read` plants `MIS-0002` and `MIS-0003`, both well named: none changes.
- Agent refusals at an initiative: `an_agent_is_refused_another_initiative_and_a_mission_that_names_none` (`tests/cli/notes.rs:3321`) asserts exit 3 and that the line contains the initiative: the longer line still passes. The steward's refusal at an initiative scope takes the same path (`check_scope` gives it no place) and gains the same suffix; no test is required for it.
- Outputs of milestone 5: `is_note` is called by `assert_one_line` only (`tests/cli/common.rs:481`); the lines it must still skip are the two `init` lines `rules written .minifactory/rules.toml` and `rules kept .minifactory/rules.toml`, printed in `init.rs`.

**Time budget (DEC-0066).** The end-to-end test of NB-0258 takes three missions to `review valid` one after the other, with a rule file and a question: each mission costs about fifteen runs of the binary. Build it from the cheapest helpers of `tests/cli/rules.rs` and `tests/cli/common.rs` and measure it alone (`--report-time`); over 10 s needs a reason in the report.

**Files shared with other drafts.** MIS-0092 (draft) also changes `rule.rs`, `rule/parse.rs`, `rule/tests.rs`, `rules.rs`, `tests/cli/rules.rs`, `tests/cli/init.rs` and `tests/cli/main.rs`: it adds a field to `RuleSet` and a variant to `RuleError`, which this mission makes private and extends. Whichever merges second rebases and keeps both.

**Existing code to reuse.** `Role::is_human`; `StoreError::WrongRecord`; `Stored::refused_by_append` and its call in `write.rs`; `prepare_append`, which `activate_initiative_held` in `crates/minifactory-store/src/drive.rs` already calls (do not edit that file: the check in `prepare_append` covers it); `check_scope_exists` in `note.rs` for the wording of a missing or inactive initiative; `plant`, `with_active`, `in_state` in `tests/cli/initiatives.rs`; `with_initiatives`, `session`, `fails`, `write_args` in `tests/cli/notes.rs`; the session helpers of `tests/cli/drive.rs`; the review helpers and rule fixtures of `tests/cli/rules.rs`; `layout::ref_of` for a mission's ref name.

**Stop conditions.** If a file outside `touches` must change (in particular `init.rs`, `run.rs`, the store's `drive.rs`, or a caller of `Rule`'s fields outside `rules.rs`), stop and say so in the report. If an existing caller of the store appends an initiative event with a non-human role, stop and say so. If a decision listed above looks wrong, stop and say so; do not edit it.
