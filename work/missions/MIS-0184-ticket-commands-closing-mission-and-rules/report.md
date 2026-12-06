# MIS-0184 report

Complete: 7 of 7 checklist lines covered; `cargo fmt`, `cargo clippy -p minifactory-model -p minifactory-server -p minifactory-cli --all-targets -- -D warnings` and the tests of the three crates pass on the last commit, except the tests that need the `duckdb` binary or the `.claude/skills/run-bench` file, which fail on `origin/main` too (see Commands).

## What was built

**Milestone 1, model and server.** `Mission.closes: Vec<TicketId>` (written once at creation, absent from older snapshots). `may_pass_triage` in `ticket.rs`: the human, the steward and the policy may take a ticket out of triage or set it aside, and `Stored::refused_for` keeps every other role out. The server's writer reads the Settings and passes the steward or the policy only where `decide(Gate::TriageTicket, ...)` says so (`State::check_triage_gate`), and requires the event's `by` to be the writer. `State::followed` runs after every write that moves a mission or accepts a ticket: it derives `TicketEvent::Followed` from the states of all the missions that close the ticket (`Ticket::follow`), writes it as `Role::Policy` through `judge::replay`, and adds the ticket to what the write answers so the sync sends it. `State::check_closes` refuses a mission that closes a missing, done or won't do ticket, or one twice. `CodeBackend::close_issue` and its GitHub implementation, and `issues_flow` (`close_done`, `watch`), close the issue of a done ticket whose source is a GitHub issue.

**Milestone 2, CLI.** `minifactory ticket {list, show, new, accept, wontdo}` (`ticket.rs`, `cli.rs`, `notes::tickets`), `mission new --closes <ID>` and the `closes` key of a plan file (`plan.rs`, `mission.rs`), the `ticket` line of `--help`, and the role instructions: the coder, fixer and reviewer write defects, debts and risks with `ticket new`, and the steward text says which gate is its.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| A ticket named by `closes` is planned while the mission is draft or ready, in progress while it runs, done when it merges, backlog when abandoned | `ticket_follow::a_ticket_follows_the_mission_that_closes_it_and_goes_back_when_it_is_abandoned`, `ticket_follow::a_ticket_is_done_when_the_mission_that_closes_it_is` (server, through the board as the flow writes it); `TicketStatus::following` in `ticket/tests.rs`; CLI `tickets::a_mission_that_closes_a_ticket_moves_it_and_a_given_up_one_gives_it_back` | draft, ready, running, abandoned, done | pass |
| Two missions close one ticket; the first abandoned and the second merged leave it done | `ticket_follow::two_missions_close_one_ticket_and_the_abandoned_one_does_not_undo_the_merged_one` | abandoned first, then done | pass |
| A ticket by an agent starts in triage, by the human in backlog; `ticket accept` by an agent is refused under policy `human` and passes under `auto` | `tickets::ticket_new_writes_in_the_backlog_for_the_human_and_in_triage_for_an_agent`, `tickets::accept_moves_a_ticket_out_of_triage_for_the_human_only`, `tickets::the_steward_accepts_only_under_a_policy_that_lets_it` (CLI); `ticket_follow::the_steward_accepts_a_ticket_under_auto_and_is_refused_under_human`, `the_steward_waits_for_a_veto_delay_and_a_coder_is_refused_under_auto` (server); `ticket/tests.rs` for the model | human and veto policies; author, coder, reviewer, fixer refused with exit 3 | pass |
| A rule that selected notes of type `DEF` selects tickets of type `DEF` with the same action | Already shown by MIS-0240 (`rule/tests.rs`, `tests/cli/rules.rs`: `a_rule_selects_the_open_tickets_of_its_type_by_the_word_open`, `a_critical_defect_writes_one_incident_in_triage_that_links_it`). Nothing changed in the rules here; the whole `rules` CLI suite still passes. | | pass |
| A ticket with a GitHub issue closes the issue through the fake when it becomes done | `ticket_follow::a_ticket_with_a_github_issue_closes_the_issue_when_it_is_done_and_once` | not closed while planned, closed once when done, not again | pass |
| The repository checks pass and the code rules hold | see Commands | | fmt and clippy clean on the three crates; CI runs the rest |
| The report maps each line | this table | | |

## Commands on the final commit

| Command | Result |
| --- | --- |
| `cargo fmt` | clean |
| `cargo clippy -p minifactory-model -p minifactory-server -p minifactory-cli --all-targets -- -D warnings` | clean |
| `cargo test -p minifactory-model` | 869 passed |
| `cargo test -p minifactory-server` | 167 passed, 11 failed: all the `warehouse::*`, `http::a_query_*` and `checks::a_run_with_four_jobs_*` tests, which run the `duckdb` binary that is not installed here; they fail the same on `origin/main` |
| `cargo test -p minifactory-cli` | 673 lib, 563 `cli`, 10 new ticket tests among them, all pass; failing: `events::*` (3, `duckdb`) and `debrief::each_ends_with_the_debrief_in_its_five_fields` (`.claude/skills/run-bench/SKILL.md` has no Debrief section), failing on `origin/main` too |

## Tests run against the code before the change

Not required by the mission. The new tests do not compile on the code before the change (`Mission.closes`, `CodeBackend::close_issue` and `issues_flow` do not exist there).

## Commits that changed tests

- `ticket/tests.rs`: the `AGENTS` list of the two gate tests is replaced by `REFUSED`, the same list without the steward. Setup only: the assertions are the same, and the steward's new pass is asserted by three new tests. `AGENTS` had no other user and was removed.
- `tests/server/tickets.rs::leaving_triage_and_wont_do_are_the_humans`: the loop skips the steward, whose pass depends on the policy and is tested in `ticket_follow.rs`. No assertion weakened for the other roles.
- `tests/cli/help.rs`: `ticket` joins the Work list. `src/instructions.rs`: the template test looks for `ticket new bug|debt|risk` where it looked for `note write defect|debt|risk`, with the same option checks.
- `tests/server/merge.rs`, `checks.rs`, `research_changes.rs`: the fakes of `CodeBackend` gain `close_issue`.

## Tests removed

None.

## Dependencies

None.

## Decisions where the mission left room

- **`note write` keeps writing tickets.** `ticket new <type>` is the command the instructions give, and it calls the same code. Removing the six ticket types from `note write` would break about 150 test lines that use them and gains nothing the instructions do not already say. If wrong: one follow-up removes them.
- **The steward and the policy pass the gate in the model, the policy is read by the server.** The model has no Settings, so `Ticket::apply` and `refused_for` allow `Role::Steward` and `Role::Policy` and the writer refuses them unless `decide` says `Passes` or `Due`. The `by` of the event must equal the writer. If wrong: an agent token could pass the gate only if the policy is `auto`, which is what the human set.
- **The follow is written by the writer, not by an orchestrator.** DEC-0110 retired the orchestrator, so `State::followed` runs in the same transaction as the mission's write. A ticket never lags its mission and the sync receives both under one `syncId`.
- **The follow time is the later of the server's clock and the ticket's `written_at`**, so a client whose clock is ahead cannot make the model refuse a mission's write.
- **A mission may close a ticket in triage.** The ticket stays in triage and starts following when it is accepted: `followed` also runs when a ticket enters the backlog.
- **A done ticket's issue is closed by `issues_flow::watch`**, which runs on each announced write and remembers what it closed while the server runs. After a restart it closes each done issue once more, which GitHub accepts.

- **The steward role is a claim, as every agent role is.** A runner token can write an event naming `Steward`, so under policy `auto` or `veto` any agent session can pass the triage gate; the CLI checks the role from the environment, the server cannot. This matches the existing role model, and the human chooses `auto`. If wrong: bind the steward role to a token kind in `gate()`.
- **`veto` counts from the ticket's `written_at`,** which the client sets. A backdated ticket passes at once under `veto`. If wrong: use the server's creation time.

## Assumptions that turned out false

- The mission text speaks of the orchestrator moving the ticket and of `closes` in git refs. The orchestrator is retired (DEC-0110) and the store is the server (DEC-0109), so both live in the server's writer, as the "Since DEC-0109" section says.
- MIS-0127's interface does not exist as a mission any more: the GitHub interface is `CodeBackend` in `crates/minifactory-server/src/code.rs`.

## Not done, and why

- **Touches widened**, as Ely allowed: `crates/minifactory-model/src/stored.rs`, `crates/minifactory-cli/src/plan.rs`, `main.rs`, `lib.rs`, `help.rs` and `instructions.rs` were added to the mission's touches in `mission.md`. `lib.rs` is listed and was not needed.
- **The sweep does not accept tickets by itself** under policy `auto` or `veto`: a steward or a policy writer has to write the event. The server's tick (`sweep.rs`, MIS-0251) is the place, and it is outside the touches. A follow-up slice would add `Due::AcceptTicket`.
- **The role instructions version** (`instructions/VERSION` and `CHANGELOG.md`) is not bumped: those files are outside the touches. The texts of the coder, fixer, reviewer and steward changed.
- **The view** draws no ticket acts: MIS-0185.
- **`getting-started.md`** is MIS-0262's.

## Notebook candidates

- `crates/minifactory-server/src/issues_flow.rs`: an issue whose ticket went back from done cannot happen, but an issue closed by hand while its ticket is open is never reopened, as the mission accepts.
