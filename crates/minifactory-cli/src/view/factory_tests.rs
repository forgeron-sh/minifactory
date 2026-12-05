//! MIS-0182 milestone 1: the Settings page, as rows and played with keys on a store whose
//! server holds the factory's Settings.

use crossterm::event::KeyCode;
use minifactory_model::{AgentRole, Gate, Policy, Setting, Settings};

use super::act::Act;
use super::act_tests::{Seen, k, typed};
use super::app::{App, Flow};
use super::factory::{Block, Enter, rows};
use super::look::Look;
use super::model::read;
use super::pages::Page;
use super::screen_tests::key;
use super::tests::{Fixture, keys_to};
use crate::actor::Actor;
use crate::session::Raised;

fn row_of(rows: &[super::factory::Row], label: &str) -> usize {
    rows.iter()
        .position(|row| row.label == label)
        .unwrap_or_else(|| panic!("no row {label}"))
}

#[test]
fn the_page_has_the_three_blocks_in_order() {
    let all = rows(&Settings::default());
    let mut blocks: Vec<Block> = all.iter().map(|row| row.block).collect();
    blocks.dedup();
    assert_eq!(blocks, [Block::Agents, Block::Flow, Block::Gates]);
    assert_eq!(
        all.iter().filter(|row| row.block == Block::Agents).count(),
        AgentRole::ALL.len()
    );
    assert_eq!(
        all.iter().filter(|row| row.block == Block::Gates).count(),
        Gate::ALL.len()
    );
}

#[test]
fn a_gate_row_gives_the_next_policy_and_a_fixed_one_is_marked() {
    let all = rows(&Settings::default());
    let triage = &all[row_of(&all, "triage-ticket")];
    assert_eq!(triage.value, "human");
    assert_eq!(
        triage.enter,
        Enter::Set(Setting::Gate(
            Gate::TriageTicket,
            Policy::Veto { delay: 86_400 }
        ))
    );
    let accept = &all[row_of(&all, "accept-decision")];
    assert!(accept.value.contains("fixed"));
    assert_eq!(accept.enter, Enter::Fixed(Gate::AcceptDecision));
}

fn app_on_settings(f: &Fixture) -> App {
    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    for event in typed(&keys_to(Page::Settings)) {
        app.press(event);
    }
    assert_eq!(app.page, Page::Settings);
    app
}

/// Presses Enter and, as the loop does, carries the act it asks for.
fn enter_and_carry(f: &Fixture, app: &mut App) -> Option<String> {
    let Flow::Carry(act) = app.press(key(KeyCode::Enter)) else {
        return None;
    };
    let mut world = Seen {
        f,
        actor: Actor::Human,
        raised: Raised::default(),
        after_carry: Raised::default(),
    };
    super::World::carry(&mut world, &act).expect("carried");
    app.refresh(read(&f.store, f.now).expect("reads"));
    Some(act.command())
}

fn stored(f: &Fixture) -> Settings {
    f.store
        .client()
        .expect("client")
        .settings()
        .expect("settings")
        .settings
}

fn select(app: &mut App, label: &str, settings: &Settings) {
    let at = row_of(&rows(settings), label);
    for _ in 0..at {
        app.press(k('j'));
    }
}

#[test]
fn enter_on_a_gate_cycles_human_veto_auto_human_in_the_store() {
    let f = Fixture::empty();
    let mut app = app_on_settings(&f);
    select(&mut app, "triage-ticket", &Settings::default());
    let mut seen = Vec::new();
    for _ in 0..3 {
        assert!(enter_and_carry(&f, &mut app).is_some());
        seen.push(stored(&f).policy(Gate::TriageTicket));
    }
    assert_eq!(
        seen,
        [Policy::Veto { delay: 86_400 }, Policy::Auto, Policy::Human]
    );
}

#[test]
fn enter_on_a_role_gives_the_next_model_in_the_store() {
    let f = Fixture::empty();
    let mut app = app_on_settings(&f);
    let first = AgentRole::ALL[0];
    assert!(enter_and_carry(&f, &mut app).is_some());
    let one = stored(&f).agent(first).model.expect("a model");
    assert!(enter_and_carry(&f, &mut app).is_some());
    let two = stored(&f).agent(first).model.expect("a model");
    assert_ne!(one, two);
}

#[test]
fn enter_on_a_fixed_gate_changes_nothing_and_says_so() {
    let f = Fixture::empty();
    let mut app = app_on_settings(&f);
    select(&mut app, "accept-decision", &Settings::default());
    assert_eq!(app.press(key(KeyCode::Enter)), Flow::Continue);
    assert!(
        app.result
            .as_deref()
            .is_some_and(|line| line.contains("fixed"))
    );
    assert_eq!(stored(&f), Settings::default());
}

#[test]
fn the_act_names_what_it_did() {
    let act = Act::ChangeSetting {
        setting: Setting::Gate(Gate::TriageTicket, Policy::Auto),
    };
    assert!(act.command().contains("triage-ticket"));
}
