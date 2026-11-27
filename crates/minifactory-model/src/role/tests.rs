use super::*;

#[test]
fn every_role_round_trips() {
    for role in Role::ALL {
        let text = role.to_string();
        assert_eq!(text.parse::<Role>().unwrap(), role);
    }
}

#[test]
fn role_texts_are_the_documented_ones() {
    let texts: Vec<String> = Role::ALL.iter().map(ToString::to_string).collect();
    assert_eq!(texts, ["author", "coder", "reviewer", "fixer", "human"]);
}

#[test]
fn only_the_terminal_human_is_a_human() {
    assert!(Role::Human(HumanForm::Terminal).is_human());
    assert!(!Role::Coder.is_human());
}

#[test]
fn unknown_role_is_refused() {
    assert!("human via cli".parse::<Role>().is_err());
    assert!("Coder".parse::<Role>().is_err());
    assert!("".parse::<Role>().is_err());
}

#[test]
fn human_via_mcp_is_no_role() {
    assert!("human via mcp".parse::<Role>().is_err());
    assert_eq!(
        "human".parse::<Role>().unwrap(),
        Role::Human(HumanForm::Terminal)
    );
}
