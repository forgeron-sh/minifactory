use super::*;
use crate::role::HumanForm;

fn drive(writers: &[Role], readers: Readers) -> Drive {
    let mut drive = Drive::new(
        DriveId::new(1),
        "scratch",
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    );
    drive.writers = writers.to_vec();
    drive.readers = readers;
    drive
}

#[test]
fn field_values_round_trip_through_text() {
    for scope in [Scope::Mission, Scope::Shared] {
        assert_eq!(scope.to_string().parse::<Scope>().unwrap(), scope);
    }
    for lifetime in [Lifetime::Mission, Lifetime::Permanent] {
        assert_eq!(lifetime.to_string().parse::<Lifetime>().unwrap(), lifetime);
    }
    for layout in [Layout::Imposed, Layout::Free] {
        assert_eq!(layout.to_string().parse::<Layout>().unwrap(), layout);
    }
    assert!("global".parse::<Scope>().is_err());
    assert!("forever".parse::<Lifetime>().is_err());
    assert!("loose".parse::<Layout>().is_err());
}

#[test]
fn a_new_drive_has_no_writer_and_everyone_reads() {
    let drive = Drive::new(
        DriveId::new(1),
        "scratch",
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    );
    assert!(drive.writers.is_empty());
    assert_eq!(drive.readers, Readers::Everyone);
    for role in Role::ALL {
        assert!(!drive.may_write(role));
        assert!(drive.may_read(role));
    }
}

#[test]
fn a_writer_can_write_and_a_reader_cannot() {
    let drive = drive(&[Role::Reviewer], Readers::Everyone);
    assert!(drive.may_write(Role::Reviewer));
    for role in [Role::Author, Role::Coder, Role::Fixer] {
        assert!(!drive.may_write(role));
        assert!(drive.may_read(role));
    }
}

#[test]
fn a_role_absent_from_set_readers_cannot_read() {
    let drive = drive(&[], Readers::Only(vec![Role::Reviewer, Role::Fixer]));
    assert!(drive.may_read(Role::Reviewer));
    assert!(drive.may_read(Role::Fixer));
    assert!(!drive.may_read(Role::Coder));
    assert!(!drive.may_read(Role::Author));
}

#[test]
fn the_two_human_forms_are_checked_separately() {
    let drive = drive(&[Role::Human(HumanForm::Terminal)], Readers::Everyone);
    assert!(drive.may_write(Role::Human(HumanForm::Terminal)));
    assert!(!drive.may_write(Role::Human(HumanForm::Mcp)));
}

#[test]
fn the_mission_drive_follows_dec_0004() {
    let drive = Drive::for_mission(DriveId::new(7), MissionId::new(1));
    assert_eq!(drive.id, DriveId::new(7));
    assert_eq!(drive.name, "MIS-0001");
    assert_eq!(drive.scope, Scope::Mission);
    assert_eq!(drive.lifetime, Lifetime::Mission);
    assert_eq!(drive.layout, Layout::Imposed);
    assert_eq!(drive.writers, [Role::Coder, Role::Fixer]);
    for role in Role::ALL {
        assert!(drive.may_read(role));
    }
    assert!(drive.may_write(Role::Coder));
    assert!(drive.may_write(Role::Fixer));
    assert!(!drive.may_write(Role::Reviewer));
    assert!(!drive.may_write(Role::Author));
}

/// The repository notebook of DEC-0005 is only a drive value. It is built here, in a
/// test, from the same constructor any drive uses.
#[test]
fn the_notebook_is_a_plain_drive_value() {
    let mut notebook = Drive::new(
        DriveId::new(2),
        "notebook",
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    );
    notebook.writers = vec![Role::Reviewer];
    assert_eq!(notebook.name, "notebook");
    assert!(notebook.may_write(Role::Reviewer));
    assert!(!notebook.may_write(Role::Coder));
    assert!(!notebook.may_write(Role::Fixer));
    for role in Role::ALL {
        assert!(notebook.may_read(role));
    }
}

/// No code path may single the notebook out: scan the library sources, tests excluded.
#[test]
fn no_library_source_names_the_notebook() {
    let sources = [
        include_str!("../lib.rs"),
        include_str!("../id.rs"),
        include_str!("../role.rs"),
        include_str!("../entity.rs"),
        include_str!("../drive.rs"),
        include_str!("content.rs"),
        include_str!("../progress.rs"),
        include_str!("../flow.rs"),
    ];
    for source in sources {
        assert!(!source.to_lowercase().contains("notebook"));
    }
}

/// Finding 6 of the MIS-0001 review: a writer that cannot read is reported, so the
/// human validating the mission that declares the drive can reject it.
#[test]
fn a_drive_whose_writers_cannot_read_it_is_reported() {
    let drive = drive(
        &[Role::Coder, Role::Reviewer],
        Readers::Only(vec![Role::Reviewer]),
    );
    assert_eq!(
        drive.issues(),
        [DriveIssue::WriterCannotRead {
            drive: DriveId::new(1),
            role: Role::Coder,
        }]
    );
    let text = drive.issues().first().unwrap().to_string();
    assert!(
        text.contains("DRV-0001") && text.contains("coder"),
        "{text}"
    );
}

#[test]
fn drives_whose_writers_read_have_no_issue() {
    assert_eq!(drive(&[Role::Coder], Readers::Everyone).issues(), []);
    assert_eq!(
        drive(&[Role::Coder], Readers::Only(vec![Role::Coder])).issues(),
        []
    );
    assert_eq!(
        Drive::for_mission(DriveId::new(3), MissionId::new(1)).issues(),
        []
    );
    let mut notebook = Drive::new(
        DriveId::new(2),
        "notebook",
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    );
    notebook.writers = vec![Role::Reviewer];
    assert_eq!(notebook.issues(), []);
}

// A drive has its own ref (DEC-0009). The model defines no drive event yet, so its
// snapshot is its definition.

#[test]
fn a_drive_round_trips_through_its_format() {
    let mut shared = drive(
        &[Role::Reviewer],
        Readers::Only(vec![Role::Reviewer, Role::Human(HumanForm::Mcp)]),
    );
    shared.name = "references".to_owned();
    for drive in [
        Drive::for_mission(DriveId::new(1), crate::id::MissionId::new(3)),
        shared,
    ] {
        let text = serde_json::to_string(&drive).unwrap();
        assert!(text.contains(&format!("\"{}\"", drive.id)), "{text}");
        assert_eq!(serde_json::from_str::<Drive>(&text).unwrap(), drive);
    }
    let text = serde_json::to_string(&drive(
        &[],
        Readers::Only(vec![Role::Human(HumanForm::Mcp)]),
    ))
    .unwrap();
    assert!(text.contains("\"human via mcp\""), "{text}");
    assert!(text.contains("\"shared\""), "{text}");
    let text = text.replace("human via mcp", "robot");
    assert!(serde_json::from_str::<Drive>(&text).is_err());
}

#[test]
fn a_drive_is_its_own_snapshot() {
    use crate::progress::Snapshot;
    let drive = Drive::for_mission(DriveId::new(1), crate::id::MissionId::new(3));
    let none: [DriveEvent; 0] = [];
    assert_eq!(drive.replay(&none).unwrap(), drive);
    assert_eq!(drive.validate(), Ok(()));
}
