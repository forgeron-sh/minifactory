//! MIS-0197 milestone 1: the Decision and Delta tabs, the kind and size of a decision on its
//! row and in the Inbox, and the Product page, drawn on ratatui's test backend.

use minifactory_model::decision::{DecisionKind, Size, Template};
use minifactory_model::knowledge::Draft;
use minifactory_model::product::{Content, EntryId, Feature, FeatureStatus, Identity, Term};
use minifactory_model::{Authorizes, Decision, DecisionId, DeliveryId, Role};
use minifactory_store::Record;

use super::act::Act;
use super::act_tests::typed;
use super::app::App;
use super::ledger::decisions;
use super::look::Look;
use super::model::read;
use super::pages::{Page, inbox};
use super::screen_tests::{key, screen_of};
use super::shell_tests::render;
use super::tests::{Fixture, keys_to, seeded};
use super::ticket_tests::opened;
use crate::actor::Actor;
use crossterm::event::KeyCode;

fn human() -> Role {
    crate::drive::role_of(Actor::Human)
}

fn template(kind: DecisionKind, size: Size) -> Template {
    Template {
        kind,
        decided: "Show the delta".to_owned(),
        gain: "Reviewers see what changes".to_owned(),
        risk: "A long delta is hard to read".to_owned(),
        size,
        size_means: "1 mission".to_owned(),
        review_if: "Nobody opens the Delta tab".to_owned(),
        from: "the human".to_owned(),
    }
}

fn feature(number: u32, name: &str) -> Feature {
    Feature {
        id: EntryId::Feature(number),
        name: name.to_owned(),
        outcome: "It works".to_owned(),
        behaviours: Vec::new(),
        out_of_scope: Vec::new(),
        terms: Vec::new(),
        decisions: Vec::new(),
        checks: Vec::new(),
        status: FeatureStatus::Proposed,
    }
}

fn term(number: u32, name: &str) -> Term {
    Term {
        id: EntryId::Term(number),
        name: name.to_owned(),
        meaning: "A word of the product".to_owned(),
        not_meaning: String::new(),
    }
}

fn identity() -> Identity {
    Identity {
        vision: "Agents build software".to_owned(),
        audience: "Small teams".to_owned(),
        problem: "Nobody knows what the product is".to_owned(),
        principles: Vec::new(),
        non_goals: Vec::new(),
    }
}

/// A proposed decision with the template and the drafts that add a feature, a term and the
/// identity.
fn proposing(f: &Fixture, title: &str, kind: DecisionKind, size: Size) -> DecisionId {
    let id = f.store.allocate::<DecisionId>(human()).expect("id");
    let mut decision = Decision::new(id, title).with_body("The reasoning of the decision.");
    decision.template = Some(template(kind, size));
    decision.delta = vec![
        Draft::Add {
            content: Content::Feature(feature(1, "Delta tab")),
            citations: Vec::new(),
        },
        Draft::Add {
            content: Content::Term(term(1, "Delta")),
            citations: Vec::new(),
        },
        Draft::Add {
            content: Content::Identity(identity()),
            citations: Vec::new(),
        },
    ];
    f.store
        .append::<Decision>(id, None, &Record::Created(decision), human())
        .expect("decision");
    id
}

fn app_of(f: &Fixture) -> App {
    App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still())
}

fn screen(app: &App) -> String {
    screen_of(&render(app, 170, 40, false))
}

#[test]
fn a_decision_row_names_its_kind_its_size_and_what_it_authorizes() {
    let f = seeded();
    let id = proposing(&f, "Show deltas", DecisionKind::Architecture, Size::M);
    let plain = f.store.allocate::<DecisionId>(human()).expect("id");
    let mut planned =
        Decision::new(plain, "Plan it").authorizing(Authorizes::Delivery(DeliveryId::new(1)));
    planned.template = Some(template(DecisionKind::Process, Size::Xs));
    f.store
        .append::<Decision>(plain, None, &Record::Created(planned), human())
        .expect("decision");
    let snapshot = read(&f.store, f.now).expect("reads");
    let rows = decisions(&snapshot);
    let row = rows
        .iter()
        .find(|row| row.id == id.to_string())
        .expect("row");
    assert_eq!((row.kind, row.size), (Some("architecture"), Some("M")));
    assert_eq!(row.authorizes, "");
    let row = rows
        .iter()
        .find(|row| row.id == plain.to_string())
        .expect("row");
    assert_eq!(row.authorizes, "DLV-0001");
    let mut app = app_of(&f);
    app.press(super::screen_tests::key(KeyCode::Esc));
    for event in super::tests::shell_keys("8") {
        app.press(event);
    }
    let shown = screen(&app);
    let line = shown
        .lines()
        .find(|line| line.contains("Show deltas"))
        .expect("row");
    assert!(
        line.contains("architecture") && line.contains(" M"),
        "{shown}"
    );
    let line = shown
        .lines()
        .find(|line| line.contains("Plan it"))
        .expect("row");
    assert!(line.contains("DLV-0001"), "{shown}");
}

#[test]
fn a_decision_opens_on_decision_and_delta_with_the_template_before_the_prose() {
    let f = seeded();
    let id = proposing(&f, "Show deltas", DecisionKind::Product, Size::L);
    let mut app = opened(&f, '8', &id.to_string());
    let ticket = app.tickets.last().expect("a ticket");
    assert_eq!(ticket.tabs(), ["Decision", "Delta"]);
    assert_eq!(ticket.tab_name(), "Decision");
    let shown = screen(&app);
    let at = |text: &str| {
        shown
            .find(text)
            .unwrap_or_else(|| panic!("{text}:\n{shown}"))
    };
    let order = [
        at("Reviewers see what changes"),
        at("A long delta is hard to read"),
        at("Nobody opens the Delta tab"),
        at("The reasoning of the decision."),
    ];
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{shown}");
    assert!(
        shown.contains("L") && shown.contains("1 mission"),
        "{shown}"
    );
    app.press(key(KeyCode::Tab));
    let shown = screen(&app);
    assert!(
        app.tickets
            .last()
            .is_some_and(|ticket| ticket.tab_name() == "Delta")
    );
    // The drafts are grouped by the page they land on, each with its mark.
    let at = |text: &str| {
        shown
            .find(text)
            .unwrap_or_else(|| panic!("{text}:\n{shown}"))
    };
    assert!(
        at("Identity") < at("Glossary") && at("Glossary") < at("Features"),
        "{shown}"
    );
    assert!(shown.contains("+ FEAT-0001 Delta tab"), "{shown}");
    assert!(shown.contains("+ TRM-0001 Delta"), "{shown}");
}

#[test]
fn a_decision_without_a_template_keeps_its_text_and_an_empty_delta() {
    let f = seeded();
    let id = f.store.allocate::<DecisionId>(human()).expect("id");
    f.store
        .append::<Decision>(
            id,
            None,
            &Record::Created(Decision::new(id, "Plain").with_body("Just text.")),
            human(),
        )
        .expect("decision");
    let mut app = opened(&f, '8', &id.to_string());
    assert!(screen(&app).contains("Just text."));
    app.press(key(KeyCode::Tab));
    assert!(screen(&app).contains("No delta."));
}

#[test]
fn a_proposed_decision_in_the_inbox_says_its_kind_and_size() {
    let f = seeded();
    let id = proposing(&f, "Show deltas", DecisionKind::Process, Size::S);
    let snapshot = read(&f.store, f.now).expect("reads");
    let rows = inbox(&snapshot, f.now);
    let row = rows
        .iter()
        .find(|row| row.id == id.to_string())
        .expect("row");
    assert_eq!(row.short, "proposed process S");
}

#[test]
fn the_product_page_opens_on_features_and_tab_steps_through_the_three_sections() {
    let f = seeded();
    let id = proposing(&f, "Show deltas", DecisionKind::Product, Size::M);
    Act::Accept { id: id.to_string() }
        .run(&f.store, Actor::Human)
        .expect("accepted");
    let mut app = app_of(&f);
    for event in typed(&keys_to(Page::Product)) {
        app.press(event);
    }
    assert_eq!(app.page, Page::Product);
    let shown = screen(&app);
    assert!(
        shown.contains(" Features 1 ")
            && shown.contains(" Glossary 1 ")
            && shown.contains(" Identity "),
        "{shown}"
    );
    assert!(
        shown.contains("FEAT-0001") && shown.contains("Delta tab") && shown.contains("proposed"),
        "{shown}"
    );
    assert!(!shown.contains("TRM-0001"), "{shown}");
    app.press(key(KeyCode::Tab));
    let shown = screen(&app);
    assert!(
        shown.contains("TRM-0001") && !shown.contains("FEAT-0001"),
        "{shown}"
    );
    app.press(key(KeyCode::Tab));
    let shown = screen(&app);
    assert!(
        shown.contains("Agents build software") && shown.contains("Small teams"),
        "{shown}"
    );
}

#[test]
fn the_product_page_of_a_project_with_no_product_says_so() {
    let f = seeded();
    let mut app = app_of(&f);
    for event in typed(&keys_to(Page::Product)) {
        app.press(event);
    }
    assert!(screen(&app).contains("Nothing here yet."));
}
