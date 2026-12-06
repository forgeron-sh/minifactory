//! MIS-0286: a ticket the triage agent recommended on is one row of the Inbox that says
//! what is recommended and by whom; `y` confirms it through the human's gate, `n` refuses
//! it, and its page shows the advice and when a `veto` policy passes it.

use minifactory_model::note::Priority;
use minifactory_model::{Advice, Policy, Role, Ticket, TicketEvent, TicketId, TicketStatus};
use minifactory_model::{TicketType, Timestamp};
use minifactory_store::Record;

use super::act::{Act, Record as ActRecord, acts_on};
use super::act_tests::{cat, goto, play, typed, with_y};
use super::model::Section;
use super::model::{Snapshot, read};
use super::pages::inbox;
use super::tests::Fixture;
use super::tickets_tests::ticket;
use crate::actor::Actor;

pub(super) fn recommend(f: &Fixture, id: TicketId, advice: Advice) {
    let head = f
        .store
        .read::<Ticket>(id)
        .expect("reads")
        .expect("exists")
        .head;
    f.store
        .append::<Ticket>(
            id,
            Some(head),
            &Record::Event(TicketEvent::Recommended {
                by: Role::Triage,
                at: f.now,
                advice,
            }),
            Role::Triage,
        )
        .expect("recommended");
}

fn accept_high() -> Advice {
    Advice::Accept {
        priority: Priority::High,
    }
}

fn read_ticket(f: &Fixture, id: TicketId) -> minifactory_model::Ticket {
    f.store
        .read::<Ticket>(id)
        .expect("reads")
        .expect("exists")
        .snapshot
}

fn snapshot(f: &Fixture) -> Snapshot {
    read(&f.store, f.now).expect("reads")
}

#[test]
fn the_row_of_a_recommended_ticket_says_what_is_recommended_and_by_whom() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    let plain = inbox(&snapshot(&f), f.now);
    assert!(!plain[0].short.contains("recommend"), "{}", plain[0].short);

    recommend(&f, id, accept_high());
    let rows = inbox(&snapshot(&f), f.now);
    assert_eq!(rows.len(), 1, "one row, not two");
    let row = &rows[0];
    assert_eq!(row.id, id.to_string());
    for text in ["recommended", "accept", "high", "triage"] {
        assert!(row.short.contains(text), "{text} in {}", row.short);
    }
}

#[test]
fn the_act_table_binds_y_and_n_on_a_recommended_ticket_only() {
    let keys = |state| {
        acts_on(ActRecord::Ticket, state)
            .map(|act| act.key)
            .collect::<Vec<_>>()
    };
    assert_eq!(keys("recommended"), ['v', 'y', 'n', 'x']);
    assert_eq!(keys("triage"), ['v', 'x']);
}

#[test]
fn y_confirms_an_accept_through_the_humans_gate() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    recommend(&f, id, accept_high());
    play(&f, with_y(typed("2y")));
    assert_eq!(read_ticket(&f, id).status, TicketStatus::Backlog);
}

#[test]
fn y_confirms_a_wont_do_and_a_duplicate_as_the_advice_says() {
    let f = Fixture::empty();
    let one = ticket(&f, TicketType::Request, "Export to CSV", true);
    recommend(
        &f,
        one,
        Advice::WontDo {
            reason: "settled by DEC-0065".to_owned(),
        },
    );
    play(&f, with_y(typed("2y")));
    let done = read_ticket(&f, one);
    assert_eq!(done.status, TicketStatus::WontDo);
    assert_eq!(
        done.dismissal.map(|dismissal| dismissal.reason),
        Some("settled by DEC-0065".to_owned())
    );

    let first = ticket(&f, TicketType::Request, "Export to XLS", true);
    let second = ticket(&f, TicketType::Request, "Export sheets", true);
    recommend(&f, second, Advice::Duplicate { of: first });
    play(
        &f,
        with_y(cat(vec![
            goto(&f, Section::Waiting, &second.to_string()),
            typed("y"),
        ])),
    );
    let linked = read_ticket(&f, second);
    assert_eq!(linked.status, TicketStatus::WontDo);
    assert_eq!(linked.duplicate_of, Some(first));
}

#[test]
fn n_refuses_the_recommendation_and_the_ticket_stays_in_triage() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    recommend(&f, id, accept_high());
    play(&f, with_y(typed("2n")));
    let after = read_ticket(&f, id);
    assert_eq!(after.status, TicketStatus::Triage);
    assert!(after.recommendation.is_none());
    assert_eq!(after.refused, [accept_high()]);
    // The row is a plain triage row again, with no `y` or `n` to press.
    let rows = inbox(&snapshot(&f), f.now);
    assert!(!rows[0].short.contains("recommended"), "{}", rows[0].short);
}

#[test]
fn y_and_n_do_nothing_on_a_ticket_with_no_recommendation() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    play(&f, with_y(typed("2y")));
    play(&f, with_y(typed("2n")));
    let after = read_ticket(&f, id);
    assert_eq!(after.status, TicketStatus::Triage);
    assert!(after.refused.is_empty());
}

#[test]
fn y_confirms_only_the_recommendation_that_was_shown() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    recommend(&f, id, accept_high());
    let shown = Act::ConfirmRecommendation {
        id: id.to_string(),
        advice: accept_high(),
    };
    // The agent changed its mind after the row was drawn.
    recommend(
        &f,
        id,
        Advice::WontDo {
            reason: "out of scope".to_owned(),
        },
    );
    let outcome = shown.run(&f.store, Actor::Human);
    assert!(outcome.is_err(), "the changed advice was confirmed");
    assert_eq!(read_ticket(&f, id).status, TicketStatus::Triage);
}

#[test]
fn the_command_of_each_act_is_the_one_the_human_would_type() {
    let id = "REQ-0001".to_owned();
    let confirm = |advice| Act::ConfirmRecommendation {
        id: id.clone(),
        advice,
    };
    assert_eq!(
        confirm(accept_high()).command(),
        "minifactory ticket accept REQ-0001"
    );
    assert_eq!(
        confirm(Advice::WontDo {
            reason: "no".to_owned()
        })
        .command(),
        "minifactory ticket wontdo REQ-0001 \"no\""
    );
    assert_eq!(
        Act::RefuseRecommendation { id }.command(),
        "minifactory ticket refuse REQ-0001"
    );
}

#[test]
fn the_page_of_the_ticket_shows_the_advice_and_the_time_a_veto_passes_it() {
    use crate::ticket::recommendation_line;
    let at = Timestamp::from_unix_seconds(1_000_000);
    let recommendation = minifactory_model::Recommendation {
        advice: accept_high(),
        by: Role::Triage,
        at,
    };
    let human = recommendation_line(&recommendation, Policy::Human, at);
    assert!(
        human.contains("accept") && human.contains("high"),
        "{human}"
    );
    assert!(human.contains("you"), "waits for the human: {human}");
    let veto = recommendation_line(
        &recommendation,
        Policy::Veto { delay: 3_600 },
        Timestamp::from_unix_seconds(1_000_100),
    );
    assert!(veto.contains("1970-01-12T14:46:40Z"), "{veto}");
    let auto = recommendation_line(&recommendation, Policy::Auto, at);
    assert!(auto.contains("at once"), "{auto}");
}

#[test]
fn the_ticket_page_shows_the_recommendation_and_its_policy() {
    let f = Fixture::empty();
    let id = ticket(&f, TicketType::Request, "Export to CSV", true);
    let snap = snapshot(&f);
    assert!(!super::model::detail(&snap, &id.to_string()).contains("recommended"));
    recommend(&f, id, accept_high());
    let snap = snapshot(&f);
    let text = super::model::detail(&snap, &id.to_string());
    let line = text
        .lines()
        .find(|line| line.starts_with("recommended"))
        .unwrap_or_else(|| panic!("no recommended line in {text}"));
    for word in ["accept", "high", "triage", "waits for you"] {
        assert!(line.contains(word), "{word} in {line}");
    }
}
