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
            "author", "coder", "reviewer", "fixer", "triage", "human", "policy"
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
fn the_triage_parses_prints_follows_the_fixer_and_is_no_human() {
    assert_eq!("triage".parse::<Role>().unwrap(), Role::Triage);
    assert_eq!(Role::Triage.to_string(), "triage");
    assert!(!Role::Triage.is_human());
    assert_eq!(Role::ALL.len(), 7);
    let fixer = Role::ALL.iter().position(|role| *role == Role::Fixer);
    let triage = Role::ALL.iter().position(|role| *role == Role::Triage);
    assert_eq!(triage, fixer.map(|index| index + 1));
    assert_eq!(serde_json::to_string(&Role::Triage).unwrap(), "\"triage\"");
    assert_eq!(
        serde_json::from_str::<Role>("\"triage\"").unwrap(),
        Role::Triage
    );
}
