use super::*;
use crate::ticket::TicketType;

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
    // A counter that was never advanced has no last value.
    assert_eq!(next::<MissionId>(None).unwrap(), MissionId::new(1));
    assert_eq!(next::<MilestoneId>(None).unwrap(), MilestoneId::new(1));
}

#[test]
fn next_follows_the_counters_last_value() {
    assert_eq!(next(Some(FixId::new(3))).unwrap(), FixId::new(4));
    assert_eq!(next(Some(DriveId::new(41))).unwrap(), DriveId::new(42));
}

#[test]
fn a_gap_does_not_make_next_reuse_a_number() {
    // 2 and 3 were taken once and their entities are gone: the counter still holds 4,
    // the last number handed out, so they stay taken.
    let remaining = [MilestoneId::new(4), MilestoneId::new(1)];
    let id = next(Some(MilestoneId::new(4))).unwrap();
    assert_eq!(id, MilestoneId::new(5));
    assert!(!remaining.contains(&id));
}

/// Finding 1 of the MIS-0002 review: the highest identifier is the one whose loss used
/// to make `next` hand it out again.
#[test]
fn removing_the_highest_identifier_does_not_make_next_reuse_it() {
    let mut counter: Option<MilestoneId> = None;
    let mut entities = Vec::new();
    for _ in 0..3 {
        let id = next(counter).unwrap();
        counter = Some(id);
        entities.push(id);
    }
    assert_eq!(counter, Some(MilestoneId::new(3)));
    // MIL-0003, the highest, is handed out and then removed.
    entities.retain(|id| *id != MilestoneId::new(3));
    assert_eq!(entities, [MilestoneId::new(1), MilestoneId::new(2)]);
    // The counter is the input, not the entities that remain: MIL-0003 is not reused.
    let id = next(counter).unwrap();
    assert_eq!(id, MilestoneId::new(4));
    assert!(!entities.contains(&id));
}

#[test]
fn next_never_returns_an_identifier_already_seen() {
    let mut counter: Option<DecisionId> = None;
    let mut handed_out: Vec<DecisionId> = Vec::new();
    let mut remaining: Vec<DecisionId> = Vec::new();
    for _ in 0..50 {
        let id = next(counter).unwrap();
        assert!(!handed_out.contains(&id), "{id} reused");
        counter = Some(id);
        handed_out.push(id);
        remaining.push(id);
        // Drop the newest now and then, then an old one: a number is never given again.
        if id.number().is_multiple_of(7) {
            remaining.pop();
        } else if id.number().is_multiple_of(5) {
            remaining.remove(0);
        }
    }
    let mut numbers: Vec<u32> = handed_out.iter().map(|id| id.number()).collect();
    numbers.dedup();
    assert_eq!(numbers.len(), handed_out.len());
    assert!(remaining.len() < handed_out.len());
}

/// Finding 9 of the MIS-0002 review: numbering starts at 1, so 0 names nothing.
#[test]
fn number_zero_is_refused() {
    for text in ["MIS-0000", "MIL-0000", "FIX-0000", "DEC-0000", "DRV-0000"] {
        assert!(
            text.parse::<EntityId>().is_err(),
            "{text:?} must be refused"
        );
    }
    assert!("MIS-0000".parse::<MissionId>().is_err());
    assert!("MIL-0000".parse::<MilestoneId>().is_err());
    assert!("FIX-0000".parse::<FixId>().is_err());
    assert!("DEC-0000".parse::<DecisionId>().is_err());
    assert!("DRV-0000".parse::<DriveId>().is_err());
    assert!("MIL-0000".parse::<WorkItemId>().is_err());
    assert!("FIX-0000".parse::<WorkItemId>().is_err());
    // Through the snapshot format too.
    assert!(MissionId::try_from("MIS-0000".to_owned()).is_err());
    // The smallest identifier still parses.
    assert_eq!("MIS-0001".parse::<MissionId>().unwrap(), MissionId::new(1));
}

#[test]
fn next_refuses_to_wrap_around() {
    let err = next(Some(MissionId::new(u32::MAX))).unwrap_err();
    assert!(err.to_string().contains("mission"));
}

#[test]
fn an_entity_identifier_is_written_as_its_text() {
    for text in ["MIS-0001", "DRV-0002", "QST-0003", "DBT-0004"] {
        let id: EntityId = text.parse().unwrap();
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<EntityId>(&json).unwrap(), id);
    }
    assert!(serde_json::from_str::<EntityId>("\"ABC-0001\"").is_err());
    assert!(serde_json::from_str::<EntityId>("\"MIS-0000\"").is_err());
}

#[test]
fn a_note_and_a_trap_are_entity_kinds_of_their_own() {
    for (kind, prefix, name) in [
        (EntityKind::Note, "NTE", "note"),
        (EntityKind::Trap, "TRP", "trap"),
    ] {
        assert_eq!(kind.prefix(), prefix);
        assert_eq!(kind.as_str(), name);
        assert_eq!(kind.to_string(), name);
    }
    assert_eq!(EntityKind::ALL.len(), 17);
    assert_eq!(<NoteId as NumberedId>::KIND, EntityKind::Note);
    assert_eq!(<TrapId as NumberedId>::KIND, EntityKind::Trap);
}

#[test]
fn a_note_and_a_trap_identifier_parse_and_print_back() {
    round_trips::<NoteId>(&["NTE-0001", "NTE-0042", "NTE-12345"]);
    round_trips::<TrapId>(&["TRP-0001", "TRP-0042", "TRP-12345"]);
    round_trips::<EntityId>(&["NTE-0042", "TRP-0042"]);
    assert_eq!(
        "NTE-0042".parse::<EntityId>().unwrap(),
        EntityId::Note(NoteId::new(42))
    );
    assert_eq!(
        "TRP-0042".parse::<EntityId>().unwrap(),
        EntityId::Trap(TrapId::new(42))
    );
    assert_eq!(
        "NTE-0042".parse::<EntityId>().unwrap().kind(),
        EntityKind::Note
    );
    assert_eq!(
        "TRP-0042".parse::<EntityId>().unwrap().kind(),
        EntityKind::Trap
    );
    for bad in [
        "NTE-0000",
        "NTE-042",
        "NTE-00042",
        "nte-0001",
        "NTE0001",
        "TRP-0001",
    ] {
        assert!(bad.parse::<NoteId>().is_err(), "{bad}");
    }
    for bad in [
        "TRP-0000",
        "TRP-042",
        "TRP-00042",
        "trp-0001",
        "TRP0001",
        "NTE-0001",
    ] {
        assert!(bad.parse::<TrapId>().is_err(), "{bad}");
    }
    assert!("NTE-0001".parse::<TicketId>().is_err());
    assert!("DBT-0001".parse::<MissionId>().is_err());
}

#[test]
fn a_note_and_a_trap_have_a_counter_each() {
    assert_eq!(next::<NoteId>(None).unwrap(), NoteId::new(1));
    assert_eq!(next(Some(NoteId::new(9))).unwrap(), NoteId::new(10));
    assert_eq!(next::<TrapId>(None).unwrap(), TrapId::new(1));
    assert_eq!(next(Some(TrapId::new(9))).unwrap(), TrapId::new(10));
    assert_eq!(NoteId::new(7).number(), 7);
    assert_eq!(TrapId::new(7).number(), 7);
}

#[test]
fn a_note_and_a_trap_are_no_work_item() {
    for text in ["NTE-0001", "TRP-0001", "DEF-0001"] {
        assert!(text.parse::<WorkItemId>().is_err(), "{text}");
    }
}

#[test]
fn a_note_and_a_trap_identifier_are_written_as_their_text() {
    let json = serde_json::to_string(&NoteId::new(3)).unwrap();
    assert_eq!(json, "\"NTE-0003\"");
    assert_eq!(
        serde_json::from_str::<NoteId>(&json).unwrap(),
        NoteId::new(3)
    );
    assert!(serde_json::from_str::<NoteId>("\"TRP-0001\"").is_err());
    let json = serde_json::to_string(&TrapId::new(3)).unwrap();
    assert_eq!(json, "\"TRP-0003\"");
    assert_eq!(
        serde_json::from_str::<TrapId>(&json).unwrap(),
        TrapId::new(3)
    );
    assert!(serde_json::from_str::<TrapId>("\"NTE-0001\"").is_err());
    for text in ["NTE-0004", "TRP-0005", "REQ-0006"] {
        let id: EntityId = text.parse().unwrap();
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<EntityId>(&json).unwrap(), id);
    }
}

#[test]
fn an_initiative_identifier_is_an_entity_kind_of_its_own() {
    let id: EntityId = "INI-0001".parse().unwrap();
    assert_eq!(id, EntityId::Initiative(InitiativeId::new(1)));
    assert_eq!(id.to_string(), "INI-0001");
    assert_eq!(id.kind(), EntityKind::Initiative);
    assert_eq!("INI-12345".parse::<InitiativeId>().unwrap().number(), 12345);
    assert!("INI-1".parse::<EntityId>().is_err());
    assert!("INI-1".parse::<InitiativeId>().is_err());
    assert!("MIS-0001".parse::<InitiativeId>().is_err());
    assert!("INI-0001".parse::<MissionId>().is_err());
    assert_eq!(EntityKind::Initiative.prefix(), "INI");
    assert_eq!(EntityKind::Initiative.as_str(), "initiative");
    assert_eq!(EntityKind::Initiative.to_string(), "initiative");
    assert_eq!(<InitiativeId as NumberedId>::KIND, EntityKind::Initiative);
    assert!(EntityKind::ALL.contains(&EntityKind::Initiative));
    assert!(WorkItemId::from_str("INI-0001").is_err());
    // The other kinds keep their prefix and word.
    for (kind, prefix, word) in [
        (EntityKind::Mission, "MIS", "mission"),
        (EntityKind::Decision, "DEC", "decision"),
        (EntityKind::Question, "QST", "question"),
    ] {
        assert_eq!((kind.prefix(), kind.as_str()), (prefix, word));
    }
}

/// DEC-0065: each ticket type has its own prefix; the provisional `TKT` is gone.
#[test]
fn a_ticket_identifier_prints_the_prefix_of_its_type() {
    for (ticket_type, prefix) in [
        (TicketType::Bug, "DEF"),
        (TicketType::Incident, "ALR"),
        (TicketType::Risk, "RSK"),
        (TicketType::Debt, "DBT"),
        (TicketType::Task, "TSK"),
        (TicketType::Request, "REQ"),
    ] {
        let id = TicketId::new(ticket_type, 7);
        assert_eq!(id.to_string(), format!("{prefix}-0007"));
        assert_eq!(id.ticket_type(), ticket_type);
        assert_eq!(id.number(), 7);
        assert_eq!(id.to_string().parse::<TicketId>(), Ok(id));
        assert_eq!(id.to_string().parse::<EntityId>(), Ok(EntityId::Ticket(id)));
        assert_eq!(EntityId::Ticket(id).kind(), EntityKind::Ticket);
    }
    assert!("TKT-0001".parse::<TicketId>().is_err());
    assert!("TKT-0001".parse::<EntityId>().is_err());
    assert!("DEF-0000".parse::<TicketId>().is_err());
    assert!("DEF-1".parse::<TicketId>().is_err());
    assert!("MIS-0001".parse::<TicketId>().is_err());
}

#[test]
fn tickets_of_two_types_with_one_number_are_two_identifiers() {
    assert_ne!(
        TicketId::new(TicketType::Bug, 1),
        TicketId::new(TicketType::Debt, 1)
    );
}
