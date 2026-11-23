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

#[test]
fn identifiers_built_from_numbers_print_padded() {
    assert_eq!(MissionId::new(7).to_string(), "MIS-0007");
    assert_eq!(DecisionId::new(7).to_string(), "DEC-0007");
    assert_eq!(MissionId::new(7).number(), 7);
}

#[test]
fn identifiers_refuse_wrong_prefix_and_shapes() {
    assert!("DEC-0001".parse::<MissionId>().is_err());
    assert!("MIS-0001".parse::<DecisionId>().is_err());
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

#[test]
fn drive_id_round_trips_and_refuses_bad_text() {
    for text in ["notebook", "MIS-0001", "refs-2"] {
        let id: DriveId = text.parse().unwrap();
        assert_eq!(id.to_string(), text);
        assert_eq!(id.as_str(), text);
    }
    for text in ["", " ", "a b", "a/b", "A_b", "-a"] {
        assert!(text.parse::<DriveId>().is_err(), "{text:?} must be refused");
    }
}

#[test]
fn error_names_the_input() {
    let err = "nope".parse::<MissionId>().unwrap_err();
    assert!(err.to_string().contains("nope"));
}
