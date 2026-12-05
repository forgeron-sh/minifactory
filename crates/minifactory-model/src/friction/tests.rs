use super::*;

#[test]
fn every_kind_of_the_list_parses_back_from_its_name() {
    for kind in ReportKind::ALL {
        assert_eq!(kind.as_str().parse::<ReportKind>(), Ok(kind));
    }
}

#[test]
fn a_kind_off_the_list_is_refused_and_the_list_is_named() {
    let err = "slow".parse::<ReportKind>().unwrap_err();
    assert_eq!(err.found, "slow");
    assert!(err.to_string().contains("tool-slow"), "{err}");
}

#[test]
fn a_report_serialises_with_its_kebab_names_and_leaves_out_what_is_empty() {
    let report = Report {
        kind: ReportKind::ToolFailed,
        observed: "cargo test hung".to_owned(),
        workaround: None,
        cost: None,
        evidence: None,
        suspected_cause: Some("lock".to_owned()),
    };
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"kind": "tool-failed", "observed": "cargo test hung", "suspected-cause": "lock"})
    );
}
