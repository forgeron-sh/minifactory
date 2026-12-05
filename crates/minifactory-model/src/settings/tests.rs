use super::*;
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
fn every_gate_is_human_on_a_store_with_no_record() {
    let settings = Settings::default();
    for gate in Gate::ALL {
        assert_eq!(settings.policy(gate), Policy::Human, "{gate}");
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
