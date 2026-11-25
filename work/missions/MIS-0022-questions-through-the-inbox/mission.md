+++
id = "MIS-0022"
title = "Questions: an agent session asks, the question waits in the inbox, the human answers"
status = "ready"
lane = "full"
difficulty = "medium"
model = "opus"
decided = ["DEC-0009", "DEC-0010", "DEC-0016", "DEC-0017"]
context = ["CLAUDE.md", "work/decisions/DEC-0017-questions-go-through-the-inbox.md", "work/decisions/DEC-0016-sessions-are-recorded-in-refs.md", "work/missions/MIS-0020-session-entity/report.md", "crates/minifactory-model/src/session.rs", "crates/minifactory-cli/src/inbox.rs", "crates/minifactory-cli/src/decision.rs", "crates/minifactory-cli/src/actor.rs"]
touches = ["crates/minifactory-model/src/**", "crates/minifactory-store/src/**", "crates/minifactory-store/tests/store/questions.rs", "crates/minifactory-store/tests/store/group.rs", "crates/minifactory-store/tests/store/main.rs", "crates/minifactory-cli/src/**", "crates/minifactory-cli/tests/cli/questions.rs", "crates/minifactory-cli/tests/cli/inbox.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

DEC-0017 makes an agent's question an entity that waits in the human's inbox. Today an agent that needs the human can only write the question in its report, which nobody reads before the review. After this mission:
- the model and the store have a `Question` entity (`QST-NNNN`, one ref each, DEC-0009), linked to its mission and to the session that asked it (DEC-0016);
- an agent session asks with `minifactory question ask`;
- an open question appears in `minifactory inbox` beside proposed decisions and draft missions, oldest first;
- the human answers with `minifactory question answer`, a human gate (DEC-0010);
- `list questions`, `show`, `log` and `board` show questions and their answers, in text and `--json`.

This mission does not change `run`: refusing a role whose question waits, passing the answer to the next session, and ending a session as waiting are the next mission's (see Scope).

## Scope

**Out of scope.**
- `run` refusing to launch a role whose question is open, passing the question and its answer to the next session, and a session ending as waiting on a question: a later mission, after MIS-0024, because `run.rs`, `run/`, `session.rs` and `tests/cli/run_sessions.rs` are changed by MIS-0024 in parallel. This mission does not edit those four paths, although `crates/minifactory-cli/src/**` covers the first three.
- The skills telling an agent when to ask and how to stop (`.claude/skills/`): a later change of the instructions set.
- Answering through an MCP server: DEC-0007 and DEC-0010 already cover a human through an agent; no MCP code here.
- Changing or withdrawing a question, or answering it twice: a question is asked once and answered once.
- Pushing to the authority from `ask` or `answer`: these commands write locally, like every write command but `run`; `sync` sends them.

**Accepted risks.**
- A `MINIFACTORY_SESSION` value set by hand to another running session of the same role: the question is recorded on that session. Accepted: DEC-0010 detects after the fact, and the role marker carries the same trust.
- Question text is free text printed as written: the same as decision and mission titles today (NB-0078 records the same for hosts).

**Review focus.**
- `question answer` passed by an agent role, or `question ask` passed by the human: milestone 3, one case per role.
- An answered question still in the inbox, or an open one missing from it: milestone 4.
- An existing kind's behaviour changing because `EntityKind` gained a variant (listing, parsing, refs, counters, sync): milestones 1 and 2, through the existing tests.
- A question accepted without a live session behind it (no `MINIFACTORY_SESSION`, an unknown session, an ended session, a session of another role): milestone 3.

## Milestones

1. **The question in the model, tests first.** In `crates/minifactory-model/src/` (exists), `EntityKind` gains `Question` with the prefix `QST` and the name `question`. `QuestionId` follows the other numbered identifiers. A `Question` snapshot holds:
   - `id`, `mission`, `session` (a `SessionId`) and `role` (an agent role);
   - `text`: one or more lines, not blank;
   - `options`: zero to nine, each a non-blank single line, no two equal;
   - `asked_at`;
   - `answer`: none, or the answer's text (not blank) and its time.

   One event: `Answered { at, text }`. A second answer is refused, and so is an answer earlier than `asked_at`. The state is `open` without an answer and `answered` with one.

   Unit tests, written first, cover:
   - each field rule, accepted and refused: blank text, ten options, a blank option, an option with a line break, two equal options, the human as role;
   - an answer accepted, a second answer refused, an answer before the question refused;
   - each state.

   Leaves the store to milestone 2.

2. **The store keeps questions, tests first.** The store (exists) lays questions out like the other kinds: `refs/minifactory/questions/QST-NNNN` and a counter. Its `list`, `read`, `history`, `log`, `allocate` and `append` work for questions as for sessions, including strays and a snapshot equal to the replay, and `sync` carries question refs. Every exhaustive match on `EntityKind` or `EntityId` in the three crates gets its `Question` arm, never a catch-all. The `unreachable!()` arm of `tests/store/group.rs` gains `EntityId::Question(_)` with no assertion changed.

   Store tests in `tests/store/questions.rs`, written first, cover:
   - allocate, create, answer;
   - the snapshot equals the replay;
   - a second answer is refused and writes nothing;
   - a question ref reaches a second clone through `sync`.

3. **Asking and answering, tests first.** Two commands write questions.

   `minifactory question ask <TEXT> [--option <TEXT>]...` is run by an agent session.
   - The actor (`Actor::from_env`, exists) must be an agent role. The human is refused, with one line saying that a human decides and does not ask.
   - `MINIFACTORY_SESSION` must name a session that exists, has no end, and whose role is the actor's role.
   - The question's mission, session and role come from that session.
   - It prints the new identifier, and `--json` gives `id`, `mission` and `session`.
   - Each refusal is one line on stderr with exit 1 and writes nothing. The refusals are: the human; the variable unset; a malformed identifier; an unknown session; an ended or lost session; a session of another role; and each field rule of milestone 1.

   `minifactory question answer <QST-ID> <TEXT>` is a human gate.
   - It uses `require_human` (exists, reuse) as `decision accept` does.
   - It records the answer and prints the question's identifier and its new state.
   - It refuses, writing nothing: each agent role (`author`, `coder`, `reviewer`, `fixer`); an answered question, naming when it was answered; an unknown question; a blank answer.

   Both commands write under the store lock (`crate::write::writer`, exists) and push nothing.

   End-to-end tests in `tests/cli/questions.rs`, through the binary, written first, cover every refusal above and the accepted case of each command. Each test uses sessions written through the store, as `tests/cli/sessions.rs` does, and checks that `state_of` is unchanged after a refusal.

4. **Questions in the inbox and the read commands, tests first.**
   - `minifactory inbox` lists each open question, with `waits for an answer`, its mission and the first line of its text. It is ordered with the existing items by the time the question was asked, oldest first. An answered question is not listed.
   - `list questions` accepts `--where state=open|answered` and `--where mission=<MIS-ID>`.
   - `show QST-…` gives the text, the options numbered from 1, the session, the mission, and the answer with its time.
   - `log QST-…` gives the question and its answer as events.
   - `board <MIS-ID>` gains a `questions` section listing the mission's questions with their state.
   - Each of these prints text and `--json` carrying the same data, and writes nothing.

   End-to-end tests, written first, in `tests/cli/questions.rs` and `tests/cli/inbox.rs` (exists) cover:
   - one open question shown in the inbox between an older proposed decision and a newer draft mission;
   - the same question gone from the inbox once answered;
   - two questions in their asking order;
   - each `--where` filter;
   - `show`, `log` and `board` with an open and with an answered question;
   - `state_of` unchanged after each read.

   The existing inbox tests keep their assertions.

## Checklist

- [ ] The model accepts a question with text, zero to nine options and an agent role. It refuses blank text, ten options, a blank option, an option with a line break, two equal options and the human as role. These cases are shown by unit tests that fail before the code.
- [ ] The model accepts one answer and refuses a second answer and an answer earlier than the question. The state is `open`, then `answered`. Both are shown by unit tests.
- [ ] The store creates, reads, replays, lists, answers and syncs questions like the other kinds, the snapshot equal to the replay and a refused answer writing nothing, shown by store tests.
- [ ] `question ask` run by an agent session with a live session of its role creates a question on that session's mission and prints its identifier. It refuses each of the cases below with exit 1, one line on stderr and `state_of` unchanged, shown by end-to-end tests:
  - the human;
  - `MINIFACTORY_SESSION` unset, malformed or unknown;
  - an ended session, a lost session, and a session of another role;
  - each field rule.
- [ ] `question answer` run by the human records the answer. It is refused with exit 1 and `state_of` unchanged, shown by end-to-end tests, for:
  - each of `author`, `coder`, `reviewer` and `fixer`;
  - an answered question, with the line naming when it was answered;
  - an unknown question;
  - a blank answer.
- [ ] `inbox` lists an open question with `waits for an answer`, in asking order among the existing items, and drops it once answered, in text and JSON, shown by end-to-end tests.
- [ ] `list questions` with each `--where` filter, `show`, `log` and `board` show questions with their options and answers, in text and JSON carrying the same data, and write nothing, shown by end-to-end tests.
- [ ] Preserved behaviour: every existing test of the six other kinds, the existing tests of `inbox`, and the existing `run` tests pass with their assertions unchanged. `run.rs`, `run/`, `session.rs` and `tests/cli/run_sessions.rs` are not modified, shown by `git diff --stat` against the base commit.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the sync and race tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.**
- DEC-0017 is the rule this mission builds.
- DEC-0016 and MIS-0020's report show the most recent kind added: follow how `Session` was added across the model, the store and the CLI.
- `inbox.rs` holds the inbox to extend: its `waiting` helper takes a predicate.
- `decision.rs` shows a human gate command.
- `actor.rs` holds `require_human` and `require_role`.

Adding a variant to `EntityKind` breaks every exhaustive match on it: give each its arm (NB-0046). `touches` covers the three crates' sources for that reason. An exhaustive match on `EntityKind` or `EntityId` in `run.rs`, `run/` or `session.rs` would be a reason to stop; at commit `9afee7a` there is none.

**Choices made by the author.**
- `ask` requires a live session (`MINIFACTORY_SESSION` naming a session with no end, of the actor's role). DEC-0017 links each question to the session that asked it, and the next mission resumes through `run`.
- The question's mission comes from the session, not from an argument, so an agent cannot file a question on another mission.
- At most nine options, single-line, so they can be numbered and typed.
- `answer` takes free text and not an option number. The human may copy an option; a number would add a second input form for no gain now.
- The inbox orders a question by `asked_at`, like the other items, which use the time they began to wait.
- No push from `ask` or `answer`, the rule of every write command except `run`.

**Notebook notes.** NB-0078 (free text printed raw) applies by analogy and stays open. NB-0079 (a mission that adds an `EntityKind` variant must search every exhaustive match, tests included) is why `tests/store/group.rs` is in `touches`.

**Stop condition.** If a change is needed outside `touches`, or in the four paths Scope reserves to MIS-0024, stop and say so in the report. No new dependency.
