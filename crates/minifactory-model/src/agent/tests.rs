use super::*;

fn named(name: &str) -> AgentDecl {
    AgentDecl {
        name: name.to_owned(),
        kind: AgentKind::Factory,
        trigger: "t".to_owned(),
        purpose: "p".to_owned(),
        has_skill: true,
        reads: "r".to_owned(),
        writes: "w".to_owned(),
    }
}

#[test]
fn the_declared_agents_are_the_eight_of_settings() {
    let agents = Agents::declared().unwrap();
    let mut names: Vec<&str> = agents.all().iter().map(|a| a.name.as_str()).collect();
    names.sort_unstable();
    let mut roles: Vec<&str> = AgentRole::ALL.iter().map(|r| r.as_str()).collect();
    roles.sort_unstable();
    assert_eq!(names, roles);
}

#[test]
fn an_agent_named_list_or_file_fails_at_load() {
    for name in RESERVED {
        assert_eq!(
            Agents::new(vec![named(name)]),
            Err(AgentsError::Reserved(name.to_owned()))
        );
    }
}

#[test]
fn a_duplicate_a_bad_name_and_an_unknown_role_fail_at_load() {
    assert_eq!(
        Agents::new(vec![named("coder"), named("coder")]),
        Err(AgentsError::Duplicate("coder".to_owned()))
    );
    assert_eq!(
        Agents::new(vec![named("Coder")]),
        Err(AgentsError::BadName("Coder".to_owned()))
    );
    assert_eq!(
        Agents::new(vec![named("janitor")]),
        Err(AgentsError::NoRole("janitor".to_owned()))
    );
}

#[test]
fn only_inspection_product_and_bench_lack_a_skill() {
    let agents = Agents::declared().unwrap();
    let without: Vec<&str> = agents
        .all()
        .iter()
        .filter(|a| !a.has_skill)
        .map(|a| a.name.as_str())
        .collect();
    assert_eq!(without, ["inspection", "product", "bench"]);
}
