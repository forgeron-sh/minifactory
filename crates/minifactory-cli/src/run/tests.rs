use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::Command;

use minifactory_model::flow::Hold;
use minifactory_model::review::Stage;
use minifactory_model::{Difficulty, MAX_FIX_ROUNDS, Mission, MissionSnapshot, MissionState};

use super::*;

const CONFIG_TEXT: &str = r#"
command = ["agent", "--print", "--model", "opus"]
prompt = "You are the {role} of {mission}. Read {mission} first."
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
            models: Models::default(),
            review: ReviewConfig::default(),
            command: vec![
                "agent".to_owned(),
                "--print".to_owned(),
                "--model".to_owned(),
                "opus".to_owned()
            ],
            resume: None,
            prompt: "You are the {role} of {mission}. Read {mission} first.".to_owned(),
            heartbeat_seconds: DEFAULT_HEARTBEAT,
            skills: None,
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

// MIS-0042 milestone 3: the difficulty and the mission's model.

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
        change_open: false,
        route: None,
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
    turns.push((MissionState::Checks, 0, Turn::Human));
    turns.push((MissionState::Human, 0, Turn::Human));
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
fn the_host_is_the_name_given_or_unknown() {
    assert_eq!(host_name(Some("laptop")), "laptop");
    assert_eq!(host_name(Some(" ci-runner\n")), "ci-runner");
    for absent in [None, Some(""), Some("  ")] {
        assert_eq!(host_name(absent), "unknown", "{absent:?}");
    }
}

// MIS-0025 milestone 1: a session that asked ends waiting.

// MIS-0080 milestone 3: only a blocking question stops anything.

// MIS-0025 milestone 2: the role waits on its oldest open question.

// MIS-0025 milestone 3: the answers of the role's previous session.

// MIS-0028: the answers wait for a session whose agent ran.

// MIS-0064: a merge round is the coder's turn, whatever the round of fix.

// DEC-0045: the agent session id.

const RESUME_TEXT: &str = r#"
command = ["agent", "--session-id", "{agent_session}"]
resume = ["agent", "--resume", "{agent_session}"]
prompt = "{role} of {mission}, session {agent_session}"
"#;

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

// DEC-0045: when to resume.

// MIS-0115 milestone 3 (NB-0095): one warning per drive and kind of cause.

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

// MIS-0200 milestone 1: `[review]`.

fn with_review(review: &str) -> Result<AgentConfig, ConfigIssue> {
    AgentConfig::parse(&format!("{MODEL_ARGS}\n[review]\n{review}\n"))
}

#[test]
fn a_review_table_gives_the_defect_runs_and_a_model_per_stage() {
    let config = with_review(
        "defect_runs = { low = 1, medium = 2, high = 3 }\ncontract = \"c\"\ndefect = \"d\"\nverify = \"v\"",
    )
    .unwrap();
    assert_eq!(
        config.review.defect_runs.for_difficulty(Difficulty::High),
        3
    );
    assert_eq!(
        config
            .review
            .model(Stage::Contract, Difficulty::High)
            .map(ModelName::as_str),
        Some("c")
    );
    assert_eq!(
        config
            .review
            .model(Stage::Defect, Difficulty::High)
            .map(ModelName::as_str),
        Some("d")
    );
    assert_eq!(
        config
            .review
            .model(Stage::Verifier, Difficulty::High)
            .map(ModelName::as_str),
        Some("v")
    );
}

#[test]
fn without_a_review_table_the_defaults_hold_and_no_stage_names_a_model() {
    let config = AgentConfig::parse(MODEL_ARGS).unwrap();
    assert_eq!(config.review, ReviewConfig::default());
    assert_eq!(
        config.review.defect_runs.for_difficulty(Difficulty::Medium),
        2
    );
    assert!(
        config
            .review
            .model(Stage::Verifier, Difficulty::High)
            .is_none()
    );
}

#[test]
fn a_review_entry_that_cannot_be_used_is_refused_naming_its_key() {
    for (review, key) in [
        (
            "defect_runs = { low = 0, medium = 2, high = 3 }",
            "review.defect_runs",
        ),
        (
            "defect_runs = { low = 1, medium = 2, high = 4 }",
            "review.defect_runs",
        ),
        (
            "defect_runs = { low = 1, medium = 2 }",
            "review.defect_runs",
        ),
        ("defect_runs = \"2\"", "review.defect_runs"),
        ("verify = 3", "review.verify"),
        ("judge = \"m\"", "review.judge"),
    ] {
        let found = with_review(review).unwrap_err();
        assert_eq!(found.key.as_deref(), Some(key), "{review}: {found:?}");
    }
}

#[test]
fn defect_runs_may_be_one_number_and_a_stage_model_a_table_by_difficulty() {
    let config = with_review(
        "defect_runs = 2\ndefect = { low = \"d-low\", medium = \"d-medium\", high = \"d-high\" }",
    )
    .unwrap();
    assert_eq!(config.review.defect_runs.for_difficulty(Difficulty::Low), 2);
    let model = |difficulty| {
        config
            .review
            .model(Stage::Defect, difficulty)
            .map(ModelName::as_str)
    };
    assert_eq!(model(Difficulty::Low), Some("d-low"));
    assert_eq!(model(Difficulty::High), Some("d-high"));
}

// MIS-0268: the skills folder of an agent tool (DEC-0116).

#[test]
fn skills_names_a_folder_inside_the_worktree() {
    let read = AgentConfig::parse(&with_heartbeat("skills = \".codex/skills\"")).unwrap();
    assert_eq!(read.skills.as_deref(), Some(".codex/skills"));
    assert_eq!(config().skills, None);
}

#[test]
fn a_skills_folder_that_leaves_the_worktree_or_is_not_a_string_is_named() {
    for value in [
        "\"\"",
        "\"../skills\"",
        "\"/etc/skills\"",
        "\"a/../../b\"",
        "3",
        "[]",
    ] {
        let found = issue(&with_heartbeat(&format!("skills = {value}")));
        assert_eq!(found.key.as_deref(), Some("skills"), "{value}");
    }
}

#[test]
fn a_skills_folder_is_kept_without_its_trailing_slash() {
    let read = AgentConfig::parse(&with_heartbeat("skills = \".codex/skills/\"")).unwrap();
    assert_eq!(read.skills.as_deref(), Some(".codex/skills"));
}
