use super::*;

#[test]
fn mission_id_round_trips() {
    for text in ["MIS-0001", "MIS-0042", "MIS-9999", "MIS-12345"] {
        let id: MissionId = text.parse().unwrap();
        assert_eq!(id.to_string(), text);
    }
}

#[test]
fn decision_id_round_trips() {
    for text in ["DEC-0001", "DEC-0008", "DEC-0100"] {
        let id: DecisionId = text.parse().unwrap();
        assert_eq!(id.to_string(), text);
    }
}

fn round_trips<I>(texts: &[&str])
where
    I: FromStr<Err = IdError> + fmt::Display,
{
    for text in texts {
        let id: I = text.parse().unwrap();
        assert_eq!(&id.to_string(), text);
    }
}

#[test]
fn every_global_identifier_round_trips_through_text() {
    round_trips::<MissionId>(&["MIS-0001", "MIS-12345"]);
    round_trips::<MilestoneId>(&["MIL-0001", "MIL-0420", "MIL-10000"]);
    round_trips::<FixId>(&["FIX-0001", "FIX-0099"]);
    round_trips::<DecisionId>(&["DEC-0001", "DEC-0009"]);
    round_trips::<DriveId>(&["DRV-0001", "DRV-0002"]);
    round_trips::<EntityId>(&["MIS-0001", "MIL-0002", "FIX-0003", "DEC-0004", "DRV-0005"]);
    round_trips::<WorkItemId>(&["MIL-0002", "FIX-0003"]);
}

#[test]
fn identifiers_built_from_numbers_print_padded() {
    assert_eq!(MissionId::new(7).to_string(), "MIS-0007");
    assert_eq!(DecisionId::new(7).to_string(), "DEC-0007");
    assert_eq!(MilestoneId::new(7).to_string(), "MIL-0007");
    assert_eq!(FixId::new(7).to_string(), "FIX-0007");
    assert_eq!(DriveId::new(7).to_string(), "DRV-0007");
    assert_eq!(MissionId::new(7).number(), 7);
}

#[test]
fn identifiers_refuse_wrong_prefix_and_shapes() {
    assert!("DEC-0001".parse::<MissionId>().is_err());
    assert!("MIS-0001".parse::<DecisionId>().is_err());
    assert!("MIL-0001".parse::<FixId>().is_err());
    assert!("FIX-0001".parse::<MilestoneId>().is_err());
    assert!("MIS-0001".parse::<DriveId>().is_err());
    for text in [
        "",
        "MIS",
        "MIS-",
        "MIS-1",
        "MIS-00001",
        "MIS-00a1",
        "mis-0001",
        "MIS-0001 ",
        "MIS--001",
        "MIS-+001",
    ] {
        assert!(
            text.parse::<MissionId>().is_err(),
            "{text:?} must be refused"
        );
    }
}

/// Finding 1 of the MIS-0001 review: an identifier becomes a folder name in a drive, so
/// nothing that could climb out of a folder or name two levels is accepted.
#[test]
fn identifiers_are_safe_folder_names() {
    for prefix in ["MIS", "MIL", "FIX", "DEC", "DRV"] {
        for text in [
            String::new(),
            ".".to_owned(),
            "..".to_owned(),
            format!("{prefix}-.."),
            format!("{prefix}-0001."),
            format!("{prefix}-0001/x"),
            format!("{prefix}-0001/.."),
            format!("../{prefix}-0001"),
            format!("/{prefix}-0001"),
            format!("{prefix}-0001/"),
            format!("{prefix}-0001\\x"),
            format!("{prefix}-0001\0"),
            format!("{prefix}-0001\n"),
            format!("{prefix}/0001"),
        ] {
            assert!(text.parse::<MissionId>().is_err(), "{text:?}");
            assert!(text.parse::<MilestoneId>().is_err(), "{text:?}");
            assert!(text.parse::<FixId>().is_err(), "{text:?}");
            assert!(text.parse::<DecisionId>().is_err(), "{text:?}");
            assert!(text.parse::<DriveId>().is_err(), "{text:?}");
            assert!(text.parse::<EntityId>().is_err(), "{text:?}");
            assert!(text.parse::<WorkItemId>().is_err(), "{text:?}");
        }
    }
    for number in [0, 1, 9999, 10_000, u32::MAX] {
        for text in [
            MissionId::new(number).to_string(),
            MilestoneId::new(number).to_string(),
            FixId::new(number).to_string(),
            DecisionId::new(number).to_string(),
            DriveId::new(number).to_string(),
        ] {
            assert!(
                text.bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-'),
                "{text:?}"
            );
        }
    }
}

#[test]
fn an_entity_identifier_is_read_by_its_prefix() {
    assert_eq!(
        "MIL-0003".parse::<EntityId>().unwrap(),
        EntityId::Milestone(MilestoneId::new(3))
    );
    assert_eq!(
        "DRV-0002".parse::<EntityId>().unwrap().kind(),
        EntityKind::Drive
    );
    for (kind, prefix) in [
        (EntityKind::Mission, "MIS"),
        (EntityKind::Milestone, "MIL"),
        (EntityKind::Fix, "FIX"),
        (EntityKind::Decision, "DEC"),
        (EntityKind::Drive, "DRV"),
    ] {
        assert_eq!(kind.prefix(), prefix);
        assert!(EntityKind::ALL.contains(&kind));
    }
    assert!("ABC-0001".parse::<EntityId>().is_err());
}

#[test]
fn a_work_item_is_a_milestone_or_a_fix_item() {
    assert_eq!(
        "MIL-0001".parse::<WorkItemId>().unwrap(),
        WorkItemId::Milestone(MilestoneId::new(1))
    );
    assert_eq!(
        "FIX-0002".parse::<WorkItemId>().unwrap(),
        WorkItemId::Fix(FixId::new(2))
    );
    assert_eq!(
        WorkItemId::from(FixId::new(2)),
        WorkItemId::Fix(FixId::new(2))
    );
    for text in ["MIS-0001", "DEC-0001", "DRV-0001", "J1"] {
        assert!(text.parse::<WorkItemId>().is_err(), "{text:?}");
    }
}

#[test]
fn drive_id_is_numbered_and_refuses_free_text() {
    let id: DriveId = "DRV-0003".parse().unwrap();
    assert_eq!(id.to_string(), "DRV-0003");
    assert_eq!(id.number(), 3);
    for text in [
        "notebook", "MIS-0001", "refs-2", "", " ", "a b", "a/b", "A_b", "-a",
    ] {
        assert!(text.parse::<DriveId>().is_err(), "{text:?} must be refused");
    }
}

#[test]
fn error_names_the_input() {
    let err = "nope".parse::<MissionId>().unwrap_err();
    assert!(err.to_string().contains("nope"));
}

// Allocation

#[test]
fn the_first_identifier_is_number_one() {
    assert_eq!(next::<MissionId>([]).unwrap(), MissionId::new(1));
    assert_eq!(next::<MilestoneId>(None).unwrap(), MilestoneId::new(1));
}

#[test]
fn next_follows_the_highest_identifier_seen() {
    assert_eq!(
        next([FixId::new(1), FixId::new(2), FixId::new(3)]).unwrap(),
        FixId::new(4)
    );
    assert_eq!(next(Some(DriveId::new(41))).unwrap(), DriveId::new(42));
}

#[test]
fn a_gap_does_not_make_next_reuse_a_number() {
    // 2 and 3 were taken once and their entities are gone: they stay taken.
    let seen = [MilestoneId::new(4), MilestoneId::new(1)];
    let id = next(seen).unwrap();
    assert_eq!(id, MilestoneId::new(5));
    assert!(!seen.contains(&id));
}

#[test]
fn next_never_returns_an_identifier_already_seen() {
    let mut seen: Vec<DecisionId> = Vec::new();
    for _ in 0..50 {
        let id = next(seen.iter().copied()).unwrap();
        assert!(!seen.contains(&id), "{id} reused");
        seen.push(id);
        // Drop an old one now and then: a number is never given again.
        if id.number() % 7 == 0 {
            seen.remove(0);
        }
    }
    let mut numbers: Vec<u32> = seen.iter().map(|id| id.number()).collect();
    numbers.dedup();
    assert_eq!(numbers.len(), seen.len());
}

#[test]
fn next_refuses_to_wrap_around() {
    let err = next(Some(MissionId::new(u32::MAX))).unwrap_err();
    assert!(err.to_string().contains("mission"));
}
