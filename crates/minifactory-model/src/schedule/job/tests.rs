use crate::catalog::Catalog;
use crate::settings::{AgentRole, Effort, Setting, SettingsEvent};
use crate::{
    Difficulty, HumanForm, Mission, MissionId, MissionSnapshot, MissionState, Role, Settings,
    Timestamp,
};

use std::collections::BTreeSet;

use super::*;

fn snapshot(state: MissionState, round: u8) -> MissionSnapshot {
    let mut mission = Mission::new(MissionId::new(7), "Queued");
    mission.difficulty = Some(Difficulty::High);
    MissionSnapshot {
        mission,
        state,
        round,
        held: None,
        round_fixes: Vec::new(),
        merge_rounds: 0,
        merge_fix: None,
        change_open: false,
        route: None,
    }
}

fn model(name: &str) -> ModelName {
    ModelName::try_from(name.to_owned()).unwrap()
}

fn settings(changes: Vec<Setting>) -> Settings {
    changes
        .into_iter()
        .fold(Settings::default(), |settings, setting| {
            settings
                .apply(&SettingsEvent::Changed {
                    by: Role::Human(HumanForm::Terminal),
                    at: Timestamp::from_unix_seconds(0),
                    setting,
                })
                .unwrap()
        })
}

#[test]
fn a_ready_mission_calls_for_a_coder_job_with_the_models_of_settings() {
    let settings = settings(vec![
        Setting::Model(AgentRole::Coder, model("sonnet")),
        Setting::Effort(AgentRole::Coder, Effort::High),
    ]);
    let needs = job_for(&snapshot(MissionState::Ready, 0), &settings).unwrap();
    assert_eq!(needs.role, Role::Coder);
    assert_eq!(needs.model, Some(model("sonnet")));
    assert_eq!(needs.effort, Some(Effort::High));
    assert!(needs.builds);
}

#[test]
fn the_missions_own_model_is_the_fallback_when_settings_names_none() {
    let mut ready = snapshot(MissionState::Ready, 0);
    ready.mission.model = Some(model("haiku"));
    let needs = job_for(&ready, &Settings::default()).unwrap();
    assert_eq!(needs.model, Some(model("haiku")));
    let named = settings(vec![Setting::Model(AgentRole::Coder, model("sonnet"))]);
    assert_eq!(
        job_for(&ready, &named).unwrap().model,
        Some(model("sonnet"))
    );
}

#[test]
fn a_turn_nobody_runs_calls_for_no_job() {
    for state in [
        MissionState::Draft,
        MissionState::Checks,
        MissionState::Human,
        MissionState::Done,
        MissionState::Abandoned,
    ] {
        assert_eq!(
            job_for(&snapshot(state, 0), &Settings::default()),
            None,
            "{state:?}"
        );
    }
}

#[test]
fn the_fixer_goes_before_the_reviewer_before_the_coder() {
    let of = |state, round| job_for(&snapshot(state, round), &Settings::default()).unwrap();
    let fixer = of(MissionState::Running, 1);
    let reviewer = of(MissionState::Review, 0);
    let coder = of(MissionState::Ready, 0);
    assert_eq!(fixer.role, Role::Fixer);
    assert!(fixer.priority > reviewer.priority && reviewer.priority > coder.priority);
    assert!(!reviewer.builds);
}

#[test]
fn an_offer_meets_the_tool_the_model_and_the_build_need() {
    let needs = Needs {
        role: Role::Coder,
        model: Some(model("sonnet")),
        effort: None,
        agent_tool: "claude".to_owned(),
        builds: true,
        priority: 2,
        ..plain()
    };
    let offer = Offer {
        agent_tools: vec!["claude".to_owned()],
        models: vec![model("sonnet")],
        builds: true,
        pools: Vec::new(),
    };
    assert!(offer.meets(&needs));
    assert!(
        !Offer {
            agent_tools: vec!["codex".to_owned()],
            ..offer.clone()
        }
        .meets(&needs)
    );
    assert!(
        !Offer {
            models: vec![model("haiku")],
            ..offer.clone()
        }
        .meets(&needs)
    );
    assert!(
        !Offer {
            builds: false,
            ..offer.clone()
        }
        .meets(&needs)
    );
    // A job that names no model takes any, and one that builds nothing takes a runner
    // that cannot build.
    let open = Needs {
        model: None,
        builds: false,
        ..needs
    };
    assert!(
        Offer {
            agent_tools: vec!["claude".to_owned()],
            ..Offer::default()
        }
        .meets(&open)
    );
}

#[test]
fn the_budget_period_is_the_utc_month() {
    // 2026-12-05 12:00:00 UTC, and the first second of December.
    let december = 1_796_083_200;
    assert_eq!(month_start(december + 4 * 86_400 + 43_200), december);
    assert_eq!(month_start(december), december);
    assert_eq!(budget_micros(250), 2_500_000);
}

fn plain() -> Needs {
    Needs {
        role: Role::Coder,
        model: None,
        effort: None,
        agent_tool: "claude".to_owned(),
        builds: false,
        priority: 2,
        fallback: Vec::new(),
        isolation: None,
        billing: None,
        tags: Vec::new(),
    }
}

fn pool(name: &str, account: &str, billing: Billing, slots: Option<u32>) -> Pool {
    Pool {
        name: name.to_owned(),
        agent: "claude".to_owned(),
        account: Account {
            name: account.to_owned(),
            billing,
            slots,
        },
        models: vec![model("opus"), model("sonnet")],
        isolation: Isolation::Worktree,
        tags: Vec::new(),
        builds: true,
    }
}

fn offering(pools: Vec<Pool>) -> Offer {
    Offer {
        pools,
        ..Offer::default()
    }
}

fn catalog() -> Catalog {
    Catalog::bundled().unwrap()
}

fn nothing_used(_: &str) -> u32 {
    0
}

#[test]
fn a_pool_meets_a_model_by_id_alias_or_class_and_each_other_need() {
    let catalog = catalog();
    let mut gpu = pool("p", "max", Billing::Subscription, None);
    gpu.tags = vec!["gpu".to_owned()];
    let wants = |change: fn(&mut Needs)| {
        let mut needs = plain();
        change(&mut needs);
        gpu.meets(&needs, &catalog)
    };
    assert_eq!(wants(|_| {}), Some(0));
    assert_eq!(wants(|n| n.model = Some(model("large"))), Some(0));
    assert_eq!(
        wants(|n| n.model = Some(model("claude-sonnet-5-5"))),
        Some(0)
    );
    assert_eq!(wants(|n| n.model = Some(model("small"))), None);
    assert_eq!(wants(|n| n.billing = Some(Billing::Subscription)), Some(0));
    assert_eq!(wants(|n| n.billing = Some(Billing::Metered)), None);
    assert_eq!(wants(|n| n.isolation = Some(Isolation::Container)), None);
    assert_eq!(wants(|n| n.tags = vec!["gpu".to_owned()]), Some(0));
    assert_eq!(
        wants(|n| n.tags = vec!["gpu".to_owned(), "arm64".to_owned()]),
        None
    );
    assert_eq!(wants(|n| n.agent_tool = "codex".to_owned()), None);
}

#[test]
fn a_model_the_catalog_does_not_know_is_met_by_its_exact_name_only() {
    let catalog = catalog();
    let mut offered = pool("p", "max", Billing::Subscription, None);
    offered.models = vec![model("brand-new")];
    let mut needs = plain();
    needs.model = Some(model("brand-new"));
    assert_eq!(offered.meets(&needs, &catalog), Some(0));
    needs.model = Some(model("opus"));
    assert_eq!(offered.meets(&needs, &catalog), None);
}

#[test]
fn the_fallback_is_tried_in_order_and_the_first_model_ranks_first() {
    let catalog = catalog();
    let mut needs = plain();
    needs.model = Some(model("haiku"));
    needs.fallback = vec![model("fable"), model("sonnet")];
    let offered = pool("p", "max", Billing::Subscription, None);
    assert_eq!(offered.meets(&needs, &catalog), Some(2));
    needs.model = Some(model("opus"));
    assert_eq!(offered.meets(&needs, &catalog), Some(0));
}

#[test]
fn the_pool_whose_account_has_the_most_free_slots_is_chosen() {
    let catalog = catalog();
    let offer = offering(vec![
        pool("a", "small", Billing::Subscription, Some(2)),
        pool("b", "big", Billing::Subscription, Some(4)),
    ]);
    let used = |account: &str| u32::from(account == "big");
    let Some(Pick::Pool(chosen)) = offer.pick(&plain(), &catalog, used) else {
        panic!("a pool should be chosen");
    };
    assert_eq!(chosen.name, "b");
    // An account with no free slot is never chosen, and none without a limit is full.
    let full = |account: &str| if account == "big" { 4 } else { 0 };
    let Some(Pick::Pool(chosen)) = offer.pick(&plain(), &catalog, full) else {
        panic!("a pool should be chosen");
    };
    assert_eq!(chosen.name, "a");
    let busy = |_: &str| 9;
    assert!(offer.pick(&plain(), &catalog, busy).is_none());
    let unlimited = offering(vec![pool("c", "api", Billing::Metered, None)]);
    assert!(unlimited.pick(&plain(), &catalog, busy).is_some());
}

#[test]
fn an_offer_without_pools_meets_only_a_job_with_no_new_need() {
    let catalog = catalog();
    let offer = Offer {
        agent_tools: vec!["claude".to_owned()],
        ..Offer::default()
    };
    assert!(matches!(
        offer.pick(&plain(), &catalog, nothing_used),
        Some(Pick::Legacy)
    ));
    let mut tagged = plain();
    tagged.tags = vec!["gpu".to_owned()];
    assert!(offer.pick(&tagged, &catalog, nothing_used).is_none());
}

#[test]
fn what_no_pool_could_meet_is_named_once_and_nothing_is_missing_when_one_could() {
    let catalog = catalog();
    let pools = vec![pool("p", "max", Billing::Subscription, Some(1))];
    assert_eq!(missing(&plain(), &pools, &catalog), None);
    let mut needs = plain();
    needs.model = Some(model("haiku"));
    assert_eq!(
        missing(&needs, &pools, &catalog).as_deref(),
        Some("no pool offers the model haiku")
    );
    needs.fallback = vec![model("sonnet")];
    assert_eq!(missing(&needs, &pools, &catalog), None);
    let mut tagged = plain();
    tagged.tags = vec!["gpu".to_owned()];
    assert_eq!(
        missing(&tagged, &pools, &catalog).as_deref(),
        Some("no pool offers the tag gpu")
    );
    // Each need is met by some pool, but not by one pool.
    let mut metered = pool("q", "api", Billing::Metered, None);
    metered.tags = vec!["gpu".to_owned()];
    let mixed = vec![pools[0].clone(), metered];
    let mut both = plain();
    both.billing = Some(Billing::Subscription);
    both.tags = vec!["gpu".to_owned()];
    assert_eq!(
        missing(&both, &mixed, &catalog).as_deref(),
        Some("no single pool meets the needs together")
    );
    // No pool registered yet: nothing is known to be missing.
    assert_eq!(missing(&tagged, &[], &catalog), None);
}

#[test]
fn a_job_takes_the_billing_settings_pins_to_its_role_and_old_needs_still_parse() {
    let pinned = settings(vec![Setting::Billing(
        AgentRole::Reviewer,
        Some(Billing::Subscription),
    )]);
    let reviewer = job_for(&snapshot(MissionState::Review, 0), &pinned).unwrap();
    assert_eq!(reviewer.billing, Some(Billing::Subscription));
    let coder = job_for(&snapshot(MissionState::Ready, 0), &pinned).unwrap();
    assert_eq!(coder.billing, None);
    let unpinned = settings(vec![Setting::Billing(AgentRole::Reviewer, None)]);
    let free = job_for(&snapshot(MissionState::Review, 0), &unpinned).unwrap();
    assert_eq!(free.billing, None);
    // A job stored by MIS-0166 has none of the new fields.
    let old = r#"{"role":"coder","agent_tool":"claude","builds":true,"priority":2}"#;
    let parsed: Needs = serde_json::from_str(old).unwrap();
    assert!(parsed.tags.is_empty() && parsed.billing.is_none() && parsed.isolation.is_none());
}

#[test]
fn a_triage_job_has_no_mission_and_a_flow_job_must_have_one() {
    let mission = Some(MissionId::new(7));
    assert_eq!(JobKind::Triage.check(None), Ok(()));
    assert_eq!(
        JobKind::Triage.check(mission),
        Err(JobKindError::TriageHasMission)
    );
    assert_eq!(JobKind::Flow.check(mission), Ok(()));
    assert_eq!(
        JobKind::Flow.check(None),
        Err(JobKindError::FlowNeedsMission)
    );
}

#[test]
fn a_job_kind_reads_back_from_the_word_the_queue_stores() {
    for kind in [JobKind::Flow, JobKind::Triage] {
        assert_eq!(JobKind::parse(kind.as_str()), Some(kind));
    }
    assert_eq!(JobKind::parse("steward"), None);
}

#[test]
fn a_triage_job_asks_for_the_triage_role_without_a_build_and_takes_the_models_of_settings() {
    let settings = settings(vec![
        Setting::Model(AgentRole::Triage, model("haiku")),
        Setting::Effort(AgentRole::Triage, Effort::Low),
    ]);
    let needs = triage_job(&settings);
    assert_eq!(needs.role, Role::Triage);
    assert_eq!(needs.model, Some(model("haiku")));
    assert_eq!(needs.effort, Some(Effort::Low));
    assert!(!needs.builds);
}

fn ticket_at(number: u32, written_at: u64) -> Ticket {
    use crate::note::{Actor, Effort as TicketEffort, Evidence, NoteAuthor, NoteScope, Priority};
    use crate::{Properties, SessionId, Source, TicketType};
    Ticket::write(
        TicketId::new(TicketType::Bug, number),
        "A ticket",
        "",
        NoteScope::Project,
        NoteAuthor {
            role: Role::Reviewer,
            session: Some(SessionId::new(3)),
        },
        None,
        vec![],
        Priority::High,
        Source::Agent {
            role: Role::Reviewer,
            session: SessionId::new(3),
        },
        Properties::Bug {
            severity: crate::note::Severity::High,
            effort: TicketEffort::S,
            evidence: Evidence::Reproduced,
            actor: Actor::NormalUse,
        },
        Timestamp::from_unix_seconds(written_at),
    )
    .unwrap()
}

fn ids(numbers: &[u32]) -> Vec<TicketId> {
    numbers
        .iter()
        .map(|number| TicketId::new(crate::TicketType::Bug, *number))
        .collect()
}

#[test]
fn a_batch_holds_the_oldest_tickets_in_triage_up_to_its_size() {
    let tickets = vec![
        ticket_at(3, 30),
        ticket_at(1, 10),
        ticket_at(2, 20),
        ticket_at(4, 40),
    ];
    assert_eq!(triage_batch(&tickets, &BTreeSet::new(), 3), ids(&[1, 2, 3]));
    assert_eq!(
        triage_batch(&tickets, &BTreeSet::new(), 9),
        ids(&[1, 2, 3, 4])
    );
}

#[test]
fn a_batch_leaves_out_tickets_already_offered_recommended_or_out_of_triage() {
    let mut recommended = ticket_at(2, 20);
    recommended.recommendation = Some(crate::Recommendation {
        advice: crate::Advice::WontDo {
            reason: "old".to_owned(),
        },
        by: Role::Triage,
        at: Timestamp::from_unix_seconds(25),
    });
    let mut accepted = ticket_at(3, 30);
    accepted.status = TicketStatus::Backlog;
    let tickets = vec![ticket_at(1, 10), recommended, accepted, ticket_at(4, 40)];
    let offered: BTreeSet<TicketId> = ids(&[1]).into_iter().collect();
    assert_eq!(triage_batch(&tickets, &offered, 5), ids(&[4]));
}

#[test]
fn triage_is_due_once_the_oldest_waiting_ticket_has_waited_the_settle_time() {
    let tickets = vec![ticket_at(2, 25), ticket_at(1, 10)];
    let none = BTreeSet::new();
    assert!(!triage_due(&tickets, &none, 60, 69));
    assert!(triage_due(&tickets, &none, 60, 70));
    assert!(triage_due(&tickets, &none, 0, 10));
    // Tickets already offered do not hold the clock: the next oldest does.
    let offered: BTreeSet<TicketId> = ids(&[1]).into_iter().collect();
    assert!(!triage_due(&tickets, &offered, 60, 70));
    assert!(triage_due(&tickets, &offered, 60, 85));
    assert!(!triage_due(&[], &none, 0, 1_000));
}
