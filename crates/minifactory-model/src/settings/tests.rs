use super::*;
use crate::research::{Periods, ResearchKind};
use crate::role::HumanForm;

fn human() -> Role {
    Role::Human(HumanForm::Terminal)
}

fn change(by: Role, setting: Setting) -> SettingsEvent {
    SettingsEvent::Changed {
        by,
        at: Timestamp::from_unix_seconds(1),
        setting,
    }
}

#[test]
fn every_gate_but_the_merge_on_a_valid_review_is_human_on_a_store_with_no_record() {
    let settings = Settings::default();
    for gate in Gate::ALL {
        // A valid review merged without a human before policies existed.
        let expected = if gate == Gate::MergeOnValidReview {
            Policy::Auto
        } else {
            Policy::Human
        };
        assert_eq!(settings.policy(gate), expected, "{gate}");
    }
}

#[test]
fn a_fixed_gate_cannot_be_set_to_anything_but_human() {
    let settings = Settings::default();
    for gate in [Gate::AcceptDecision, Gate::CutRelease, Gate::AcceptRisk] {
        for policy in [Policy::Auto, Policy::Veto { delay: 86_400 }] {
            let refused = settings.apply(&change(human(), Setting::Gate(gate, policy)));
            assert_eq!(refused, Err(SettingsRefusal::FixedGate { gate }));
        }
        assert!(
            settings
                .apply(&change(human(), Setting::Gate(gate, Policy::Human)))
                .is_ok()
        );
    }
}

#[test]
fn a_record_holding_a_loosened_fixed_gate_reads_as_human() {
    let json = r#"{"gates":{"accept-decision":"auto","cut-release":"auto","accept-risk":"veto 1d","triage-ticket":"auto"}}"#;
    let settings: Settings = serde_json::from_str(json).unwrap();
    assert_eq!(settings.policy(Gate::AcceptDecision), Policy::Human);
    assert_eq!(settings.policy(Gate::CutRelease), Policy::Human);
    assert_eq!(settings.policy(Gate::AcceptRisk), Policy::Human);
    assert_eq!(settings.policy(Gate::TriageTicket), Policy::Auto);
}

#[test]
fn no_agent_role_changes_a_setting() {
    for role in Role::ALL.into_iter().filter(|r| !r.is_human()) {
        let refused = Settings::default().apply(&change(role, Setting::FixRounds(1)));
        assert_eq!(refused, Err(SettingsRefusal::NotHuman { by: role }));
    }
}

#[test]
fn the_human_changes_models_gates_and_numbers() {
    let model: ModelName = "sonnet".parse().unwrap();
    let settings = Settings::default()
        .apply(&change(
            human(),
            Setting::Model(AgentRole::Coder, model.clone()),
        ))
        .and_then(|s| {
            s.apply(&change(
                human(),
                Setting::Effort(AgentRole::Coder, Effort::High),
            ))
        })
        .and_then(|s| {
            s.apply(&change(
                human(),
                Setting::Gate(Gate::TriageTicket, Policy::Auto),
            ))
        })
        .and_then(|s| s.apply(&change(human(), Setting::FixRounds(1))))
        .unwrap();
    assert_eq!(settings.agent(AgentRole::Coder).model, Some(model));
    assert_eq!(settings.agent(AgentRole::Coder).effort, Some(Effort::High));
    assert_eq!(settings.agent(AgentRole::Reviewer), AgentSetting::default());
    assert_eq!(settings.policy(Gate::TriageTicket), Policy::Auto);
    assert_eq!(settings.flow.fix_rounds, 1);
}

#[test]
fn numbers_out_of_range_are_refused() {
    let bad = [
        Setting::FixRounds(MAX_FIX_ROUNDS + 1),
        Setting::SessionsAtOnce(0),
        Setting::BudgetWarning(0),
        Setting::BudgetWarning(101),
        Setting::PullRequestLabel(" ".to_owned()),
        Setting::TranscriptDays(0),
    ];
    for setting in bad {
        assert!(
            matches!(
                Settings::default().apply(&change(human(), setting.clone())),
                Err(SettingsRefusal::OutOfRange { .. })
            ),
            "{setting:?}"
        );
    }
}

#[test]
fn the_defaults_are_the_flow_without_a_record() {
    let flow = Settings::default().flow;
    assert_eq!(flow.fix_rounds, MAX_FIX_ROUNDS);
    assert_eq!(flow.merge_method, MergeMethod::Merge);
    assert_eq!(flow.pull_request_label, "minifactory");
}

#[test]
fn settings_round_trip_through_json() {
    let settings = Settings::default()
        .apply(&change(
            human(),
            Setting::Gate(Gate::StartTrial, Policy::Veto { delay: 3_600 }),
        ))
        .unwrap();
    let json = serde_json::to_string(&settings).unwrap();
    assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), settings);
}

#[test]
fn the_question_delay_is_in_days_defaults_to_two_and_is_the_humans_to_set() {
    let settings = Settings::default();
    assert_eq!(settings.flow.question_delay_days, 2);
    let set = settings
        .apply(&change(human(), Setting::QuestionDelayDays(1)))
        .unwrap();
    assert_eq!(set.flow.question_delay_days, 1);
    assert!(matches!(
        settings.apply(&change(Role::Coder, Setting::QuestionDelayDays(1))),
        Err(SettingsRefusal::NotHuman { .. })
    ));
    assert!(matches!(
        settings.apply(&change(human(), Setting::QuestionDelayDays(0))),
        Err(SettingsRefusal::OutOfRange { .. })
    ));
}

#[test]
fn with_no_record_the_research_periods_are_the_defaults() {
    assert_eq!(Settings::default().research, Periods::default());
}

#[test]
fn a_research_period_is_set_per_kind_and_the_others_keep_their_default() {
    let set = Settings::default()
        .apply(&change(
            human(),
            Setting::ResearchPeriod(ResearchKind::Watch, 7),
        ))
        .unwrap();
    assert_eq!(set.research.watch, 7);
    assert_eq!(set.research.benchmark, Periods::default().benchmark);
    assert_eq!(set.research.survey, Periods::default().survey);
    assert_eq!(set.research.study, Periods::default().study);
}

#[test]
fn a_research_period_of_zero_is_refused_naming_the_bound() {
    let refused = Settings::default().apply(&change(
        human(),
        Setting::ResearchPeriod(ResearchKind::Study, 0),
    ));
    assert_eq!(
        refused,
        Err(SettingsRefusal::OutOfRange {
            field: "research period",
            reason: "at least 1",
        })
    );
}

#[test]
fn an_unknown_research_period_key_is_refused_naming_the_allowed_keys() {
    assert_eq!(
        research_period_kind("research.period.watch"),
        Ok(ResearchKind::Watch)
    );
    let refused = research_period_kind("research.period.poem").unwrap_err();
    let text = refused.to_string();
    for kind in ResearchKind::ALL {
        assert!(text.contains(&format!("research.period.{kind}")), "{text}");
    }
    assert!(research_period_kind("research.period.").is_err());
    assert!(research_period_kind("watch").is_err());
}

#[test]
fn an_agent_does_not_change_a_research_period() {
    for role in Role::ALL.into_iter().filter(|r| !r.is_human()) {
        let refused = Settings::default().apply(&change(
            role,
            Setting::ResearchPeriod(ResearchKind::Watch, 7),
        ));
        assert_eq!(refused, Err(SettingsRefusal::NotHuman { by: role }));
    }
}

#[test]
fn the_triage_keys_default_to_auto_a_minute_and_five_tickets_and_are_the_humans_to_set() {
    let settings = Settings::default();
    assert_eq!(settings.flow.triage, Dispatch::Auto);
    assert_eq!(settings.flow.triage_settle, 60);
    assert_eq!(settings.flow.triage_batch, 5);
    let set = settings
        .apply(&change(human(), Setting::Triage(Dispatch::Manual)))
        .unwrap()
        .apply(&change(human(), Setting::TriageSettle(5)))
        .unwrap()
        .apply(&change(human(), Setting::TriageBatch(2)))
        .unwrap();
    assert_eq!(set.flow.triage, Dispatch::Manual);
    assert_eq!(set.flow.triage_settle, 5);
    assert_eq!(set.flow.triage_batch, 2);
    // The tickets' dispatch is not the flow's.
    assert_eq!(set.flow.dispatch, Dispatch::Auto);
    for setting in [
        Setting::Triage(Dispatch::Manual),
        Setting::TriageSettle(5),
        Setting::TriageBatch(2),
    ] {
        for by in [Role::Triage, Role::Coder, Role::Policy] {
            assert!(
                matches!(
                    settings.apply(&change(by, setting.clone())),
                    Err(SettingsRefusal::NotHuman { .. })
                ),
                "{by} set {setting:?}"
            );
        }
    }
}

#[test]
fn a_batch_of_no_ticket_or_a_settle_beyond_a_day_is_out_of_range() {
    let settings = Settings::default();
    assert!(matches!(
        settings.apply(&change(human(), Setting::TriageBatch(0))),
        Err(SettingsRefusal::OutOfRange { .. })
    ));
    assert!(matches!(
        settings.apply(&change(human(), Setting::TriageSettle(86_401))),
        Err(SettingsRefusal::OutOfRange { .. })
    ));
    // No wait at all is allowed: the job is made on the next tick.
    assert!(
        settings
            .apply(&change(human(), Setting::TriageSettle(0)))
            .is_ok()
    );
}

#[test]
fn settings_stored_before_the_triage_keys_read_with_their_defaults() {
    let old = r#"{"flow":{"fix_rounds":2,"merge_method":"merge","gating_workflow":null,"pull_request_label":"minifactory","sessions_at_once":1,"inspection_every":50,"monthly_budget":null,"budget_warning":80,"transcript_days":90,"question_delay_days":2,"pool_margin_seconds":600}}"#;
    let settings: Settings = serde_json::from_str(old).unwrap();
    assert_eq!(settings.flow.triage, Dispatch::Auto);
    assert_eq!(settings.flow.triage_batch, 5);
}

#[test]
fn the_pool_margin_is_in_seconds_defaults_to_ten_minutes_and_is_the_humans_to_set() {
    let settings = Settings::default();
    assert_eq!(settings.flow.pool_margin_seconds, 600);
    let set = settings
        .apply(&change(human(), Setting::PoolMargin(60)))
        .unwrap();
    assert_eq!(set.flow.pool_margin_seconds, 60);
    assert!(matches!(
        settings.apply(&change(Role::Coder, Setting::PoolMargin(60))),
        Err(SettingsRefusal::NotHuman { .. })
    ));
}
