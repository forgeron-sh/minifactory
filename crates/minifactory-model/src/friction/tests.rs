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

fn report(kind: ReportKind, evidence: &str) -> Report {
    Report {
        kind,
        observed: "slow".to_owned(),
        workaround: None,
        cost: None,
        evidence: Some(evidence.to_owned()),
        suspected_cause: None,
    }
}

#[test]
fn three_slow_reports_on_one_command_from_two_sessions_make_one_recurrent_group() {
    let entries: Vec<Entry> = [("s1", "e1"), ("s1", "e2"), ("s2", "e3")]
        .into_iter()
        .map(|(session, event)| {
            Entry::of_report(
                &report(ReportKind::ToolSlow, &format!("cargo test\n{event}")),
                session,
            )
        })
        .collect();
    let groups = group(&entries);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].count, 3);
    assert_eq!(groups[0].target, "cargo test");
    assert_eq!(groups[0].evidence.len(), 3);
    assert!(groups[0].recurrent);
}

#[test]
fn three_entries_from_one_session_are_not_recurrent() {
    let entries: Vec<Entry> = (0..3)
        .map(|_| Entry::of_report(&report(ReportKind::ToolSlow, "cargo test"), "s1"))
        .collect();
    assert!(!group(&entries)[0].recurrent);
}

#[test]
fn another_kind_or_target_is_another_group() {
    let entries = [
        Entry::of_report(&report(ReportKind::ToolSlow, "cargo test"), "s1"),
        Entry::of_report(&report(ReportKind::ToolFailed, "cargo test"), "s1"),
        Entry::of_report(&report(ReportKind::ToolSlow, "cargo build"), "s1"),
    ];
    assert_eq!(group(&entries).len(), 3);
}

#[test]
fn a_failed_tool_goes_to_the_inbox_at_once() {
    let entry = Entry::of_report(&report(ReportKind::ToolFailed, "duckdb"), "s1");
    assert_eq!(immediate(&entry), Some(Immediate::BrokenTool));
    let slow = Entry::of_report(&report(ReportKind::ToolSlow, "duckdb"), "s1");
    assert_eq!(immediate(&slow), None);
}

#[test]
fn a_conflict_goes_at_once_only_when_it_cites_a_decision() {
    let cited = Entry::of_report(&report(ReportKind::InstructionConflict, "DEC-0042"), "s1");
    assert_eq!(immediate(&cited), Some(Immediate::ContradictsDecision));
    let bare = Entry::of_report(
        &report(ReportKind::InstructionConflict, "DEC- and more"),
        "s1",
    );
    assert_eq!(immediate(&bare), None);
}

const CHECKPOINT: &str = r#"
name = "check time"
view = "per_day"
recommendation = "Split the slowest check."

[thresholds]
green = 5.0
orange = 10.0
"#;

#[test]
fn a_checkpoint_file_parses_and_its_view_is_looked_up() {
    let checkpoint = Checkpoint::parse(CHECKPOINT).unwrap();
    assert_eq!(checkpoint.thresholds.orange, 10.0);
    assert_eq!(checkpoint.check_view(&["per_day".to_owned()]), Ok(()));
    let err = checkpoint.check_view(&["verdicts".to_owned()]).unwrap_err();
    assert_eq!(
        err,
        CheckpointError::UnknownView {
            name: "check time".to_owned(),
            view: "per_day".to_owned()
        }
    );
}

#[test]
fn a_checkpoint_with_a_missing_key_or_disordered_thresholds_is_refused() {
    assert!(matches!(
        Checkpoint::parse("name = \"x\""),
        Err(CheckpointError::Malformed { .. })
    ));
    let swapped = CHECKPOINT.replace("green = 5.0", "green = 50.0");
    assert!(matches!(
        Checkpoint::parse(&swapped),
        Err(CheckpointError::Thresholds { .. })
    ));
    let blank = CHECKPOINT.replace("\"per_day\"", "\" \"");
    assert_eq!(
        Checkpoint::parse(&blank),
        Err(CheckpointError::Empty { field: "view" })
    );
}
