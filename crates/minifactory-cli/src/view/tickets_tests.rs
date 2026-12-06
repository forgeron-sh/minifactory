//! MIS-0185: the Tickets pages, their boards and views, and the acts on a ticket, on a
//! server started in the test process.

use crossterm::event::KeyCode;
use minifactory_model::note::{Effort, NoteAuthor, NoteScope, Priority};
use minifactory_model::{Properties, Ticket, TicketId, TicketStatus, TicketType};
use minifactory_store::Record;

use super::act::{Record as ActRecord, acts_on};
use super::act_tests::{k, play, typed, with_y};
use super::model::{Snapshot, read};
use super::pages::{Line, Page, inbox, sidebar};
use super::screen_tests::key;
use super::shell_tests::{app_of, render};
use super::tests::Fixture;
use super::tickets::{Scope, TicketColumn, tickets};
use super::views::{ViewPage, defaults, filter_tickets};
use crate::actor::Actor;
use crate::drive::role_of;

/// A ticket of `ticket_type` written by a user of the product, so it starts in triage, or
/// by the human, so it starts in the backlog.
pub(super) fn ticket(f: &Fixture, ticket_type: TicketType, title: &str, user: bool) -> TicketId {
    use minifactory_model::note::{Actor as Who, Evidence, Level, Severity};
    let id = f
        .store
        .allocate_ticket(role_of(Actor::Human), ticket_type)
        .expect("id");
    let properties = match ticket_type {
        TicketType::Bug => Properties::Bug {
            severity: Severity::High,
            effort: Effort::S,
            evidence: Evidence::Reproduced,
            actor: Who::NormalUse,
        },
        TicketType::Incident => Properties::Incident {
            level: Level::Warning,
        },
        TicketType::Risk => Properties::Risk {
            severity: Severity::High,
            actor: Who::NormalUse,
        },
        TicketType::Debt => Properties::Debt { effort: Effort::S },
        TicketType::Task => Properties::Task { effort: Effort::S },
        TicketType::Request => Properties::Request,
    };
    write(f, id, title, user, properties)
}

fn write(f: &Fixture, id: TicketId, title: &str, user: bool, properties: Properties) -> TicketId {
    let role = role_of(Actor::Human);
    let links = if id.ticket_type() == TicketType::Incident {
        f.mission("Linked", 1);
        vec![minifactory_model::note::NoteLink::Entity(
            minifactory_model::EntityId::Mission(minifactory_model::MissionId::new(1)),
        )]
    } else {
        Vec::new()
    };
    let source = if user {
        minifactory_model::ticket::Source::User
    } else {
        minifactory_model::ticket::Source::Human
    };
    let ticket = Ticket::write(
        id,
        title,
        "",
        NoteScope::Project,
        NoteAuthor {
            role,
            session: None,
        },
        None,
        links,
        Priority::Medium,
        source,
        properties,
        f.now,
    )
    .expect("a ticket");
    f.store
        .append::<Ticket>(id, None, &Record::Created(ticket), role)
        .expect("written");
    id
}

fn snapshot(f: &Fixture) -> Snapshot {
    read(&f.store, f.now).expect("reads")
}

fn status_of(f: &Fixture, id: TicketId) -> TicketStatus {
    f.store
        .read::<Ticket>(id)
        .expect("reads")
        .expect("exists")
        .snapshot
        .status
}

#[test]
fn the_board_has_the_six_columns_of_dec_0081_and_won_t_do_is_off_it() {
    let f = Fixture::empty();
    ticket(&f, TicketType::Request, "From a user", true);
    ticket(&f, TicketType::Task, "Planned by hand", false);
    let columns = tickets(&snapshot(&f), Scope::All);
    assert_eq!(columns.len(), TicketColumn::ALL.len() + 1);
    let titles: Vec<&str> = TicketColumn::ALL
        .iter()
        .map(|column| column.title())
        .collect();
    assert_eq!(
        titles,
        [
            "Triage",
            "Backlog",
            "Shaping",
            "Planned",
            "In progress",
            "Done"
        ]
    );
    assert_eq!(columns.first().map(Vec::len), Some(1), "triage");
    assert_eq!(columns.get(1).map(Vec::len), Some(1), "backlog");
    assert_eq!(columns.last().map(Vec::len), Some(0), "off the board");
}

#[test]
fn tickets_has_the_seven_views_of_dec_0084_and_a_type_page_has_two() {
    let names = |page| {
        defaults(page)
            .into_iter()
            .map(|view| view.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(ViewPage::Tickets),
        [
            "Open", "Triage", "Backlog", "Active", "Bugs", "Requests", "Closed"
        ]
    );
    for page in [
        ViewPage::Bugs,
        ViewPage::Incidents,
        ViewPage::Risks,
        ViewPage::Debt,
        ViewPage::Tasks,
        ViewPage::Requests,
    ] {
        assert_eq!(names(page), ["Open", "Closed"], "{}", page.key());
    }
}

#[test]
fn the_bugs_view_keeps_defects_and_alerts_and_the_bugs_page_only_defects() {
    let f = Fixture::empty();
    ticket(&f, TicketType::Bug, "A defect", false);
    ticket(&f, TicketType::Incident, "An alert", false);
    ticket(&f, TicketType::Debt, "Some debt", false);
    let snapshot = snapshot(&f);
    let view = defaults(ViewPage::Tickets)
        .into_iter()
        .find(|view| view.name == "Bugs")
        .expect("the view");
    let kept: Vec<String> = filter_tickets(tickets(&snapshot, Scope::All), &view)
        .into_iter()
        .flatten()
        .map(|row| row.id)
        .collect();
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert!(
        kept.iter()
            .all(|id| id.starts_with("DEF") || id.starts_with("ALR"))
    );
    let page: Vec<String> = tickets(&snapshot, Scope::Type(TicketType::Bug))
        .into_iter()
        .flatten()
        .map(|row| row.id)
        .collect();
    assert_eq!(page.len(), 1);
    assert!(page.iter().all(|id| id.starts_with("DEF")));
}

#[test]
fn type_pages_show_under_tickets_only_while_tickets_or_one_of_them_is_open() {
    let f = Fixture::empty();
    let snapshot = snapshot(&f);
    let pages = |current| sidebar(&snapshot, current).pages();
    assert!(!pages(Page::Home).contains(&Page::Bugs));
    for open in [Page::Tickets, Page::Bugs, Page::Requests] {
        let shown = pages(open);
        for page in [
            Page::Bugs,
            Page::Incidents,
            Page::Risks,
            Page::Debt,
            Page::Tasks,
            Page::Requests,
        ] {
            assert!(shown.contains(&page), "{open:?} shows {page:?}");
        }
    }
    let lines = sidebar(&snapshot, Page::Tickets).lines;
    let at = |page| {
        lines
            .iter()
            .position(|line| matches!(line, Line::Entry(entry) if entry.page == page))
    };
    assert!(
        at(Page::Tickets) < at(Page::Bugs),
        "types come under Tickets"
    );
}

#[test]
fn key_4_draws_the_board_with_its_columns_and_its_tickets() {
    let f = Fixture::empty();
    ticket(&f, TicketType::Request, "Export to CSV", true);
    let mut app = app_of(&f);
    app.press(k('4'));
    assert_eq!(app.page, Page::Tickets);
    let screen = super::screen_tests::screen_of(&render(&app, 200, 40, false));
    for column in [
        "Triage",
        "Backlog",
        "Shaping",
        "Planned",
        "In progress",
        "Done",
    ] {
        assert!(screen.contains(column), "{column}\n{screen}");
    }
    assert!(screen.contains("Export to CSV"), "{screen}");
    assert!(screen.contains("REQ-0001"), "{screen}");
}

#[test]
fn a_triage_ticket_is_a_row_of_the_inbox() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    ticket(&f, TicketType::Task, "In the backlog", false);
    let rows = inbox(&snapshot(&f), f.now);
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, [id.to_string().as_str()]);
}

#[test]
fn the_act_table_binds_v_on_triage_l_on_backlog_and_x_on_both() {
    let keys = |state| {
        acts_on(ActRecord::Ticket, state)
            .map(|act| act.key)
            .collect::<Vec<_>>()
    };
    assert_eq!(keys("triage"), ['v', 'x']);
    assert_eq!(keys("backlog"), ['l', 'x']);
    assert!(keys("planned").is_empty());
    assert!(keys("done").is_empty());
}

#[test]
fn v_on_a_triage_ticket_accepts_it() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    play(&f, with_y(typed("4v")));
    assert_eq!(status_of(&f, id), TicketStatus::Backlog);
}

#[test]
fn v_does_nothing_on_a_backlog_ticket() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Task, "Already in", false);
    play(&f, with_y(vec![k('4'), key(KeyCode::Right), k('v')]));
    assert_eq!(status_of(&f, id), TicketStatus::Backlog);
}

#[test]
fn x_asks_a_reason_and_sets_wont_do() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    let mut keys = typed("4x");
    keys.extend(typed("out of scope"));
    keys.push(key(KeyCode::Enter));
    play(&f, with_y(keys));
    assert_eq!(status_of(&f, id), TicketStatus::WontDo);
    let ticket = f
        .store
        .read::<Ticket>(id)
        .expect("reads")
        .expect("exists")
        .snapshot;
    assert_eq!(
        ticket.dismissal.map(|dismissal| dismissal.reason),
        Some("out of scope".to_owned())
    );
}

#[test]
fn l_on_a_backlog_ticket_writes_a_draft_mission_that_closes_it() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Task, "Tidy the logs", false);
    play(&f, with_y(vec![k('4'), key(KeyCode::Right), k('l')]));
    let snapshot = snapshot(&f);
    let mission = snapshot
        .missions
        .values()
        .find(|mission| mission.mission.closes.contains(&id))
        .expect("a mission that closes the ticket");
    assert_eq!(mission.mission.title, "Tidy the logs");
    assert_eq!(mission.state, minifactory_model::MissionState::Draft);
}
