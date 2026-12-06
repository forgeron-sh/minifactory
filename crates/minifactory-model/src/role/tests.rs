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
    assert_eq!(
        texts,
        [
            "author", "coder", "reviewer", "fixer", "steward", "human", "policy"
        ]
    );
}

#[test]
fn only_the_terminal_human_is_a_human() {
    assert!(Role::Human(HumanForm::Terminal).is_human());
    assert!(!Role::Coder.is_human());
}

// MIS-0251 milestone 1.
#[test]
fn the_policy_is_no_human() {
    assert_eq!("policy".parse::<Role>().unwrap(), Role::Policy);
    assert!(!Role::Policy.is_human());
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

// MIS-0091 milestone 1.
#[test]
fn the_steward_parses_prints_follows_the_fixer_and_is_no_human() {
    assert_eq!("steward".parse::<Role>().unwrap(), Role::Steward);
    assert_eq!(Role::Steward.to_string(), "steward");
    assert!(!Role::Steward.is_human());
    assert_eq!(Role::ALL.len(), 7);
    let fixer = Role::ALL.iter().position(|role| *role == Role::Fixer);
    let steward = Role::ALL.iter().position(|role| *role == Role::Steward);
    assert_eq!(steward, fixer.map(|index| index + 1));
    assert_eq!(
        serde_json::to_string(&Role::Steward).unwrap(),
        "\"steward\""
    );
    assert_eq!(
        serde_json::from_str::<Role>("\"steward\"").unwrap(),
        Role::Steward
    );
}
