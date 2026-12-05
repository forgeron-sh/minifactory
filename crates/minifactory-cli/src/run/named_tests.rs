use super::named::{AgentFile, DEFAULT_AGENT};

const TOP_LEVEL: &str = r#"
command = ["agent", "--print"]
prompt = "You are the {role} of {mission}."
"#;

const NAMED: &str = r#"
[agents.codex]
command = ["codex", "exec"]
prompt = "Work on {mission} as {role}."
heartbeat_seconds = 30

[agents.claude]
command = ["claude", "-p"]
resume = ["claude", "--resume", "{agent_session}"]
prompt = "You are the {role} of {mission}."
"#;

#[test]
fn the_top_level_form_is_the_agent_named_default() {
    let file = AgentFile::parse(TOP_LEVEL).unwrap();
    assert_eq!(file.names().collect::<Vec<_>>(), vec![DEFAULT_AGENT]);
    assert_eq!(
        file.get(DEFAULT_AGENT).unwrap().command,
        ["agent", "--print"]
    );
}

#[test]
fn a_named_agent_keeps_the_keys_of_a_configuration() {
    let file = AgentFile::parse(NAMED).unwrap();
    assert_eq!(file.names().collect::<Vec<_>>(), vec!["claude", "codex"]);
    let codex = file.get("codex").unwrap();
    assert_eq!(codex.command, ["codex", "exec"]);
    assert_eq!(codex.heartbeat_seconds.get(), 30);
    assert!(file.get("claude").unwrap().resume.is_some());
    assert!(file.get("nobody").is_none());
}

#[test]
fn both_forms_can_live_in_one_file() {
    let file = AgentFile::parse(&format!("{TOP_LEVEL}{NAMED}")).unwrap();
    assert_eq!(
        file.names().collect::<Vec<_>>(),
        vec!["claude", "codex", "default"]
    );
}

#[test]
fn an_agent_named_default_beside_the_top_level_form_is_refused() {
    let text = format!("{TOP_LEVEL}\n[agents.default]\ncommand = [\"x\"]\nprompt = \"p\"\n");
    let issue = AgentFile::parse(&text).unwrap_err();
    assert_eq!(issue.key.as_deref(), Some("agents.default"));
}

#[test]
fn a_fault_in_a_named_agent_names_its_path() {
    let issue = AgentFile::parse("[agents.codex]\ncommand = []\nprompt = \"p\"\n").unwrap_err();
    assert_eq!(issue.key.as_deref(), Some("agents.codex.command"));
    let issue = AgentFile::parse("[agents.codex]\ncolour = 1\n").unwrap_err();
    assert_eq!(issue.key.as_deref(), Some("agents.codex.colour"));
    let issue = AgentFile::parse("agents = 3\n").unwrap_err();
    assert_eq!(issue.key.as_deref(), Some("agents"));
}

#[test]
fn a_file_with_neither_form_fails_as_it_did_before() {
    let issue = AgentFile::parse("").unwrap_err();
    assert_eq!(issue.key.as_deref(), Some("command"));
}

#[test]
fn only_named_agents_leave_no_default() {
    let file = AgentFile::parse(NAMED).unwrap();
    assert!(file.get(DEFAULT_AGENT).is_none());
    let issue = file.into_default().unwrap_err();
    assert_eq!(issue.key.as_deref(), Some("agents.default"));
}
