# MIS-0183 report

The model, the protocol and the server now hold tickets: a `Ticket` entity (`TKT-NNNN`) with the six types of DEC-0065, each with the properties of DEC-0046, a `priority`, a `source`, and the status line `triage`, `backlog`, `shaping`, `planned`, `in progress`, `done`, `won't do`.

A ticket the human writes starts in the backlog; one written by an agent, a user or from an issue starts in triage. Leaving triage and `won't do` (with a reason, from triage or backlog) are the human's alone. `planned`, `in progress` and `done` are the event `Followed`, which `Stored::refused_for` refuses to every role, the human included, so nothing sets them by hand. The model gives the rule by which a mission moves them: `TicketStatus::following(states)` (done once a closing mission is done, in progress while one runs, is under review, is in problem or held, planned while one is a draft or ready, backlog when none is left) and `Ticket::follow`, which proposes the event only where the status changes and only for a ticket that follows missions (not triage, shaping, done or won't do).

Decisions of the slice:

- The identifier is provisionally `TKT` with one counter, because `DEF`, `DBT`, `RSK` and `ALR` still name the notes the CLI uses. The follow-up that removes those notes gives each type its prefix.
- The steward may not leave triage yet: that waits for the gate policy of MIS-0180.
- No writer appends `Followed` yet: it needs the `closes` field of a mission, which is MIS-0184.
- The source of an agent must be the author's role and session, the source `human` needs the human as author, and a GitHub issue number starts at 1. An incident needs a link to an entity (as the alert did).

Two readings to confirm: a mission in `review`, `problem` or `held` keeps its ticket `in progress` (DEC-0065 says only "while it runs"), and only a ticket the human writes with the source `human` starts in the backlog, so a human who files a user's request or an issue starts it in triage. The mission's touches were widened by this slice's author, as the coordinator asked for the refresh, to list the arms listed below.

Dropped by DEC-0109: the migration of existing notes. Deferred, by the coordinator's order: removing `Defect`, `Debt`, `Risk` and `Alert` from the notes and every CLI command, after MIS-0147 PR 2. After this slice the note family is unchanged.

Outside the first touches, kept to the strict minimum so everything compiles, and now listed in the mission's touches: one-line match arms and a `Shown` impl in `minifactory-cli`, `minifactory-store` and `minifactory-events`, the event schema, and the counts in the tests of the debt and the defect that list every kind.

## Checklist

- No role sets `planned`, `in progress` or `done` by hand, one test per type: model `ticket::tests::no_role_sets_planned_in_progress_or_done_by_hand_for_any_type`, and on the server `a_bug_is_never_moved_by_hand`, `an_incident_is_never_moved_by_hand`, `a_risk_is_never_moved_by_hand`, `a_debt_is_never_moved_by_hand`, `a_task_is_never_moved_by_hand`, `a_request_is_never_moved_by_hand`. All pass.
- The server judges the rest: `any_role_writes_a_ticket_and_it_starts_where_its_author_puts_it`, `leaving_triage_and_wont_do_are_the_humans`, `the_writer_numbers_tickets_and_reads_them_back`.
- The derivation: `the_status_follows_the_states_of_the_closing_missions`, `follow_proposes_the_event_only_where_the_status_changes`, `the_closing_mission_moves_a_ticket_along_the_line`.
- The `git grep` line is deferred (see above).
- Run locally: `minifactory-model` (797 tests), `minifactory-store` (441), `minifactory-protocol`, and the server's tests, where only the three `warehouse` tests fail, because the `duckdb` binary is missing here, with or without this change. Clippy and the CLI tests are left to CI.
