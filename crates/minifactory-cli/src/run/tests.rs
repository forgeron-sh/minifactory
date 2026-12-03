use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::Command;

use minifactory_model::flow::Hold;
use minifactory_model::{Difficulty, HumanForm, MAX_FIX_ROUNDS, Mission, MissionState, SessionEnd};

use super::*;

const AGENTS: [Role; 4] = [Role::Author, Role::Coder, Role::Reviewer, Role::Fixer];

const CONFIG_TEXT: &str = r#"
command = ["agent", "--print", "--model", "opus"]
prompt = "You are the {role} of {mission}, in the {lane} lane. Read {mission} first."
"#;

fn config() -> AgentConfig {
    AgentConfig::parse(CONFIG_TEXT).unwrap()
}

/// A mission with none of the three fields, as one created before DEC-0029 is.
fn bare(number: u32) -> MissionSnapshot {
    MissionSnapshot::new(Mission::new(MissionId::new(number), "Bare"))
}

/// A mission with the three fields, in the state of its turn.
fn filled(
    number: u32,
    lane: Lane,
    difficulty: Difficulty,
    model: &str,
    state: MissionState,
    round: u8,
) -> MissionSnapshot {
    let mut mission = Mission::new(MissionId::new(number), "Filled");
    mission.lane = Some(lane);
    mission.difficulty = Some(difficulty);
    mission.model = Some(model.parse().unwrap());
    MissionSnapshot {
        mission,
        state,
        round,
        held: None,
        round_fixes: Vec::new(),
        merge_rounds: 0,
        merge_fix: None,
    }
}

/// A plan for a session that starts fresh, so the tests of the placeholders before
/// DEC-0045 read as they did.
fn plan(
    config: &AgentConfig,
    mission: &MissionSnapshot,
    role: Role,
    lane: Option<Lane>,
) -> Result<LaunchPlan, ConfigIssue> {
    super::plan(config, mission, role, lane, &Launching::Fresh(uuid(1)))
}

fn uuid(number: u8) -> AgentSessionId {
    AgentSessionId::from_random([number; 16])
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
            models: Models::default(),
            command: vec![
                "agent".to_owned(),
                "--print".to_owned(),
                "--model".to_owned(),
                "opus".to_owned()
            ],
            resume: None,
            prompt: "You are the {role} of {mission}, in the {lane} lane. Read {mission} first."
                .to_owned(),
            heartbeat_seconds: DEFAULT_HEARTBEAT,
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
    let plan = plan(&config(), &bare(7), Role::Coder, Some(Lane::Full)).unwrap();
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
            let plan = plan(&config(), &bare(12), role, Some(lane)).unwrap();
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
    let plan = plan(&config, &bare(1), Role::Reviewer, None).unwrap();
    assert_eq!(plan.program, "agent");
    assert_eq!(plan.args, ["reviewer on MIS-0001"]);
}

#[test]
fn a_prompt_with_the_lane_and_no_lane_given_names_the_prompt() {
    let found = plan(&config(), &bare(1), Role::Coder, None).unwrap_err();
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
    let found = plan(&config, &bare(1), Role::Coder, Some(Lane::Full)).unwrap_err();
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
    let plan = plan(&config, &bare(1), Role::Fixer, None).unwrap();
    assert_eq!(plan.args, ["fixer: answer as { \"done\": true }, or {"]);
}

#[test]
fn the_one_environment_change_is_the_exact_role_word() {
    for role in AGENTS {
        let plan = plan(&config(), &bare(1), role, Some(Lane::Light)).unwrap();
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
        let plan = plan(&config(), &bare(1), role, Some(Lane::Full)).unwrap();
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

// MIS-0042 milestone 3: the lane, the difficulty and the mission's model.

const FILLED_TEXT: &str = r#"
command = ["agent", "--model", "{model}", "--tag", "{mission}/{role}/{lane}/{difficulty}"]
prompt = "{role} of {mission}: {lane}, {difficulty}, {model}"
"#;

fn ready(number: u32) -> MissionSnapshot {
    filled(
        number,
        Lane::Full,
        Difficulty::Medium,
        "sonnet",
        MissionState::Ready,
        0,
    )
}

#[test]
fn the_mission_fills_the_prompt_and_each_argument_after_the_program() {
    let config = AgentConfig::parse(FILLED_TEXT).unwrap();
    let plan = plan(&config, &ready(5), Role::Coder, None).unwrap();
    assert_eq!(plan.program, "agent");
    assert_eq!(
        plan.args,
        [
            "--model",
            "sonnet",
            "--tag",
            "MIS-0005/coder/full/medium",
            "coder of MIS-0005: full, medium, sonnet"
        ]
    );
}

#[test]
fn the_program_is_never_filled() {
    let config = AgentConfig::parse(
        r#"command = ["{model}", "{model}"]
prompt = "p""#,
    )
    .unwrap();
    let plan = plan(&config, &ready(5), Role::Coder, None).unwrap();
    assert_eq!(plan.program, "{model}");
    assert_eq!(plan.args, ["sonnet", "p"]);
}

#[test]
fn an_unknown_placeholder_in_an_argument_names_the_command() {
    let config = AgentConfig::parse(
        r#"command = ["agent", "{mision}"]
prompt = "p""#,
    )
    .unwrap();
    let found = plan(&config, &ready(5), Role::Coder, None).unwrap_err();
    assert_eq!(found.key.as_deref(), Some("command"), "{found:?}");
    assert!(found.why.contains("{mision}"), "{found:?}");
}

#[test]
fn a_lane_flag_equal_to_the_missions_is_accepted_and_a_different_one_refused() {
    let mission = ready(4);
    for flag in [None, Some(Lane::Full)] {
        assert_eq!(resolve_lane(&mission, flag), Ok(Some(Lane::Full)));
    }
    let (why, fix) = resolve_lane(&mission, Some(Lane::Light)).unwrap_err();
    assert!(why.contains("light") && why.contains("full"), "{why}");
    assert_eq!(fix, "minifactory run MIS-0004 --step");
}

#[test]
fn the_missions_lane_fills_the_prompt_whatever_the_flag_says() {
    let config = config();
    let plan = plan(&config, &ready(4), Role::Coder, Some(Lane::Full)).unwrap();
    assert!(
        plan.args
            .last()
            .is_some_and(|prompt| prompt.contains("full lane")),
        "{plan:?}"
    );
    let without_flag = self::plan(&config, &ready(4), Role::Coder, None).unwrap();
    assert!(
        without_flag
            .args
            .last()
            .is_some_and(|prompt| prompt.contains("full lane")),
        "{without_flag:?}"
    );
}

#[test]
fn a_mission_without_a_lane_takes_the_flag_or_refuses_naming_the_fix() {
    let mission = bare(2);
    assert_eq!(
        resolve_lane(&mission, Some(Lane::Light)),
        Ok(Some(Lane::Light))
    );
    assert_eq!(resolve_lane(&mission, None), Ok(None));
    let plan = plan(&config(), &mission, Role::Coder, Some(Lane::Light)).unwrap();
    assert!(
        plan.args
            .last()
            .is_some_and(|prompt| prompt.contains("light lane")),
        "{plan:?}"
    );
    let found = self::plan(&config(), &mission, Role::Coder, None).unwrap_err();
    assert_eq!(found.key.as_deref(), Some("prompt"), "{found:?}");
    assert!(found.why.contains("{lane}"), "{found:?}");
    assert_eq!(
        found.fix.as_deref(),
        Some(
            "remove {lane} from the prompt of agent.toml, or create the mission again with a lane in its plan"
        )
    );
}

#[test]
fn the_model_of_the_coder_and_of_the_fixer_of_rounds_1_and_2_is_the_missions() {
    let config = AgentConfig::parse(
        r#"command = ["agent", "{model}"]
prompt = "p""#,
    )
    .unwrap();
    let coder = plan(&config, &ready(1), Role::Coder, None).unwrap();
    assert_eq!(coder.args, ["sonnet", "p"]);
    for round in 1..MAX_FIX_ROUNDS {
        let mission = filled(
            1,
            Lane::Full,
            Difficulty::Medium,
            "sonnet",
            MissionState::Running,
            round,
        );
        let fixer = plan(&config, &mission, Role::Fixer, None).unwrap();
        assert_eq!(fixer.args, ["sonnet", "p"], "round {round}");
    }
}

#[test]
fn a_placeholder_the_mission_cannot_fill_is_refused_naming_it() {
    let mission = bare(2);
    for (text, name) in [
        (
            "command = [\"agent\"]\nprompt = \"{difficulty}\"",
            "{difficulty}",
        ),
        ("command = [\"agent\"]\nprompt = \"{model}\"", "{model}"),
        (
            "command = [\"agent\", \"{model}\"]\nprompt = \"p\"",
            "{model}",
        ),
    ] {
        let config = AgentConfig::parse(text).unwrap();
        let found = plan(&config, &mission, Role::Coder, None).unwrap_err();
        assert!(found.why.contains(name), "{found:?}");
        assert!(found.why.contains("mission has no"), "{found:?}");
        assert!(found.key.is_some(), "{found:?}");
    }
}

#[test]
fn a_prompt_and_a_command_with_none_of_the_three_launch_on_a_bare_mission() {
    let config = AgentConfig::parse(
        r#"command = ["agent", "--tag", "{mission}-{role}"]
prompt = "{role} on {mission}""#,
    )
    .unwrap();
    for role in AGENTS {
        let plan = plan(&config, &bare(9), role, None).unwrap();
        assert_eq!(
            plan.args,
            [
                "--tag",
                &format!("MIS-0009-{role}"),
                &format!("{role} on MIS-0009")
            ]
        );
    }
}

// MIS-0042 milestone 4: `[models]`.

const MODEL_ARGS: &str = r#"command = ["agent", "{model}"]
prompt = "p"
"#;

fn with_models(models: &str) -> AgentConfig {
    AgentConfig::parse(&format!("{MODEL_ARGS}\n[models]\n{models}\n")).unwrap()
}

fn models_issue(models: &str) -> ConfigIssue {
    AgentConfig::parse(&format!("{MODEL_ARGS}\n[models]\n{models}\n")).unwrap_err()
}

const TABLE: &str = "{ low = \"r-low\", medium = \"r-medium\", high = \"r-high\" }";

#[test]
fn models_entries_as_a_string_or_a_full_table_parse() {
    with_models(
        "author = \"a\"\nreviewer = { low = \"r-low\", medium = \"r-medium\", high = \"r-high\" }\nfixer = \"opus\"",
    );
    with_models("");
    with_models("reviewer = \"vendor/model:1.0\"");
    // The table is optional, and a configuration without it still reads.
    assert!(AgentConfig::parse(MODEL_ARGS).is_ok());
}

#[test]
fn a_models_entry_that_cannot_be_used_is_refused_naming_its_key() {
    for (models, key, why) in [
        ("coder = \"sonnet\"", "models.coder", "mission's model"),
        ("tester = \"sonnet\"", "models.tester", "unknown"),
        (
            "reviewer = { low = \"a\", medium = \"b\" }",
            "models.reviewer",
            "high",
        ),
        (
            "reviewer = { low = \"a\", medium = \"b\", high = \"c\", extra = \"d\" }",
            "models.reviewer.extra",
            "unknown",
        ),
        ("reviewer = \"-x\"", "models.reviewer", "-x"),
        (
            "reviewer = { low = \"a\", medium = \"b\", high = \"-x\" }",
            "models.reviewer.high",
            "-x",
        ),
        ("reviewer = 3", "models.reviewer", "integer"),
        ("fixer = \"son net\"", "models.fixer", "model name"),
    ] {
        let found = models_issue(models);
        assert_eq!(found.key.as_deref(), Some(key), "{models}: {found:?}");
        assert!(found.why.contains(why), "{models}: {found:?}");
    }
    let found = AgentConfig::parse(&format!("{MODEL_ARGS}\nmodels = 3\n")).unwrap_err();
    assert_eq!(found.key.as_deref(), Some("models"), "{found:?}");
    let found =
        AgentConfig::parse("command = [\"a\"]\nprompt = \"p\"\nmodel = \"x\"\n").unwrap_err();
    assert_eq!(found.key.as_deref(), Some("model"), "{found:?}");
}

fn at(difficulty: Option<Difficulty>, state: MissionState, round: u8) -> MissionSnapshot {
    let mut mission = filled(1, Lane::Full, Difficulty::Medium, "sonnet", state, round);
    mission.mission.difficulty = difficulty;
    mission
}

#[test]
fn the_reviewers_model_is_the_entry_for_the_missions_difficulty() {
    let config = with_models(&format!("reviewer = {TABLE}"));
    for (difficulty, model) in [
        (Difficulty::Low, "r-low"),
        (Difficulty::Medium, "r-medium"),
        (Difficulty::High, "r-high"),
    ] {
        let mission = at(Some(difficulty), MissionState::Review, 0);
        let plan = plan(&config, &mission, Role::Reviewer, None).unwrap();
        assert_eq!(plan.args, [model, "p"]);
    }
}

#[test]
fn the_author_and_the_last_rounds_fixer_take_their_string_entry() {
    let config = with_models("author = \"a-model\"\nfixer = \"f-model\"\nreviewer = \"r-model\"");
    let author = plan(
        &config,
        &at(None, MissionState::Draft, 0),
        Role::Author,
        None,
    )
    .unwrap();
    assert_eq!(author.args, ["a-model", "p"]);
    let last = at(Some(Difficulty::Low), MissionState::Running, MAX_FIX_ROUNDS);
    assert_eq!(
        plan(&config, &last, Role::Fixer, None).unwrap().args,
        ["f-model", "p"]
    );
    for round in 1..MAX_FIX_ROUNDS {
        let earlier = at(Some(Difficulty::Low), MissionState::Running, round);
        assert_eq!(
            plan(&config, &earlier, Role::Fixer, None).unwrap().args,
            ["sonnet", "p"],
            "round {round}"
        );
    }
    let coder = plan(
        &config,
        &at(None, MissionState::Ready, 0),
        Role::Coder,
        None,
    )
    .unwrap();
    assert_eq!(coder.args, ["sonnet", "p"]);
}

#[test]
fn a_role_without_an_entry_is_refused_naming_the_role() {
    let config = with_models("author = \"a-model\"");
    for (role, state, round) in [
        (Role::Reviewer, MissionState::Review, 0),
        (Role::Fixer, MissionState::Running, MAX_FIX_ROUNDS),
    ] {
        let found = plan(
            &config,
            &at(Some(Difficulty::Low), state, round),
            role,
            None,
        )
        .unwrap_err();
        assert!(found.why.contains("{model}"), "{found:?}");
        assert!(found.why.contains(role.as_str()), "{found:?}");
        assert!(found.why.contains("[models]"), "{found:?}");
    }
    let none = AgentConfig::parse(MODEL_ARGS).unwrap();
    let found = plan(
        &none,
        &at(Some(Difficulty::Low), MissionState::Review, 0),
        Role::Reviewer,
        None,
    )
    .unwrap_err();
    assert!(found.why.contains("reviewer"), "{found:?}");
}

#[test]
fn a_table_entry_and_a_mission_without_difficulty_is_refused_naming_the_difficulty() {
    let config = with_models(&format!("reviewer = {TABLE}\nauthor = \"a\""));
    let found = plan(
        &config,
        &at(None, MissionState::Review, 0),
        Role::Reviewer,
        None,
    )
    .unwrap_err();
    assert!(found.why.contains("difficulty"), "{found:?}");
    assert!(found.why.contains("reviewer"), "{found:?}");
    // A string entry needs no difficulty.
    let plan = plan(
        &config,
        &at(None, MissionState::Draft, 0),
        Role::Author,
        None,
    )
    .unwrap();
    assert_eq!(plan.args, ["a", "p"]);
}

// Milestone 2: which role fits which state.

fn snapshot(state: MissionState, round: u8) -> MissionSnapshot {
    MissionSnapshot {
        mission: Mission::new(MissionId::new(3), "Fit"),
        state,
        round,
        held: (state == MissionState::Held).then(|| Hold {
            from: MissionState::Review,
            round,
            reason: "the reviewer ended without moving the mission".to_owned(),
            next: "minifactory show MIS-0003".to_owned(),
        }),
        round_fixes: Vec::new(),
        merge_rounds: 0,
        merge_fix: None,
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
    for round in 0..=MAX_FIX_ROUNDS {
        turns.push((MissionState::Held, round, Turn::Held));
    }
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
        // A coder resumes its own milestones.
        let fitting = match expected {
            Turn::Agent(fitting) => Some(fitting),
            Turn::Milestones => Some(Role::Coder),
            Turn::Human | Turn::Held | Turn::Closed => None,
        };
        for role in AGENTS {
            let result = fits(&mission, role);
            if fitting == Some(role) {
                assert_eq!(result, Ok(()), "{role} on {state} round {round}");
            } else {
                let (why, fix) = result.unwrap_err();
                assert!(why.contains(state.as_str()), "{role} on {state}: {why}");
                assert!(why.contains("MIS-0003"), "{role} on {state}: {why}");
                assert!(!fix.is_empty(), "{role} on {state}");
                match fitting {
                    Some(Role::Author) => assert_eq!(fix, "minifactory mission ready MIS-0003"),
                    Some(_) => assert_eq!(fix, "minifactory run MIS-0003 --step"),
                    None => {}
                }
            }
        }
    }
}

#[test]
fn a_coder_resumes_a_running_mission_at_round_zero_and_no_one_else() {
    let mission = snapshot(MissionState::Running, 0);
    assert_eq!(fits(&mission, Role::Coder), Ok(()));
    for role in [Role::Reviewer, Role::Fixer, Role::Author] {
        let (_, fix) = fits(&mission, role).unwrap_err();
        assert_eq!(fix, "minifactory run MIS-0003 --step", "{role}");
    }
}

#[test]
fn a_coder_is_refused_on_a_running_mission_past_round_zero() {
    for round in 1..=MAX_FIX_ROUNDS {
        let (_, fix) = fits(&snapshot(MissionState::Running, round), Role::Coder).unwrap_err();
        assert_eq!(fix, "minifactory run MIS-0003 --step", "round {round}");
    }
}

#[test]
fn a_held_mission_is_refused_to_every_role_with_its_reason_and_the_release() {
    let mission = snapshot(MissionState::Held, 1);
    for role in AGENTS {
        let (why, fix) = fits(&mission, role).unwrap_err();
        assert!(
            why.contains("the reviewer ended without moving the mission"),
            "{why}"
        );
        assert!(why.contains("held"), "{why}");
        assert_eq!(
            fix, "minifactory mission release MIS-0003, then minifactory run MIS-0003",
            "{role}"
        );
    }
}

#[test]
fn a_human_role_never_fits() {
    for (state, round, _) in turns() {
        let role = Role::Human(HumanForm::Terminal);
        assert!(fits(&snapshot(state, round), role).is_err(), "{state}");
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

// MIS-0051 milestone 1: the variable that placed the configuration.

fn unix_variable(xdg_config_home: Option<&str>, home: Option<&str>) -> Option<&'static str> {
    config_variable(
        Platform::Unix,
        &ConfigVars {
            xdg_config_home: xdg_config_home.and_then(os),
            home: home.and_then(os),
            appdata: os("C:\\Users\\a\\AppData\\Roaming"),
        },
    )
}

fn windows_variable(appdata: Option<&str>) -> Option<&'static str> {
    config_variable(
        Platform::Windows,
        &ConfigVars {
            xdg_config_home: os("/home/a/.xdg"),
            home: os("/home/a"),
            appdata: appdata.and_then(os),
        },
    )
}

#[test]
fn the_variable_is_xdg_config_home_when_it_is_absolute() {
    assert_eq!(
        unix_variable(Some("/home/a/.xdg"), Some("/home/a")),
        Some("XDG_CONFIG_HOME")
    );
    assert_eq!(
        unix_variable(Some("/home/a/.xdg"), None),
        Some("XDG_CONFIG_HOME")
    );
}

#[test]
fn the_variable_is_home_when_xdg_config_home_is_unset_empty_or_relative() {
    for xdg in [None, Some(""), Some("xdg")] {
        assert_eq!(unix_variable(xdg, Some("/home/a")), Some("HOME"), "{xdg:?}");
    }
}

#[test]
fn there_is_no_variable_when_neither_is_absolute() {
    for xdg in [None, Some(""), Some("xdg")] {
        for home in [None, Some(""), Some("home/a")] {
            assert_eq!(unix_variable(xdg, home), None, "{xdg:?} {home:?}");
        }
    }
}

#[test]
fn the_variable_is_appdata_on_windows_when_it_is_absolute() {
    for appdata in ["C:\\Users\\a\\AppData\\Roaming", "\\\\server\\share"] {
        assert_eq!(
            windows_variable(Some(appdata)),
            Some("APPDATA"),
            "{appdata}"
        );
    }
    for appdata in [None, Some(""), Some("AppData\\Roaming"), Some("/home/a")] {
        assert_eq!(windows_variable(appdata), None, "{appdata:?}");
    }
}

#[test]
fn the_variable_is_none_exactly_when_the_location_fails() {
    let values = [None, Some(""), Some("rel"), Some("/abs")];
    for xdg in values {
        for home in values {
            assert_eq!(
                unix_variable(xdg, home).is_none(),
                unix(xdg, home).is_err(),
                "{xdg:?} {home:?}"
            );
        }
    }
    let appdata = [
        None,
        Some(""),
        Some("rel"),
        Some("/abs"),
        Some("C:\\a"),
        Some("\\\\s\\h"),
    ];
    for value in appdata {
        assert_eq!(
            windows_variable(value).is_none(),
            windows(value).is_err(),
            "{value:?}"
        );
    }
}

// MIS-0021 milestone 1: the session's lifecycle.

const NOW: u64 = 1_800_000_000;

fn mis(number: u32) -> MissionId {
    format!("MIS-{number:04}").parse().unwrap()
}

/// A session of `role` on `mission`, started an hour before `NOW`, whose last heartbeat
/// was `silent` seconds before `NOW`, with an interval of 60 seconds.
fn session_of(number: u32, mission: MissionId, role: Role, silent: u64) -> Session {
    let id: SessionId = format!("SES-{number:04}").parse().unwrap();
    let mut session = Session::start(
        id,
        mission,
        role,
        format!("host-{number}"),
        Timestamp::from_unix_seconds(NOW - 3_600),
        60,
    )
    .unwrap();
    session.last_heartbeat = Timestamp::from_unix_seconds(NOW - silent);
    session
}

fn now() -> Timestamp {
    Timestamp::from_unix_seconds(NOW)
}

fn ses(number: u32) -> SessionId {
    format!("SES-{number:04}").parse().unwrap()
}

#[test]
fn a_running_session_of_the_role_refuses_the_launch() {
    let sessions = [
        session_of(1, mis(1), Role::Coder, 30),
        session_of(2, mis(1), Role::Coder, 10),
    ];
    assert_eq!(
        launch(&sessions, mis(1), Role::Coder, now()),
        Launch::Refused {
            running: ses(1),
            host: "host-1".to_owned(),
            started_at: Timestamp::from_unix_seconds(NOW - 3_600),
        }
    );
    // One second before three intervals is still running.
    let sessions = [session_of(3, mis(1), Role::Reviewer, 179)];
    assert!(matches!(
        launch(&sessions, mis(1), Role::Reviewer, now()),
        Launch::Refused { running, .. } if running == ses(3)
    ));
}

#[test]
fn a_role_with_no_running_session_may_launch() {
    let allowed = Launch::Allowed { lost: Vec::new() };
    assert_eq!(launch(&[], mis(1), Role::Coder, now()), allowed);
    let mut ended = session_of(3, mis(1), Role::Coder, 10);
    ended.end = Some(SessionEnd::Ended {
        at: now(),
        how: Ending::Exited { code: 0 },
    });
    let mut lost = session_of(4, mis(1), Role::Coder, 10);
    lost.end = Some(SessionEnd::Lost { at: now() });
    let others = [
        session_of(1, mis(1), Role::Reviewer, 10),
        session_of(2, mis(2), Role::Coder, 10),
        ended,
        lost,
    ];
    for role in AGENTS {
        let expected = if role == Role::Reviewer {
            Launch::Refused {
                running: ses(1),
                host: "host-1".to_owned(),
                started_at: Timestamp::from_unix_seconds(NOW - 3_600),
            }
        } else {
            allowed.clone()
        };
        assert_eq!(launch(&others, mis(1), role, now()), expected, "{role}");
    }
    // The coder of MIS-0002 runs; MIS-0003 has none.
    assert_eq!(launch(&others, mis(3), Role::Coder, now()), allowed);
}

#[test]
fn stale_sessions_are_recorded_lost_and_do_not_block() {
    let sessions = [
        session_of(1, mis(1), Role::Coder, 180),
        session_of(2, mis(1), Role::Fixer, 10_000),
        session_of(3, mis(1), Role::Coder, 10_000),
        session_of(4, mis(2), Role::Coder, 10_000),
    ];
    assert_eq!(
        launch(&sessions, mis(1), Role::Coder, now()),
        Launch::Allowed {
            lost: vec![ses(1), ses(3)]
        }
    );
    assert_eq!(
        launch(&sessions[..1], mis(1), Role::Coder, now()),
        Launch::Allowed { lost: vec![ses(1)] }
    );
}

#[test]
fn a_running_session_refuses_even_beside_a_stale_one() {
    let sessions = [
        session_of(1, mis(1), Role::Coder, 10_000),
        session_of(2, mis(1), Role::Coder, 5),
    ];
    assert!(matches!(
        launch(&sessions, mis(1), Role::Coder, now()),
        Launch::Refused { running, .. } if running == ses(2)
    ));
}

fn with_heartbeat(line: &str) -> String {
    format!("command = [\"agent\"]\nprompt = \"p\"\n{line}\n")
}

#[test]
fn heartbeat_seconds_is_read_with_its_default() {
    assert_eq!(config().heartbeat_seconds.get(), 300);
    assert_eq!(DEFAULT_HEARTBEAT.get(), 300);
    for seconds in [1_u64, 300, 86_400] {
        let read =
            AgentConfig::parse(&with_heartbeat(&format!("heartbeat_seconds = {seconds}"))).unwrap();
        assert_eq!(read.heartbeat_seconds.get(), seconds);
    }
}

#[test]
fn a_heartbeat_seconds_that_is_not_a_positive_integer_is_named() {
    for value in ["0", "-1", "1.5", "\"60\"", "true", "[]"] {
        let found = issue(&with_heartbeat(&format!("heartbeat_seconds = {value}")));
        assert_eq!(
            found.key.as_deref(),
            Some("heartbeat_seconds"),
            "{value}: {found:?}"
        );
        assert!(found.why.contains("positive"), "{value}: {found:?}");
    }
}

#[test]
fn a_heartbeat_is_due_once_the_interval_has_passed() {
    let last = Instant::now();
    let interval = Duration::from_secs(60);
    assert_eq!(next_heartbeat(last, interval), last.checked_add(interval));
    assert!(!heartbeat_due(last, interval, last));
    assert!(!heartbeat_due(
        last,
        interval,
        last + Duration::from_secs(59)
    ));
    assert!(heartbeat_due(last, interval, last + interval));
    assert!(heartbeat_due(
        last,
        interval,
        last + Duration::from_secs(61)
    ));
    // An interval the clock cannot hold is never due, rather than at once.
    assert_eq!(next_heartbeat(last, Duration::MAX), None);
    assert!(!heartbeat_due(last, Duration::MAX, last + interval));
}

#[cfg(unix)]
#[test]
fn each_way_run_ends_gives_its_ending() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    let exited = |code: i32| Ended::Exited(ExitStatus::from_raw(code << 8));
    assert_eq!(ending(exited(0)), Ending::Exited { code: 0 });
    assert_eq!(ending(exited(3)), Ending::Exited { code: 3 });
    // Ended by TERM: 128 and the signal, as run itself exits.
    assert_eq!(
        ending(Ended::Exited(ExitStatus::from_raw(15))),
        Ending::Exited { code: 143 }
    );
    assert_eq!(ending(Ended::TimedOut), Ending::TimedOut);
    assert_eq!(
        ending(Ended::Interrupted(ExitStatus::from_raw(9 << 8))),
        Ending::Interrupted
    );
    assert_eq!(
        ending(Ended::Interrupted(ExitStatus::from_raw(15))),
        Ending::Interrupted
    );
}

#[test]
fn the_host_is_the_name_given_or_unknown() {
    assert_eq!(host_name(Some("laptop")), "laptop");
    assert_eq!(host_name(Some(" ci-runner\n")), "ci-runner");
    for absent in [None, Some(""), Some("  ")] {
        assert_eq!(host_name(absent), "unknown", "{absent:?}");
    }
}

// MIS-0025 milestone 1: a session that asked ends waiting.

/// A question asked by `session` on MIS-0001, answered or not.
fn question_of(number: u32, session: SessionId, answered: bool) -> Question {
    let mut question = Question::ask(
        format!("QST-{number:04}").parse().unwrap(),
        mis(1),
        session,
        Role::Coder,
        "Which name?",
        Vec::new(),
        Timestamp::from_unix_seconds(NOW - 60),
    )
    .unwrap();
    if answered {
        question.answer = Some(minifactory_model::Answer {
            text: "This one".to_owned(),
            at: Timestamp::from_unix_seconds(NOW - 30),
        });
    }
    question
}

#[cfg(unix)]
#[test]
fn the_end_is_waiting_only_for_an_agent_that_exited_with_an_open_question() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    let exited = |code: i32| Ended::Exited(ExitStatus::from_raw(code << 8));
    let open = [question_of(1, ses(1), false)];
    let answered = [question_of(1, ses(1), true)];
    let other = [question_of(1, ses(2), false)];
    // Exited with an open question of this session: waiting, whatever its code.
    assert_eq!(session_ending(exited(0), ses(1), &open), Ending::Waiting);
    assert_eq!(session_ending(exited(3), ses(1), &open), Ending::Waiting);
    assert_eq!(
        session_ending(Ended::Exited(ExitStatus::from_raw(15)), ses(1), &open),
        Ending::Waiting
    );
    // Exited without one.
    assert_eq!(
        session_ending(exited(0), ses(1), &[]),
        Ending::Exited { code: 0 }
    );
    assert_eq!(
        session_ending(exited(3), ses(1), &answered),
        Ending::Exited { code: 3 }
    );
    assert_eq!(
        session_ending(exited(0), ses(1), &other),
        Ending::Exited { code: 0 }
    );
    // A timeout or an interrupt says what happened, even after a question.
    assert_eq!(
        session_ending(Ended::TimedOut, ses(1), &open),
        Ending::TimedOut
    );
    assert_eq!(
        session_ending(Ended::Interrupted(ExitStatus::from_raw(15)), ses(1), &open),
        Ending::Interrupted
    );
}

// MIS-0080 milestone 3: only a blocking question stops anything.

/// `question` as a non-blocking one: asked at the same mission by the same session.
fn non_blocking(mut question: Question) -> Question {
    question.blocking = false;
    question
}

#[cfg(unix)]
#[test]
fn the_end_is_waiting_only_for_an_open_blocking_question_of_the_session() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    let exited = |code: i32| Ended::Exited(ExitStatus::from_raw(code << 8));
    let blocking = question_of(1, ses(1), false);
    let free = non_blocking(question_of(2, ses(1), false));
    // Only a non-blocking question is open: the session exited, it does not wait.
    for code in [0, 3] {
        assert_eq!(
            session_ending(exited(code), ses(1), std::slice::from_ref(&free)),
            Ending::Exited { code },
            "{code}"
        );
    }
    // Both, in either order: waiting.
    for both in [
        [blocking.clone(), free.clone()],
        [free.clone(), blocking.clone()],
    ] {
        assert_eq!(session_ending(exited(0), ses(1), &both), Ending::Waiting);
    }
    // The blocking one answered, the non-blocking one open: not waiting.
    let mut answered = blocking.clone();
    answered.answer = question_of(1, ses(1), true).answer;
    assert_eq!(
        session_ending(exited(0), ses(1), &[answered, free.clone()]),
        Ending::Exited { code: 0 }
    );
    // A blocking question of another session does not make this one wait.
    let other = question_of(3, ses(2), false);
    assert_eq!(
        session_ending(exited(0), ses(1), &[other, free]),
        Ending::Exited { code: 0 }
    );
    // A timeout or an interrupt still says what happened.
    assert_eq!(
        session_ending(Ended::TimedOut, ses(1), &[blocking]),
        Ending::TimedOut
    );
}

#[test]
fn a_role_waits_on_a_blocking_question_only() {
    let asked = |number: u32, seconds: u64, blocking: bool| {
        let mut question = question_of(number, ses(1), false);
        question.asked_at = Timestamp::from_unix_seconds(NOW - seconds);
        question.blocking = blocking;
        question
    };
    let id = |question: Option<&Question>| question.map(|question| question.id.to_string());
    // The non-blocking one is older: it is passed over.
    let both = [asked(1, 500, false), asked(2, 100, true)];
    assert_eq!(
        id(waiting_on(&both, mis(1), Role::Coder)),
        Some("QST-0002".to_owned())
    );
    // Only non-blocking questions on the mission and role: nothing to wait on.
    let free = [asked(1, 500, false), asked(2, 100, false)];
    assert_eq!(id(waiting_on(&free, mis(1), Role::Coder)), None);
    // A question at the project belongs to no mission: it stops no role.
    let mut project = asked(3, 900, false);
    project.mission = None;
    assert_eq!(id(waiting_on(&[project], mis(1), Role::Coder)), None);
}

#[test]
fn the_answers_name_the_blocking_questions_of_the_waiting_session_only() {
    let mut waited = session_of(1, mis(1), Role::Coder, 0);
    waited.started_at = Timestamp::from_unix_seconds(NOW - 100);
    waited.end = Some(SessionEnd::Ended {
        at: now(),
        how: Ending::Waiting,
    });
    let questions = [
        question_of(1, ses(1), true),
        non_blocking(question_of(2, ses(1), true)),
        question_of(3, ses(1), true),
        non_blocking(question_of(4, ses(1), false)),
    ];
    assert_eq!(
        answers(&[waited.clone()], &questions, mis(1), Role::Coder),
        Some("QST-0001 QST-0003".to_owned())
    );
    // No blocking question left to name: none, not an empty variable.
    let free = [non_blocking(question_of(2, ses(1), true))];
    assert_eq!(answers(&[waited], &free, mis(1), Role::Coder), None);
}

// MIS-0025 milestone 2: the role waits on its oldest open question.

#[test]
fn a_role_waits_on_its_oldest_open_question_on_its_mission() {
    let asked = |number: u32, mission: MissionId, role: Role, seconds: u64| {
        let mut question = question_of(number, ses(1), false);
        question.mission = Some(mission);
        question.role = role;
        question.asked_at = Timestamp::from_unix_seconds(NOW - seconds);
        question
    };
    // QST-0002 was asked before QST-0001; QST-0003 is answered; the others are another
    // role's or another mission's.
    let mut answered = asked(3, mis(1), Role::Coder, 500);
    answered.answer = question_of(3, ses(1), true).answer;
    let questions = [
        asked(1, mis(1), Role::Coder, 100),
        asked(2, mis(1), Role::Coder, 200),
        answered,
        asked(4, mis(1), Role::Reviewer, 900),
        asked(5, mis(2), Role::Coder, 900),
    ];
    let id = |question: Option<&Question>| question.map(|question| question.id.to_string());
    assert_eq!(
        id(waiting_on(&questions, mis(1), Role::Coder)),
        Some("QST-0002".to_owned())
    );
    assert_eq!(
        id(waiting_on(&questions, mis(1), Role::Reviewer)),
        Some("QST-0004".to_owned())
    );
    assert_eq!(id(waiting_on(&questions, mis(1), Role::Fixer)), None);
    assert_eq!(id(waiting_on(&questions[..3], mis(2), Role::Coder)), None);
    // Asked in the same second: the lower identifier first.
    let same = [
        asked(7, mis(1), Role::Coder, 100),
        asked(6, mis(1), Role::Coder, 100),
    ];
    assert_eq!(
        id(waiting_on(&same, mis(1), Role::Coder)),
        Some("QST-0006".to_owned())
    );
}

// MIS-0025 milestone 3: the answers of the role's previous session.

#[test]
fn the_answers_are_those_of_the_previous_session_when_it_waited() {
    let ended = |number: u32, role: Role, started: u64, how: Ending| {
        let mut session = session_of(number, mis(1), role, 0);
        session.started_at = Timestamp::from_unix_seconds(NOW - started);
        session.end = Some(SessionEnd::Ended { at: now(), how });
        session
    };
    let exited = Ending::Exited { code: 0 };
    let questions = [
        question_of(3, ses(2), true),
        question_of(1, ses(2), true),
        question_of(2, ses(1), true),
    ];
    // SES-0002 is the coder's latest and waited: its questions, in identifier order.
    let waited = [
        ended(1, Role::Coder, 900, exited),
        ended(2, Role::Coder, 100, Ending::Waiting),
        ended(3, Role::Reviewer, 10, exited),
    ];
    assert_eq!(
        answers(&waited, &questions, mis(1), Role::Coder),
        Some("QST-0001 QST-0003".to_owned())
    );
    assert_eq!(answers(&waited, &questions, mis(1), Role::Reviewer), None);
    assert_eq!(answers(&waited, &questions, mis(2), Role::Coder), None);
    // A waiting session followed by one that exited: none.
    let after = [
        ended(2, Role::Coder, 900, Ending::Waiting),
        ended(4, Role::Coder, 100, exited),
    ];
    assert_eq!(answers(&after, &questions, mis(1), Role::Coder), None);
    // Started in the same second: the higher identifier is the later.
    let same = [
        ended(2, Role::Coder, 100, Ending::Waiting),
        ended(4, Role::Coder, 100, exited),
    ];
    assert_eq!(answers(&same, &questions, mis(1), Role::Coder), None);
    for how in [Ending::TimedOut, Ending::Interrupted] {
        let stopped = [ended(2, Role::Coder, 100, how)];
        assert_eq!(answers(&stopped, &questions, mis(1), Role::Coder), None);
    }
    assert_eq!(answers(&[], &questions, mis(1), Role::Coder), None);
}

// MIS-0028: the answers wait for a session whose agent ran.

#[test]
fn the_answers_skip_sessions_whose_agent_did_not_run_to_its_own_end() {
    let ended = |number: u32, started: u64, end: SessionEnd| {
        let mut session = session_of(number, mis(1), Role::Coder, 0);
        session.started_at = Timestamp::from_unix_seconds(NOW - started);
        session.end = Some(end);
        session
    };
    let how = |how: Ending| SessionEnd::Ended { at: now(), how };
    let waiting = |number: u32, started: u64| ended(number, started, how(Ending::Waiting));
    let questions = [question_of(1, ses(1), true), question_of(2, ses(1), true)];
    let want = Some("QST-0001 QST-0002".to_owned());
    let of = |sessions: &[Session]| answers(sessions, &questions, mis(1), Role::Coder);

    // Waiting then failed.
    assert_eq!(
        of(&[waiting(1, 900), ended(2, 800, how(Ending::Failed))]),
        want
    );
    // Waiting then timed out then interrupted.
    assert_eq!(
        of(&[
            waiting(1, 900),
            ended(2, 800, how(Ending::TimedOut)),
            ended(3, 700, how(Ending::Interrupted)),
        ]),
        want
    );
    // Waiting then lost.
    assert_eq!(
        of(&[
            waiting(1, 900),
            ended(2, 800, SessionEnd::Lost { at: now() })
        ]),
        want
    );
    // Waiting then exited on its own: none.
    assert_eq!(
        of(&[
            waiting(1, 900),
            ended(2, 800, how(Ending::Exited { code: 0 }))
        ]),
        None
    );
    // Waiting, a failure, then exited: none.
    assert_eq!(
        of(&[
            waiting(1, 900),
            ended(2, 800, how(Ending::Failed)),
            ended(3, 700, how(Ending::Exited { code: 1 })),
        ]),
        None
    );
    // Waiting then a session still running: none.
    let mut running = session_of(2, mis(1), Role::Coder, 0);
    running.started_at = Timestamp::from_unix_seconds(NOW - 800);
    assert_eq!(of(&[waiting(1, 900), running]), None);
    // Waiting alone.
    assert_eq!(of(&[waiting(1, 900)]), want);
    // Only sessions that did not run: none.
    assert_eq!(of(&[ended(2, 800, how(Ending::Failed))]), None);
    // No session.
    assert_eq!(of(&[]), None);
}

// MIS-0064: a merge round is the coder's turn, whatever the round of fix.

fn merging(round: u8) -> MissionSnapshot {
    MissionSnapshot {
        merge_rounds: 1,
        merge_fix: Some(minifactory_model::FixId::new(1)),
        ..snapshot(MissionState::Running, round)
    }
}

#[test]
fn a_merge_round_is_the_coders_turn_at_every_round_and_never_the_fixers() {
    for round in 0..=MAX_FIX_ROUNDS {
        let mission = merging(round);
        assert_eq!(turn(&mission), Turn::Agent(Role::Coder), "round {round}");
        assert_eq!(fits(&mission, Role::Coder), Ok(()), "round {round}");
        let (why, fix) = fits(&mission, Role::Fixer).unwrap_err();
        assert!(why.contains("the coder's"), "{why}");
        assert!(fix.contains("minifactory run MIS-0003 --step"), "{fix}");
    }
}

#[test]
fn the_coder_of_a_merge_round_runs_on_the_missions_model_even_at_the_last_round() {
    let mission = MissionSnapshot {
        merge_rounds: 1,
        merge_fix: Some(minifactory_model::FixId::new(1)),
        ..filled(
            1,
            Lane::Full,
            Difficulty::Medium,
            "sonnet",
            MissionState::Running,
            MAX_FIX_ROUNDS,
        )
    };
    assert_eq!(
        model_of(&Models::default(), &mission, Role::Coder),
        Ok("sonnet".to_owned())
    );
}

// DEC-0045: the agent session id.

const RESUME_TEXT: &str = r#"
command = ["agent", "--session-id", "{agent_session}"]
resume = ["agent", "--resume", "{agent_session}"]
prompt = "{role} of {mission}, session {agent_session}"
"#;

#[test]
fn the_agent_session_is_a_placeholder_of_the_command_and_the_prompt() {
    let id = uuid(1);
    let config = AgentConfig::parse(&RESUME_TEXT.replace("resume = ", "# resume = ")).unwrap();
    let plan = super::plan(
        &config,
        &bare(1),
        Role::Coder,
        None,
        &Launching::Fresh(id.clone()),
    )
    .unwrap();
    assert_eq!(
        plan.args,
        [
            "--session-id".to_owned(),
            id.to_string(),
            format!("coder of MIS-0001, session {id}")
        ]
    );
}

#[test]
fn the_agent_session_is_a_placeholder_of_resume() {
    let earlier = uuid(2);
    let config = AgentConfig::parse(RESUME_TEXT).unwrap();
    let plan = super::plan(
        &config,
        &bare(1),
        Role::Coder,
        None,
        &Launching::Resume(earlier.clone()),
    )
    .unwrap();
    assert_eq!(plan.program, "agent");
    assert_eq!(
        plan.args,
        [
            "--resume".to_owned(),
            earlier.to_string(),
            format!("coder of MIS-0001, session {earlier}")
        ]
    );
}

#[test]
fn the_list_of_placeholders_names_the_agent_session() {
    let config = AgentConfig::parse("command = [\"agent\"]\nprompt = \"{nonsense}\"\n").unwrap();
    let found = plan(&config, &bare(1), Role::Coder, None).unwrap_err();
    assert!(found.why.contains("{agent_session}"), "{found:?}");
    assert!(CONFIG_FORMAT.contains("{agent_session}"));
    let config =
        AgentConfig::parse("command = [\"agent\", \"{nonsense}\"]\nprompt = \"p\"\n").unwrap();
    let found = plan(&config, &bare(1), Role::Coder, None).unwrap_err();
    assert_eq!(found.key.as_deref(), Some("command"));
    assert!(found.why.contains("{agent_session}"), "{found:?}");
}

// DEC-0045: `resume` in agent.toml.

#[test]
fn a_config_has_no_resume_unless_it_says_so() {
    assert_eq!(config().resume, None);
}

#[test]
fn a_config_reads_resume_as_a_list_like_the_command() {
    let config = AgentConfig::parse(RESUME_TEXT).unwrap();
    assert_eq!(
        config.resume,
        Some(vec![
            "agent".to_owned(),
            "--resume".to_owned(),
            "{agent_session}".to_owned()
        ])
    );
    assert_eq!(config.command.first().map(String::as_str), Some("agent"));
}

#[test]
fn a_resume_that_is_not_a_command_names_the_key() {
    for (resume, why) in [
        ("\"agent --resume\"", "must be a list of strings"),
        ("3", "must be a list of strings"),
        ("[\"agent\", 3]", "must hold only strings"),
        ("[]", "must start with the program"),
        ("[\"  \", \"--resume\"]", "must start with the program"),
    ] {
        let found = issue(&format!(
            "command = [\"agent\"]\nresume = {resume}\nprompt = \"p\"\n"
        ));
        assert_eq!(found.key.as_deref(), Some("resume"), "{resume}: {found:?}");
        assert!(found.why.contains(why), "{resume}: {found:?}");
    }
}

#[test]
fn the_unknown_key_message_lists_resume() {
    let found = issue("command = [\"agent\"]\nprompt = \"p\"\nresum = [\"a\"]\n");
    assert_eq!(found.key.as_deref(), Some("resum"));
    assert!(found.why.contains("resume"), "{found:?}");
}

#[test]
fn an_unknown_placeholder_in_resume_is_found_when_it_is_used() {
    let config = AgentConfig::parse(
        "command = [\"agent\"]\nresume = [\"agent\", \"{nonsense}\"]\nprompt = \"p\"\n",
    )
    .unwrap();
    let found = super::plan(
        &config,
        &bare(1),
        Role::Coder,
        None,
        &Launching::Resume(uuid(2)),
    )
    .unwrap_err();
    assert_eq!(found.key.as_deref(), Some("resume"), "{found:?}");
    assert!(found.why.contains("{nonsense}"), "{found:?}");
}

// DEC-0045: when to resume.

fn coder_session(number: u32, host: &str, started: u64, agent: Option<AgentSessionId>) -> Session {
    let session = Session::start(
        SessionId::new(number),
        MissionId::new(1),
        Role::Coder,
        host,
        Timestamp::from_unix_seconds(started),
        300,
    )
    .unwrap();
    match agent {
        Some(id) => session.with_agent_session(id, None),
        None => session,
    }
}

fn running_at(round: u8, merge: bool) -> MissionSnapshot {
    let mut mission = filled(
        1,
        Lane::Full,
        Difficulty::High,
        "sonnet",
        MissionState::Running,
        round,
    );
    if merge {
        mission.merge_fix = Some(minifactory_model::FixId::new(1));
    }
    mission
}

fn resumable_config() -> AgentConfig {
    AgentConfig::parse(RESUME_TEXT).unwrap()
}

fn here() -> Vec<Session> {
    vec![coder_session(1, "box", 100, Some(uuid(9)))]
}

#[test]
fn resume_holds_when_every_condition_does() {
    let config = resumable_config();
    for (mission, role) in [
        (running_at(0, false), Role::Coder),
        (running_at(0, true), Role::Coder),
        (running_at(1, true), Role::Coder),
        (running_at(1, false), Role::Fixer),
        (running_at(2, false), Role::Fixer),
    ] {
        assert_eq!(
            resumable(&config, &mission, role, &here(), "box"),
            Some(uuid(9)),
            "{role} at round {} {:?}",
            mission.round,
            mission.merge_fix
        );
    }
}

#[test]
fn no_resume_when_the_configuration_has_none() {
    assert_eq!(
        resumable(
            &config(),
            &running_at(0, false),
            Role::Coder,
            &here(),
            "box"
        ),
        None
    );
}

#[test]
fn no_resume_for_a_role_that_is_not_the_coder_called_back() {
    let config = resumable_config();
    for (mission, role) in [
        (running_at(0, false), Role::Author),
        (running_at(0, false), Role::Reviewer),
        (running_at(0, false), Role::Fixer),
        (running_at(MAX_FIX_ROUNDS, false), Role::Fixer),
        (running_at(1, false), Role::Coder),
        (running_at(0, false), Role::Human(HumanForm::Terminal)),
    ] {
        assert_eq!(
            resumable(&config, &mission, role, &here(), "box"),
            None,
            "{role} at round {}",
            mission.round
        );
    }
}

#[test]
fn no_resume_when_the_mission_is_not_where_a_coder_is_called_back() {
    let config = resumable_config();
    for state in [
        MissionState::Draft,
        MissionState::Ready,
        MissionState::Review,
        MissionState::Problem,
        MissionState::Held,
        MissionState::Done,
        MissionState::Abandoned,
    ] {
        let mission = filled(1, Lane::Full, Difficulty::High, "sonnet", state, 0);
        for role in AGENTS {
            assert_eq!(
                resumable(&config, &mission, role, &here(), "box"),
                None,
                "{role} on {state:?}"
            );
        }
    }
}

#[test]
fn no_resume_without_an_earlier_coder_session() {
    let config = resumable_config();
    let mission = running_at(0, false);
    assert_eq!(resumable(&config, &mission, Role::Coder, &[], "box"), None);
    let mut other_role = coder_session(1, "box", 100, Some(uuid(9)));
    other_role.role = Role::Reviewer;
    let mut other_mission = coder_session(2, "box", 100, Some(uuid(9)));
    other_mission.mission = Some(MissionId::new(2));
    assert_eq!(
        resumable(
            &config,
            &mission,
            Role::Coder,
            &[other_role, other_mission],
            "box"
        ),
        None
    );
}

#[test]
fn the_latest_session_that_recorded_an_id_is_the_one_resumed() {
    let config = resumable_config();
    let sessions = vec![
        coder_session(1, "box", 100, Some(uuid(9))),
        coder_session(2, "box", 200, None),
    ];
    assert_eq!(
        resumable(
            &config,
            &running_at(0, false),
            Role::Coder,
            &sessions,
            "box"
        ),
        Some(uuid(9))
    );
    let none = vec![coder_session(1, "box", 100, None)];
    assert_eq!(
        resumable(&config, &running_at(0, false), Role::Coder, &none, "box"),
        None
    );
}

fn lineage_session(
    number: u32,
    role: Role,
    started: u64,
    agent: Option<AgentSessionId>,
    resumed: Option<AgentSessionId>,
) -> Session {
    let session = Session::start(
        SessionId::new(number),
        MissionId::new(1),
        role,
        "box",
        Timestamp::from_unix_seconds(started),
        300,
    )
    .unwrap();
    match agent {
        Some(id) => session.with_agent_session(id, resumed),
        None => session,
    }
}

#[test]
fn a_fixer_session_of_round_one_or_two_is_the_latest_of_the_lineage() {
    let config = resumable_config();
    // The coder, then a fresh fallback fixer of round 1 (it resumed nothing).
    let sessions = vec![
        coder_session(1, "box", 100, Some(uuid(9))),
        lineage_session(2, Role::Fixer, 200, Some(uuid(8)), None),
    ];
    for (mission, role) in [
        (running_at(1, false), Role::Fixer),
        (running_at(2, false), Role::Fixer),
        (running_at(1, true), Role::Coder),
    ] {
        assert_eq!(
            resumable(&config, &mission, role, &sessions, "box"),
            Some(uuid(8)),
            "{role} at round {}",
            mission.round
        );
    }
}

#[test]
fn a_resumed_fixer_session_keeps_the_lineage_id() {
    let config = resumable_config();
    let sessions = vec![
        coder_session(1, "box", 100, Some(uuid(9))),
        lineage_session(2, Role::Fixer, 200, Some(uuid(9)), Some(uuid(9))),
    ];
    assert_eq!(
        resumable(
            &config,
            &running_at(2, false),
            Role::Fixer,
            &sessions,
            "box"
        ),
        Some(uuid(9))
    );
}

#[test]
fn sessions_of_other_roles_are_not_in_the_lineage() {
    let config = resumable_config();
    let sessions = vec![
        coder_session(1, "box", 100, Some(uuid(9))),
        lineage_session(2, Role::Reviewer, 200, Some(uuid(7)), None),
        lineage_session(3, Role::Author, 300, Some(uuid(6)), None),
    ];
    assert_eq!(
        resumable(
            &config,
            &running_at(0, false),
            Role::Coder,
            &sessions,
            "box"
        ),
        Some(uuid(9))
    );
}

#[test]
fn a_merge_round_after_the_last_round_resumes_the_session_before_the_last_fixer() {
    let config = resumable_config();
    // The round-3 fixer starts fresh by design; its session holds no earlier work.
    let sessions = vec![
        coder_session(1, "box", 100, Some(uuid(9))),
        lineage_session(2, Role::Fixer, 200, Some(uuid(9)), Some(uuid(9))),
        lineage_session(3, Role::Fixer, 300, Some(uuid(7)), None),
    ];
    assert_eq!(
        resumable(
            &config,
            &running_at(MAX_FIX_ROUNDS, true),
            Role::Coder,
            &sessions,
            "box"
        ),
        Some(uuid(9))
    );
}

#[test]
fn a_merge_round_after_round_three_resumes_a_fresh_fallback_of_round_two_that_recorded_it() {
    let config = resumable_config();
    // The fixer of round 2 fell back to a fresh launch (it resumed nothing) and recorded
    // its round; the round-3 fixer started fresh by design and recorded round 3.
    let sessions = vec![
        coder_session(1, "box", 100, Some(uuid(9))),
        lineage_session(2, Role::Fixer, 200, Some(uuid(8)), None).with_round(2),
        lineage_session(3, Role::Fixer, 300, Some(uuid(7)), None).with_round(MAX_FIX_ROUNDS),
    ];
    assert_eq!(
        resumable(
            &config,
            &running_at(MAX_FIX_ROUNDS, true),
            Role::Coder,
            &sessions,
            "box"
        ),
        Some(uuid(8))
    );
}

#[test]
fn a_fixer_session_is_counted_by_its_recorded_round_not_by_whether_it_resumed() {
    let fresh = |round| lineage_session(2, Role::Fixer, 200, Some(uuid(8)), None).with_round(round);
    let resumed = |round| {
        lineage_session(2, Role::Fixer, 200, Some(uuid(8)), Some(uuid(9))).with_round(round)
    };
    for round in [0, 1, 2] {
        assert!(
            in_lineage(&fresh(round), MAX_FIX_ROUNDS),
            "fresh, round {round}"
        );
        assert!(
            in_lineage(&resumed(round), MAX_FIX_ROUNDS),
            "resumed, round {round}"
        );
    }
    assert!(!in_lineage(&fresh(MAX_FIX_ROUNDS), MAX_FIX_ROUNDS));
    assert!(!in_lineage(&resumed(MAX_FIX_ROUNDS), MAX_FIX_ROUNDS));
}

#[test]
fn a_session_with_no_round_keeps_the_guess_of_the_round_asked() {
    let fresh = lineage_session(2, Role::Fixer, 200, Some(uuid(8)), None);
    let resumed = lineage_session(2, Role::Fixer, 200, Some(uuid(8)), Some(uuid(9)));
    assert!(in_lineage(&fresh, 2));
    assert!(!in_lineage(&fresh, MAX_FIX_ROUNDS));
    assert!(in_lineage(&resumed, MAX_FIX_ROUNDS));
}

#[test]
fn the_deadline_leaves_nothing_at_or_past_it() {
    let now = std::time::Instant::now();
    let later = now + std::time::Duration::from_secs(5);
    assert!(time_left(None, now));
    assert!(time_left(Some(later), now));
    assert!(!time_left(Some(now), now));
    assert!(!time_left(Some(now), later));
}

#[test]
fn no_resume_when_the_last_coder_session_ran_on_another_host() {
    let config = resumable_config();
    let sessions = vec![
        coder_session(1, "box", 100, Some(uuid(9))),
        coder_session(2, "laptop", 200, Some(uuid(8))),
    ];
    assert_eq!(
        resumable(
            &config,
            &running_at(0, false),
            Role::Coder,
            &sessions,
            "box"
        ),
        None
    );
    assert_eq!(
        resumable(
            &config,
            &running_at(0, false),
            Role::Coder,
            &sessions,
            "laptop"
        ),
        Some(uuid(8))
    );
}

#[test]
fn the_last_coder_session_is_the_one_that_started_last() {
    let config = resumable_config();
    let sessions = vec![
        coder_session(2, "box", 200, Some(uuid(8))),
        coder_session(1, "box", 100, Some(uuid(9))),
    ];
    assert_eq!(
        resumable(
            &config,
            &running_at(0, false),
            Role::Coder,
            &sessions,
            "box"
        ),
        Some(uuid(8))
    );
}

// MIS-0115 milestone 3 (NB-0095): one warning per drive and kind of cause.

fn drive(number: u32) -> DriveId {
    format!("DRV-{number:04}").parse().unwrap()
}

#[test]
fn a_save_refused_again_for_the_same_kind_of_cause_warns_once() {
    let mut warned = SaveWarned::default();
    let content = SaveCause::Save(crate::drive::SaveClass::Content);
    // Two scans, two file lists: the class is the same, the text is not.
    assert!(warned.first(drive(2), content));
    assert!(!warned.first(drive(2), content));
    assert!(!warned.first(drive(2), content));
}

#[test]
fn a_refusal_of_another_class_or_of_another_drive_warns_again() {
    use crate::drive::SaveClass;
    let mut warned = SaveWarned::default();
    assert!(warned.first(drive(2), SaveCause::Save(SaveClass::Content)));
    assert!(warned.first(drive(2), SaveCause::Save(SaveClass::Moved)));
    assert!(warned.first(drive(2), SaveCause::Listing));
    assert!(warned.first(drive(2), SaveCause::Writer));
    assert!(warned.first(drive(3), SaveCause::Save(SaveClass::Content)));
    // Each is now known.
    assert!(!warned.first(drive(2), SaveCause::Save(SaveClass::Moved)));
    assert!(!warned.first(drive(2), SaveCause::Listing));
    assert!(!warned.first(drive(3), SaveCause::Save(SaveClass::Content)));
}

#[test]
fn a_refusal_after_a_save_that_succeeded_is_new() {
    let mut warned = SaveWarned::default();
    let content = SaveCause::Save(crate::drive::SaveClass::Content);
    assert!(warned.first(drive(2), content));
    assert!(warned.first(drive(3), content));
    warned.saved(drive(2));
    assert!(warned.first(drive(2), content), "drive 2 saved in between");
    assert!(!warned.first(drive(3), content), "drive 3 did not");
}

// MIS-0122 milestone 2: whether `run` could launch each role now.

mod readiness {
    use super::*;

    const ROLES: [Role; 5] = [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Steward,
    ];

    /// A repository, and a folder outside it for the configuration.
    struct Place {
        repo: tempfile::TempDir,
        outside: tempfile::TempDir,
    }

    impl Place {
        fn new() -> Self {
            let repo = tempfile::tempdir().unwrap();
            let status = Command::new("git")
                .args(["init", "-q"])
                .current_dir(repo.path())
                .status()
                .unwrap();
            assert!(status.success());
            Self {
                repo,
                outside: tempfile::tempdir().unwrap(),
            }
        }

        fn store(&self) -> Store {
            Store::open(self.repo.path()).unwrap()
        }

        fn agent(&self) -> PathBuf {
            self.outside.path().join(CONFIG)
        }

        fn write(&self, text: &str) -> PathBuf {
            let path = self.agent();
            std::fs::write(&path, text).unwrap();
            path
        }

        fn judged(&self, file: &Path) -> AgentReadiness {
            agent_readiness(&self.store(), Ok(file))
        }
    }

    fn launchable(readiness: &AgentReadiness) -> Vec<(Role, bool)> {
        readiness
            .roles
            .iter()
            .map(|(role, can)| (*role, can.is_ok()))
            .collect()
    }

    fn cannot(readiness: &AgentReadiness, role: Role) -> CannotLaunch {
        let (_, can) = readiness
            .roles
            .iter()
            .find(|(found, _)| *found == role)
            .unwrap_or_else(|| panic!("{role} is not judged"));
        can.clone().expect_err("the role cannot launch")
    }

    fn with_models(models: &str) -> String {
        format!("{CONFIG_TEXT}\n[models]\n{models}\n")
    }

    #[test]
    fn the_five_roles_are_judged_in_the_order_of_the_flow() {
        let place = Place::new();
        let path = place.write(CONFIG_TEXT);
        let readiness = place.judged(&path);
        assert_eq!(readiness.file, Ok(path));
        let roles: Vec<Role> = readiness.roles.iter().map(|(role, _)| *role).collect();
        assert_eq!(roles, ROLES);
    }

    #[test]
    fn a_missing_file_refuses_every_role_with_the_reason_run_gives() {
        let place = Place::new();
        let path = place.agent();
        let readiness = place.judged(&path);
        let wanted = read_config(&path, "x", None).unwrap_err();
        for role in ROLES {
            let refused = cannot(&readiness, role);
            assert!(refused.why.contains("does not exist"), "{refused:?}");
            assert!(refused.why.contains(&path.display().to_string()));
            assert_eq!(
                serde_json::json!(refused.why),
                wanted.json_value()["why"],
                "the reason is `run`'s"
            );
        }
    }

    #[test]
    fn a_file_that_does_not_parse_refuses_every_role_naming_the_key() {
        let place = Place::new();
        let path = place.write("command = 3\nprompt = \"p\"\n");
        let readiness = place.judged(&path);
        for role in ROLES {
            let refused = cannot(&readiness, role);
            assert!(refused.why.contains("command"), "{refused:?}");
            assert!(refused.why.contains(&path.display().to_string()));
        }
    }

    #[test]
    fn a_file_inside_the_working_tree_refuses_every_role() {
        let place = Place::new();
        let path = place.repo.path().join(CONFIG);
        std::fs::write(&path, CONFIG_TEXT).unwrap();
        let readiness = place.judged(&path);
        for role in ROLES {
            let refused = cannot(&readiness, role);
            assert!(refused.why.contains("inside"), "{refused:?}");
            assert!(refused.fix.unwrap().contains("outside"));
        }
    }

    #[test]
    fn an_unplaceable_file_refuses_every_role_with_its_reason() {
        let place = Place::new();
        let readiness = agent_readiness(&place.store(), Err("HOME is not set"));
        assert_eq!(readiness.file, Err("HOME is not set".to_owned()));
        for role in ROLES {
            assert!(cannot(&readiness, role).why.contains("HOME is not set"));
        }
    }

    #[test]
    fn without_models_only_the_coder_can_launch_and_the_others_say_what_to_add() {
        let place = Place::new();
        let path = place.write(CONFIG_TEXT);
        let readiness = place.judged(&path);
        assert_eq!(
            launchable(&readiness),
            [
                (Role::Author, false),
                (Role::Coder, true),
                (Role::Reviewer, false),
                (Role::Fixer, false),
                (Role::Steward, false),
            ]
        );
        for role in [Role::Author, Role::Reviewer, Role::Fixer, Role::Steward] {
            assert_eq!(
                cannot(&readiness, role).fix,
                Some(format!(
                    "add {role} = \"<model>\" under [models] in {}",
                    path.display()
                ))
            );
        }
    }

    #[test]
    fn every_entry_makes_its_role_launchable() {
        let place = Place::new();
        let path = place.write(&with_models(
            "author = \"opus\"\nreviewer = \"opus\"\nfixer = \"sonnet\"\nsteward = \"sonnet\"",
        ));
        let readiness = place.judged(&path);
        assert_eq!(
            launchable(&readiness),
            ROLES.map(|role| (role, true)).to_vec()
        );
    }

    #[test]
    fn each_missing_entry_alone_stops_that_role_only() {
        let all = [
            ("author", Role::Author),
            ("reviewer", Role::Reviewer),
            ("fixer", Role::Fixer),
            ("steward", Role::Steward),
        ];
        for (missing, role) in all {
            let place = Place::new();
            let models: Vec<String> = all
                .iter()
                .filter(|(key, _)| *key != missing)
                .map(|(key, _)| format!("{key} = \"opus\""))
                .collect();
            let path = place.write(&with_models(&models.join("\n")));
            let readiness = place.judged(&path);
            let stopped: Vec<Role> = readiness
                .roles
                .iter()
                .filter(|(_, can)| can.is_err())
                .map(|(role, _)| *role)
                .collect();
            assert_eq!(stopped, [role], "without {missing}");
        }
    }

    #[test]
    fn a_reviewer_by_difficulty_can_launch() {
        let place = Place::new();
        let path = place.write(&with_models(
            "reviewer = { low = \"haiku\", medium = \"sonnet\", high = \"opus\" }",
        ));
        let readiness = place.judged(&path);
        assert!(
            readiness
                .roles
                .iter()
                .any(|(role, can)| *role == Role::Reviewer && can.is_ok())
        );
    }

    #[test]
    fn a_steward_entry_that_is_a_table_refuses_every_role_as_run_does() {
        let place = Place::new();
        let path = place.write(&with_models(
            "steward = { low = \"haiku\", medium = \"sonnet\", high = \"opus\" }",
        ));
        let readiness = place.judged(&path);
        for role in ROLES {
            assert!(
                cannot(&readiness, role).why.contains("models.steward"),
                "{role}"
            );
        }
    }
}
