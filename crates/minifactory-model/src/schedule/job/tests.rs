use crate::settings::{AgentRole, Effort, Setting, SettingsEvent};
use crate::{
    Difficulty, HumanForm, Mission, MissionId, MissionSnapshot, MissionState, Role, Settings,
    Timestamp,
};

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
    };
    let offer = Offer {
        agent_tools: vec!["claude".to_owned()],
        models: vec![model("sonnet")],
        builds: true,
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
