//! MIS-0182 milestone 1: the Settings page, as rows and played with keys on a store whose
//! server holds the factory's Settings.

use crossterm::event::KeyCode;
use minifactory_model::{AgentRole, Gate, ModelName, Policy, Setting, Settings};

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
    let all = rows(&Settings::default(), &[]);
    let mut blocks: Vec<Block> = all.iter().map(|row| row.block).collect();
    blocks.dedup();
    assert_eq!(blocks, [Block::Agents, Block::Flow, Block::Gates]);
    // Without a runner there is no Machines block.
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
    let all = rows(&Settings::default(), &[]);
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
    let at = row_of(&rows(settings, &[]), label);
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

// MIS-0170 milestone 1: the machines a runner offered are listed with their busy slots.

#[test]
fn the_settings_page_lists_the_pools_runners_offered_with_their_busy_slots() {
    use minifactory_model::schedule::{Account, Billing, Isolation, Offer, Pool};
    use minifactory_protocol::{Claim, TokenKind};

    let f = Fixture::empty();
    let token = f.served.token(TokenKind::Runner, "demo");
    let runner = f.served.client("demo", &token);
    let offer = Offer {
        agent_tools: vec!["claude".to_owned()],
        models: Vec::new(),
        builds: true,
        pools: vec![Pool {
            name: "main".to_owned(),
            agent: "claude".to_owned(),
            account: Account {
                name: "max".to_owned(),
                billing: Billing::Subscription,
                slots: Some(2),
            },
            models: vec![ModelName::try_from("opus".to_owned()).expect("a model")],
            isolation: Isolation::Worktree,
            tags: Vec::new(),
            builds: true,
        }],
    };
    let claimed = runner
        .claim(&Claim {
            offer,
            host: "laptop".to_owned(),
        })
        .expect("a claim");
    assert!(claimed.is_none(), "no job waits");
    let app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    let rows = app.factory_rows();
    let machines: Vec<&super::factory::Row> = rows
        .iter()
        .filter(|row| row.block == Block::Machines)
        .collect();
    assert_eq!(machines.len(), 1, "{rows:?}");
    assert_eq!(machines[0].label, "main");
    assert_eq!(machines[0].value, "claude max, 0 busy, opus");
}
