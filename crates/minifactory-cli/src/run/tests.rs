use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::Command;

use minifactory_model::{HumanForm, MAX_FIX_ROUNDS, Mission, MissionState};

use super::*;

const AGENTS: [Role; 4] = [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer];

const CONFIG_TEXT: &str = r#"
command = ["agent", "--print", "--model", "opus"]
prompt = "You are the {role} of {mission}, in the {lane} lane. Read {mission} first."
"#;

fn config() -> AgentConfig {
    AgentConfig::parse(CONFIG_TEXT).unwrap()
}

fn issue(text: &str) -> ConfigIssue {
    AgentConfig::parse(text).unwrap_err()
}

// The configuration file.

#[test]
fn a_config_reads_the_command_and_the_prompt() {
    assert_eq!(
        config(),
        AgentConfig {
            command: vec![
                "agent".to_owned(),
                "--print".to_owned(),
                "--model".to_owned(),
                "opus".to_owned()
            ],
            prompt: "You are the {role} of {mission}, in the {lane} lane. Read {mission} first."
                .to_owned(),
        }
    );
}

#[test]
fn a_missing_key_is_named() {
    let found = issue(r#"prompt = "p""#);
    assert_eq!(found.key.as_deref(), Some("command"), "{found:?}");
    assert!(found.why.contains("missing"), "{found:?}");
    let found = issue(r#"command = ["agent"]"#);
    assert_eq!(found.key.as_deref(), Some("prompt"), "{found:?}");
    assert!(found.why.contains("missing"), "{found:?}");
}

#[test]
fn a_key_of_the_wrong_type_is_named() {
    for (text, key) in [
        (
            r#"command = "agent --print"
prompt = "p""#,
            "command",
        ),
        (
            r#"command = ["agent", 3]
prompt = "p""#,
            "command",
        ),
        (
            r#"command = []
prompt = "p""#,
            "command",
        ),
        (
            r#"command = ["", "--print"]
prompt = "p""#,
            "command",
        ),
        (
            r#"command = ["agent"]
prompt = ["p"]"#,
            "prompt",
        ),
        (
            r#"command = ["agent"]
prompt = """#,
            "prompt",
        ),
        (
            r#"command = ["agent"]
prompt = "  ""#,
            "prompt",
        ),
    ] {
        let found = issue(text);
        assert_eq!(found.key.as_deref(), Some(key), "{text}: {found:?}");
        assert!(!found.why.is_empty(), "{text}: {found:?}");
    }
}

#[test]
fn an_unknown_key_is_named() {
    let found = issue(
        r#"command = ["agent"]
prompt = "p"
promt = "q""#,
    );
    assert_eq!(found.key.as_deref(), Some("promt"), "{found:?}");
    assert!(found.why.contains("unknown"), "{found:?}");
}

#[test]
fn a_syntax_error_names_its_line() {
    let found = issue("command = [\"agent\"]\nprompt = \"p\"\ncommand = \n");
    assert!(found.why.contains("line 3"), "{found:?}");
    let found = issue("command = [\"agent\"\n");
    assert!(found.why.contains("line "), "{found:?}");
}

// The plan.

#[test]
fn the_plan_runs_the_program_with_its_arguments_then_the_prompt() {
    let plan = plan(&config(), MissionId::new(7), Role::Coder, Some(Lane::Full)).unwrap();
    assert_eq!(plan.program, "agent");
    assert_eq!(
        plan.args,
        [
            "--print",
            "--model",
            "opus",
            "You are the coder of MIS-0007, in the full lane. Read MIS-0007 first."
        ]
    );
    assert_eq!(plan.role, Role::Coder);
}

#[test]
fn every_placeholder_takes_its_value() {
    for role in AGENTS {
        for (lane, word) in [(Lane::Light, "light"), (Lane::Full, "full")] {
            let plan = plan(&config(), MissionId::new(12), role, Some(lane)).unwrap();
            assert_eq!(
                plan.args.last().map(String::as_str),
                Some(
                    format!(
                        "You are the {role} of MIS-0012, in the {word} lane. Read MIS-0012 first."
                    )
                    .as_str()
                )
            );
        }
    }
}

#[test]
fn a_prompt_without_the_lane_needs_no_lane() {
    let config = AgentConfig::parse(
        r#"command = ["agent"]
prompt = "{role} on {mission}""#,
    )
    .unwrap();
    let plan = plan(&config, MissionId::new(1), Role::Reviewer, None).unwrap();
    assert_eq!(plan.program, "agent");
    assert_eq!(plan.args, ["reviewer on MIS-0001"]);
}

#[test]
fn a_prompt_with_the_lane_and_no_lane_given_names_the_prompt() {
    let found = plan(&config(), MissionId::new(1), Role::Coder, None).unwrap_err();
    assert_eq!(found.key.as_deref(), Some("prompt"), "{found:?}");
    assert!(found.why.contains("{lane}"), "{found:?}");
}

#[test]
fn an_unknown_placeholder_names_the_prompt() {
    let config = AgentConfig::parse(
        r#"command = ["agent"]
prompt = "{role} on {mision}""#,
    )
    .unwrap();
    let found = plan(&config, MissionId::new(1), Role::Coder, Some(Lane::Full)).unwrap_err();
    assert_eq!(found.key.as_deref(), Some("prompt"), "{found:?}");
    assert!(found.why.contains("{mision}"), "{found:?}");
}

#[test]
fn braces_that_are_no_placeholder_stay_as_they_are() {
    let config = AgentConfig::parse(
        r##"command = ["agent"]
prompt = "{role}: answer as { \"done\": true }, or {"
"##,
    )
    .unwrap();
    let plan = plan(&config, MissionId::new(1), Role::Fixer, None).unwrap();
    assert_eq!(plan.args, ["fixer: answer as { \"done\": true }, or {"]);
}

#[test]
fn the_one_environment_change_is_the_exact_role_word() {
    for role in AGENTS {
        let plan = plan(&config(), MissionId::new(1), role, Some(Lane::Light)).unwrap();
        assert_eq!(plan.environment(), ("MINIFACTORY_ROLE", role.as_str()));
        let command = plan.command();
        let envs: Vec<_> = command.get_envs().collect();
        assert_eq!(
            envs,
            [(
                std::ffi::OsStr::new("MINIFACTORY_ROLE"),
                Some(std::ffi::OsStr::new(role.as_str()))
            )]
        );
        assert_eq!(command.get_program(), "agent");
        assert_eq!(command.get_args().count(), 4);
    }
}

/// A fake agent: prints the role marker it was given.
#[cfg(unix)]
fn marker_seen(caller: Option<&str>, plan: &LaunchPlan) -> String {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "printf '[%s]' \"${MINIFACTORY_ROLE-unset}\""]);
    // What the caller's own environment would pass on.
    match caller {
        Some(value) => command.env(ROLE_VAR, value),
        None => command.env_remove(ROLE_VAR),
    };
    plan.set_environment(&mut command);
    let output = command.output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[cfg(unix)]
#[test]
fn the_child_gets_the_exact_role_word_whatever_the_caller_had() {
    for role in AGENTS {
        let plan = plan(&config(), MissionId::new(1), role, Some(Lane::Full)).unwrap();
        for caller in [
            None,
            Some(""),
            Some("human"),
            Some("agent:coder"),
            Some("Coder"),
            Some("author"),
            Some("coder"),
            Some("reviewer"),
            Some("fixer"),
        ] {
            assert_eq!(
                marker_seen(caller, &plan),
                format!("[{role}]"),
                "{caller:?}"
            );
        }
    }
}

// Milestone 2: which role fits which state.

fn snapshot(state: MissionState, round: u8) -> MissionSnapshot {
    MissionSnapshot {
        mission: Mission::new(MissionId::new(3), "Fit"),
        state,
        round,
    }
}

/// Every state a mission can be in, with the rounds it can have there, and whose turn
/// it is.
fn turns() -> Vec<(MissionState, u8, Turn)> {
    let mut turns = vec![
        (MissionState::Draft, 0, Turn::Agent(Role::Author)),
        (MissionState::Ready, 0, Turn::Agent(Role::Coder)),
        (MissionState::Running, 0, Turn::Milestones),
    ];
    for round in 0..=MAX_FIX_ROUNDS {
        turns.push((MissionState::Review, round, Turn::Agent(Role::Reviewer)));
        turns.push((MissionState::Done, round, Turn::Closed));
    }
    for round in 1..=MAX_FIX_ROUNDS {
        turns.push((MissionState::Running, round, Turn::Agent(Role::Fixer)));
    }
    turns.push((MissionState::Problem, MAX_FIX_ROUNDS, Turn::Human));
    turns.push((MissionState::Abandoned, MAX_FIX_ROUNDS, Turn::Closed));
    turns
}

#[test]
fn the_turn_is_read_from_the_state_and_the_round() {
    for (state, round, expected) in turns() {
        assert_eq!(
            turn(&snapshot(state, round)),
            expected,
            "{state} round {round}"
        );
    }
}

#[test]
fn every_state_is_covered() {
    for state in MissionState::ALL {
        assert!(
            turns().iter().any(|(covered, _, _)| *covered == state),
            "{state}"
        );
    }
}

#[test]
fn a_role_is_accepted_only_on_its_turn() {
    for (state, round, expected) in turns() {
        let mission = snapshot(state, round);
        for role in AGENTS {
            let result = fits(&mission, role);
            if expected == Turn::Agent(role) {
                assert_eq!(result, Ok(()), "{role} on {state} round {round}");
            } else {
                let (why, fix) = result.unwrap_err();
                assert!(why.contains(state.as_str()), "{role} on {state}: {why}");
                assert!(why.contains("MIS-0003"), "{role} on {state}: {why}");
                assert!(!fix.is_empty(), "{role} on {state}");
                if let Turn::Agent(fitting) = expected {
                    assert!(
                        fix.contains(&format!("minifactory run MIS-0003 {fitting}")),
                        "{role} on {state}: {fix}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_human_role_never_fits() {
    for (state, round, _) in turns() {
        for role in [
            Role::Human(HumanForm::Terminal),
            Role::Human(HumanForm::Mcp),
        ] {
            assert!(fits(&snapshot(state, round), role).is_err(), "{state}");
        }
    }
}

// MIS-0016: where the configuration is.

fn os(value: &str) -> Option<&OsStr> {
    Some(OsStr::new(value))
}

fn unix(xdg_config_home: Option<&str>, home: Option<&str>) -> Result<PathBuf, String> {
    config_location(
        Platform::Unix,
        &ConfigVars {
            xdg_config_home: xdg_config_home.and_then(os),
            home: home.and_then(os),
            appdata: os("C:\\Users\\a\\AppData\\Roaming"),
        },
    )
}

fn windows(appdata: Option<&str>) -> Result<PathBuf, String> {
    config_location(
        Platform::Windows,
        &ConfigVars {
            xdg_config_home: os("/home/a/.xdg"),
            home: os("/home/a"),
            appdata: appdata.and_then(os),
        },
    )
}

fn names_both(refusal: &str) {
    assert!(refusal.contains("XDG_CONFIG_HOME"), "{refusal}");
    assert!(refusal.contains("HOME"), "{refusal}");
    assert!(
        refusal.replace("XDG_CONFIG_HOME", "").contains("HOME"),
        "{refusal}"
    );
}

#[test]
fn unix_xdg_config_home_set_is_used() {
    assert_eq!(
        unix(Some("/home/a/.xdg"), Some("/home/a")),
        Ok(PathBuf::from("/home/a/.xdg/minifactory/agent.toml"))
    );
}

#[test]
fn unix_empty_xdg_config_home_falls_back_to_home() {
    assert_eq!(
        unix(Some(""), Some("/home/a")),
        Ok(PathBuf::from("/home/a/.config/minifactory/agent.toml"))
    );
}

#[test]
fn unix_relative_xdg_config_home_falls_back_to_home() {
    assert_eq!(
        unix(Some("xdg"), Some("/home/a")),
        Ok(PathBuf::from("/home/a/.config/minifactory/agent.toml"))
    );
}

#[test]
fn unix_both_unset_is_refused_naming_both() {
    let refusal = unix(None, None).unwrap_err();
    names_both(&refusal);
    let refusal = unix(Some(""), Some("")).unwrap_err();
    names_both(&refusal);
}

#[test]
fn unix_relative_home_is_refused_naming_both() {
    let refusal = unix(None, Some("home/a")).unwrap_err();
    names_both(&refusal);
    let refusal = unix(Some("xdg"), Some("home/a")).unwrap_err();
    names_both(&refusal);
}

#[test]
fn windows_appdata_set_is_used() {
    assert_eq!(
        windows(Some("C:\\Users\\a\\AppData\\Roaming")),
        Ok(PathBuf::from(
            "C:\\Users\\a\\AppData\\Roaming\\minifactory\\agent.toml"
        ))
    );
    assert_eq!(
        windows(Some("\\\\server\\share\\a")),
        Ok(PathBuf::from(
            "\\\\server\\share\\a\\minifactory\\agent.toml"
        ))
    );
}

#[test]
fn windows_appdata_unset_is_refused() {
    for appdata in [None, Some("")] {
        let refusal = windows(appdata).unwrap_err();
        assert!(refusal.contains("APPDATA"), "{refusal}");
    }
}

#[test]
fn windows_relative_appdata_is_refused() {
    for appdata in ["AppData\\Roaming", "\\Users\\a", "/home/a"] {
        let refusal = windows(Some(appdata)).unwrap_err();
        assert!(refusal.contains("APPDATA"), "{appdata}: {refusal}");
    }
}
