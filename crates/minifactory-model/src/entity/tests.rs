use super::*;

#[test]
fn decision_status_round_trips() {
    for status in [
        DecisionStatus::Proposed,
        DecisionStatus::Accepted,
        DecisionStatus::Rejected,
        DecisionStatus::Superseded,
    ] {
        assert_eq!(
            status.to_string().parse::<DecisionStatus>().unwrap(),
            status
        );
    }
    assert!("draft".parse::<DecisionStatus>().is_err());
}

#[test]
fn only_an_accepted_decision_is_settled() {
    let mut decision = Decision::new(DecisionId::new(1), "No dogfooding");
    assert!(!decision.is_settled());
    decision.status = DecisionStatus::Accepted;
    assert!(decision.is_settled());
    decision.status = DecisionStatus::Superseded;
    assert!(!decision.is_settled());
}

#[test]
fn a_mission_links_decisions_and_drives() {
    let mut mission = Mission::new(MissionId::new(1), "Model");
    mission.decided.push(DecisionId::new(2));
    mission.drives.push("DRV-0002".parse().unwrap());
    assert_eq!(mission.decided, [DecisionId::new(2)]);
    assert_eq!(mission.drives, [DriveId::new(2)]);
}
