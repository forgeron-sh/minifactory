//! The factory's Settings (DEC-0074) on the server: the defaults of a project with no
//! record, a change by the human, and the refusals of an agent and of a fixed gate.

use minifactory_model::{AgentRole, Gate, Policy, Role, Setting, Settings};
use minifactory_protocol::{ChangeSettings, Command, Refusal, SettingsRead, TokenKind};
use minifactory_server::{Caller, Done, Project, Work};

use crate::common::*;
use crate::writer::{human, opened};

async fn change(
    project: &Project,
    caller: Caller,
    actor: Role,
    setting: Setting,
) -> Result<u64, Refusal> {
    let work = Work::Command(Command::ChangeSettings(ChangeSettings { actor, setting }));
    match project.write(caller, work).await? {
        Done::Written(written) => Ok(written.sync_id),
        other => panic!("a settings change answered {other:?}"),
    }
}

#[tokio::test]
async fn a_project_with_no_record_has_the_defaults_and_every_gate_human() {
    let opened = opened();
    let read = opened.project.settings().await.unwrap();
    assert_eq!(read.sequence, 0);
    assert_eq!(read.settings, Settings::default());
    for gate in Gate::ALL {
        let expected = if gate == Gate::MergeOnValidReview {
            Policy::Auto
        } else {
            Policy::Human
        };
        assert_eq!(read.settings.policy(gate), expected, "{gate}");
    }
}

#[tokio::test]
async fn the_human_changes_a_setting_and_it_is_read_back_in_order() {
    let opened = opened();
    let first = change(
        &opened.project,
        human(),
        HUMAN,
        Setting::Gate(Gate::TriageTicket, Policy::Auto),
    )
    .await
    .unwrap();
    let second = change(&opened.project, human(), HUMAN, Setting::FixRounds(1))
        .await
        .unwrap();
    assert!(second > first);
    let SettingsRead { sequence, settings } = opened.project.settings().await.unwrap();
    assert_eq!(sequence, 2);
    assert_eq!(settings.policy(Gate::TriageTicket), Policy::Auto);
    assert_eq!(settings.flow.fix_rounds, 1);
}

#[tokio::test]
async fn a_fixed_gate_set_to_anything_but_human_is_refused_naming_the_gate() {
    let opened = opened();
    for (gate, policy) in [
        (Gate::AcceptDecision, Policy::Auto),
        (Gate::CutRelease, Policy::Auto),
        (Gate::AcceptRisk, Policy::Veto { delay: 86_400 }),
    ] {
        let refusal = change(&opened.project, human(), HUMAN, Setting::Gate(gate, policy))
            .await
            .unwrap_err();
        assert!(matches!(&refusal, Refusal::Model { message } if message.contains(gate.as_str())));
    }
    assert_eq!(opened.project.settings().await.unwrap().sequence, 0);
}

#[tokio::test]
async fn no_agent_role_changes_a_setting_and_nothing_is_written() {
    let opened = opened();
    let agents = [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Steward,
    ];
    for role in agents {
        let setting = Setting::Model(AgentRole::Coder, "opus".parse().unwrap());
        let refusal = change(&opened.project, human(), role, setting)
            .await
            .unwrap_err();
        assert!(matches!(refusal, Refusal::Forbidden { .. }), "{role}");
    }
    assert_eq!(opened.project.settings().await.unwrap().sequence, 0);
}

#[tokio::test]
async fn a_runner_token_cannot_write_settings_as_the_human() {
    let opened = opened();
    let runner = Caller::new("tok-runner", TokenKind::Runner);
    let refusal = change(&opened.project, runner, HUMAN, Setting::FixRounds(1))
        .await
        .unwrap_err();
    assert!(matches!(refusal, Refusal::Forbidden { .. }));
}
