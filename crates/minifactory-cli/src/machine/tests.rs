use super::*;

const AGENTS: [&str; 2] = ["default", "codex"];

const GOOD: &str = r#"
name = "laptop"

[[project]]
url = "https://factory.example.org/p/app"
priority = 10

[[project]]
url = "http://127.0.0.1:8080/p/other"
priority = 3
pools = ["codex-local"]

[[pool]]
name = "claude-local"
kind = "local"
agent = "default"
models = ["opus", "sonnet"]
slots = 3
builds = true

[[pool]]
name = "codex-local"
kind = "local"
agent = "codex"
models = ["default"]
slots = 2
"#;

fn refused(text: &str) -> String {
    Machine::parse(text, &AGENTS).unwrap_err().to_string()
}

/// `GOOD` with `from` replaced by `to`, which must occur once.
fn changed(from: &str, to: &str) -> String {
    assert_eq!(GOOD.matches(from).count(), 1, "{from} must occur once");
    GOOD.replace(from, to)
}

fn one_line(message: &str) {
    assert!(!message.contains('\n'), "not one line: {message}");
}

#[test]
fn a_machine_file_is_read_whole() {
    let machine = Machine::parse(GOOD, &AGENTS).unwrap();
    assert_eq!(machine.name, "laptop");
    assert_eq!(machine.projects.len(), 2);
    assert_eq!(machine.projects[0].priority, 10);
    assert_eq!(machine.projects[0].pools, None);
    assert_eq!(
        machine.projects[1].pools,
        Some(vec!["codex-local".to_owned()])
    );
    assert_eq!(machine.pools.len(), 2);
    assert_eq!(machine.pools[0].kind, PoolKind::Local);
    assert_eq!(machine.pools[0].slots, 3);
    assert!(machine.pools[0].builds);
    assert!(!machine.pools[1].builds, "builds defaults to false");
}

#[test]
fn a_machine_written_is_read_back_the_same() {
    let machine = Machine::parse(GOOD, &AGENTS).unwrap();
    let again = Machine::parse(&machine.to_toml(), &AGENTS).unwrap();
    assert_eq!(machine, again);
}

#[test]
fn a_cloud_pool_is_refused_by_name_with_the_spike_report() {
    let message = refused(&changed(
        "kind = \"local\"\nagent = \"default\"",
        "kind = \"cloud\"\nagent = \"default\"",
    ));
    one_line(&message);
    assert!(message.contains("pool[0].kind"), "{message}");
    assert!(message.contains("\"cloud\""), "{message}");
    assert!(
        message.contains("work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md"),
        "{message}"
    );
}

#[test]
fn a_container_pool_is_refused_by_name() {
    let message = refused(&changed(
        "kind = \"local\"\nagent = \"codex\"",
        "kind = \"container\"\nagent = \"codex\"",
    ));
    one_line(&message);
    assert!(message.contains("pool[1].kind"), "{message}");
    assert!(message.contains("\"container\""), "{message}");
    assert!(message.contains("local"), "{message}");
}

#[test]
fn an_unknown_kind_is_refused_with_the_known_ones() {
    let message = refused(&changed(
        "kind = \"local\"\nagent = \"codex\"",
        "kind = \"vm\"\nagent = \"codex\"",
    ));
    one_line(&message);
    assert!(message.contains("\"vm\""), "{message}");
}

#[test]
fn a_priority_outside_one_to_one_hundred_is_refused() {
    for bad in ["0", "101", "-4"] {
        let message = refused(&changed("priority = 10", &format!("priority = {bad}")));
        one_line(&message);
        assert!(message.contains("project[0].priority"), "{message}");
        assert!(message.contains(bad), "{message}");
        assert!(message.contains("1 to 100"), "{message}");
    }
    let message = refused(&changed("priority = 10", "priority = \"high\""));
    assert!(message.contains("project[0].priority"), "{message}");
}

#[test]
fn an_unknown_key_is_refused_at_every_level() {
    let top = refused(&format!("colour = \"red\"\n{GOOD}"));
    assert!(top.contains("colour"), "{top}");
    one_line(&top);
    let project = refused(&changed("priority = 10", "priority = 10\nweight = 2"));
    assert!(project.contains("project[0].weight"), "{project}");
    let pool = refused(&changed("slots = 2", "slots = 2\ncpu = 4"));
    assert!(pool.contains("pool[1].cpu"), "{pool}");
}

#[test]
fn a_pool_naming_an_agent_absent_from_agent_toml_is_refused() {
    let message = refused(&changed("agent = \"codex\"", "agent = \"gemini\""));
    one_line(&message);
    assert!(message.contains("pool[1].agent"), "{message}");
    assert!(message.contains("\"gemini\""), "{message}");
    assert!(message.contains("default, codex"), "{message}");
}

#[test]
fn a_project_naming_an_unknown_pool_is_refused() {
    let message = refused(&changed(
        "pools = [\"codex-local\"]",
        "pools = [\"nowhere\"]",
    ));
    one_line(&message);
    assert!(message.contains("project[1].pools"), "{message}");
    assert!(message.contains("\"nowhere\""), "{message}");
    assert!(message.contains("claude-local, codex-local"), "{message}");
}

#[test]
fn slots_models_and_names_are_held_to_their_form() {
    for (from, to, key) in [
        ("slots = 3", "slots = 0", "pool[0].slots"),
        ("slots = 3", "slots = 5000", "pool[0].slots"),
        (
            "models = [\"opus\", \"sonnet\"]",
            "models = []",
            "pool[0].models",
        ),
        (
            "models = [\"opus\", \"sonnet\"]",
            "models = [3]",
            "pool[0].models",
        ),
        ("name = \"laptop\"", "name = \"\"", "name"),
        (
            "url = \"https://factory.example.org/p/app\"",
            "url = \"ftp://x\"",
            "project[0].url",
        ),
        ("builds = true", "builds = \"yes\"", "pool[0].builds"),
    ] {
        let message = refused(&changed(from, to));
        one_line(&message);
        assert!(message.contains(key), "{key} not in {message}");
    }
}

#[test]
fn two_pools_cannot_share_a_name() {
    let message = refused(&changed(
        "name = \"codex-local\"\nkind",
        "name = \"claude-local\"\nkind",
    ));
    one_line(&message);
    assert!(message.contains("pool[1].name"), "{message}");
}

#[test]
fn a_machine_needs_a_project_and_a_pool() {
    assert!(refused("name = \"m\"").contains("pool"));
    let only_pool = "name = \"m\"\n[[pool]]\nname = \"p\"\nkind = \"local\"\nagent = \"default\"\nmodels = [\"a\"]\nslots = 1\n";
    assert!(refused(only_pool).contains("project"));
}

#[test]
fn text_that_is_not_toml_is_refused_on_one_line() {
    let message = refused("name = ");
    one_line(&message);
    assert!(message.contains("TOML"), "{message}");
}

fn answers(text: &str) -> Result<Machine, Issue> {
    let mut sink = Vec::new();
    ask(&mut text.as_bytes(), &mut sink, &AGENTS)
}

#[test]
fn setup_builds_the_machine_from_answers() {
    // name; a project (url, priority, pools), an empty url ends them; a pool (name, kind,
    // agent, models, slots, builds), an empty name ends them.
    let machine = answers(
        "laptop\n\
         https://factory.example.org/p/app\n10\n\n\
         \n\
         claude-local\nlocal\ndefault\nopus, sonnet\n3\ny\n\
         \n",
    )
    .unwrap();
    assert_eq!(machine.name, "laptop");
    assert_eq!(machine.projects[0].priority, 10);
    assert_eq!(machine.pools[0].models, vec!["opus", "sonnet"]);
    assert!(machine.pools[0].builds);
}

#[test]
fn setup_refuses_a_cloud_pool_as_the_file_does() {
    let message =
        answers("laptop\nhttps://h/p/a\n5\n\n\ncloud-pool\ncloud\ndefault\nopus\n2\nn\n\n")
            .unwrap_err()
            .to_string();
    assert!(
        message.contains("SPK-DEC-0103-cloud-runners.md"),
        "{message}"
    );
}

#[test]
fn setup_stops_on_an_input_that_ends_early() {
    let message = answers("laptop\n").unwrap_err().to_string();
    one_line(&message);
}

#[test]
fn show_prints_each_project_and_pool_on_one_line() {
    let machine = Machine::parse(GOOD, &AGENTS).unwrap();
    let lines = machine.show_lines();
    assert_eq!(lines[0], "machine laptop");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("priority 10") && l.contains("factory.example.org"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("claude-local") && l.contains("3 slots") && l.contains("builds"))
    );
    assert!(lines.iter().any(|l| l.contains("pools codex-local")));
}
