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
fn a_human_writer_is_checked_as_a_human() {
    let drive = drive(&[Role::Human(HumanForm::Terminal)], Readers::Everyone);
    assert!(drive.may_write(Role::Human(HumanForm::Terminal)));
    assert!(!drive.may_write(Role::Coder));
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

/// Every `.rs` file of the library sources under `dir`, tests excluded.
///
/// This test reads the source tree with `std::fs`: the rule that this crate does no I/O
/// is about the library, and a list built at compile time cannot see a file added later,
/// which is how the hand-written list it replaces went stale.
fn library_sources(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" {
                library_sources(&path, found);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" {
            found.push(path);
        }
    }
}

/// No code path may single the notebook out: scan the library sources, tests excluded.
/// DEC-0018 names the notebook in `drive/caps.rs`, the one file left out.
#[test]
fn no_library_source_names_the_notebook() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    library_sources(&src, &mut found);
    let names: Vec<String> = found
        .iter()
        .map(|path| {
            path.strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    for covered in ["glob.rs", "question.rs", "session.rs", "drive/content.rs"] {
        assert!(
            names.iter().any(|name| name == covered),
            "{covered}: {names:?}"
        );
    }
    for (path, name) in found.iter().zip(&names) {
        if name == "drive/caps.rs" {
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap();
        assert!(!source.to_lowercase().contains("notebook"), "{name}");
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

// A drive has its own ref (DEC-0009). Before any event, its snapshot is its definition.

#[test]
fn a_drive_round_trips_through_its_format() {
    let mut shared = drive(
        &[Role::Reviewer],
        Readers::Only(vec![Role::Reviewer, Role::Human(HumanForm::Terminal)]),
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
        Readers::Only(vec![Role::Human(HumanForm::Terminal)]),
    ))
    .unwrap();
    assert!(text.contains("\"human\""), "{text}");
    assert!(text.contains("\"shared\""), "{text}");
    let text = text.replace("\"human\"", "\"robot\"");
    assert!(serde_json::from_str::<Drive>(&text).is_err());
}

#[test]
fn a_drive_naming_human_via_mcp_does_not_deserialize() {
    let text = serde_json::to_string(&drive(&[], Readers::Only(vec![Role::Reviewer]))).unwrap();
    assert!(text.contains("\"reviewer\""), "{text}");
    let text = text.replace("reviewer", "human via mcp");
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

// MIS-0018: a human cleans the content of a finished mission's drive (DEC-0014).

use crate::flow::MissionState;
use crate::id::MissionId;
use crate::progress::Timestamp;

const UNFINISHED: [MissionState; 5] = [
    MissionState::Draft,
    MissionState::Ready,
    MissionState::Running,
    MissionState::Review,
    MissionState::Problem,
];

fn mission_drive() -> Drive {
    Drive::for_mission(DriveId::new(1), MissionId::new(3))
}

fn owner(state: MissionState) -> [(MissionId, MissionState); 1] {
    [(MissionId::new(3), state)]
}

fn cleaned_at(drive: &Drive, seconds: u64) -> Drive {
    drive
        .apply(&DriveEvent::Cleaned {
            at: Timestamp::from_unix_seconds(seconds),
        })
        .unwrap()
}

#[test]
fn a_cleaned_event_records_when_the_drive_was_cleaned() {
    let drive = mission_drive();
    assert_eq!(drive.cleaned, None);
    let cleaned = cleaned_at(&drive, 40);
    assert_eq!(cleaned.cleaned, Some(Timestamp::from_unix_seconds(40)));
    // Nothing else of the drive changes.
    assert_eq!(
        Drive {
            cleaned: None,
            ..cleaned.clone()
        },
        drive
    );
    let text = serde_json::to_string(&cleaned).unwrap();
    assert_eq!(serde_json::from_str::<Drive>(&text).unwrap(), cleaned);
    let event = serde_json::to_string(&DriveEvent::Cleaned {
        at: Timestamp::from_unix_seconds(40),
    })
    .unwrap();
    assert_eq!(event, r#"{"cleaned":{"at":40}}"#);
}

#[test]
fn a_drive_never_cleaned_reads_and_writes_as_before() {
    let drive = mission_drive();
    let text = serde_json::to_string(&drive).unwrap();
    assert!(!text.contains("cleaned"), "{text}");
    assert_eq!(serde_json::from_str::<Drive>(&text).unwrap(), drive);
}

#[test]
fn a_mission_drive_of_a_done_or_abandoned_mission_may_be_cleaned() {
    let drive = mission_drive();
    for state in [MissionState::Done, MissionState::Abandoned] {
        assert_eq!(
            drive.may_clean(&owner(state), BoundState::None),
            Ok(()),
            "{state}"
        );
    }
    // A shared drive whose lifetime is the mission's follows the same rule.
    let mut shared = Drive::new(
        DriveId::new(2),
        "shared",
        Scope::Shared,
        Lifetime::Mission,
        Layout::Free,
    );
    shared.writers = vec![Role::Coder];
    assert_eq!(
        shared.may_clean(&owner(MissionState::Done), BoundState::None),
        Ok(())
    );
    assert_eq!(
        shared.may_clean(
            &[
                (MissionId::new(3), MissionState::Done),
                (MissionId::new(4), MissionState::Abandoned),
            ],
            BoundState::None
        ),
        Ok(())
    );
}

#[test]
fn a_permanent_drive_is_never_cleaned() {
    let notebook = Drive::new(
        DriveId::new(2),
        "notebook",
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    );
    let refused = Err(CleanRefusal::Permanent {
        drive: DriveId::new(2),
    });
    assert_eq!(notebook.may_clean(&[], BoundState::None), refused);
    for state in [MissionState::Done, MissionState::Abandoned] {
        assert_eq!(
            notebook.may_clean(&owner(state), BoundState::None),
            refused,
            "{state}"
        );
    }
}

#[test]
fn a_drive_of_an_unfinished_mission_is_refused_with_its_state() {
    let drive = mission_drive();
    for state in UNFINISHED {
        let refused = drive.may_clean(&owner(state), BoundState::None);
        assert_eq!(
            refused,
            Err(CleanRefusal::Unfinished {
                drive: DriveId::new(1),
                mission: MissionId::new(3),
                state,
            }),
            "{state}"
        );
        let line = refused.unwrap_err().to_string();
        assert!(line.contains(state.as_str()), "{line}");
        assert!(line.contains("MIS-0003"), "{line}");
    }
    // One unfinished owner among finished ones is enough to refuse, and it is named.
    assert_eq!(
        drive.may_clean(
            &[
                (MissionId::new(3), MissionState::Done),
                (MissionId::new(4), MissionState::Running),
            ],
            BoundState::None
        ),
        Err(CleanRefusal::Unfinished {
            drive: DriveId::new(1),
            mission: MissionId::new(4),
            state: MissionState::Running,
        })
    );
}

#[test]
fn a_drive_no_mission_owns_is_refused() {
    assert_eq!(
        mission_drive().may_clean(&[], BoundState::None),
        Err(CleanRefusal::NoMission {
            drive: DriveId::new(1)
        })
    );
}

#[test]
fn a_cleaned_drive_is_refused_as_already_cleaned() {
    let cleaned = cleaned_at(&mission_drive(), 40);
    for state in [MissionState::Done, MissionState::Abandoned] {
        assert_eq!(
            cleaned.may_clean(&owner(state), BoundState::None),
            Err(CleanRefusal::Cleaned {
                drive: DriveId::new(1),
                at: Timestamp::from_unix_seconds(40),
            }),
            "{state}"
        );
    }
}

#[test]
fn a_second_cleaned_event_is_refused_naming_the_first() {
    let cleaned = cleaned_at(&mission_drive(), 40);
    assert_eq!(
        cleaned.apply(&DriveEvent::Cleaned {
            at: Timestamp::from_unix_seconds(41),
        }),
        Err(Refusal::DriveCleaned {
            drive: DriveId::new(1),
            at: Timestamp::from_unix_seconds(40),
        })
    );
    assert_eq!(
        cleaned.replay(&[DriveEvent::Cleaned {
            at: Timestamp::from_unix_seconds(41),
        }]),
        Err(Refusal::DriveCleaned {
            drive: DriveId::new(1),
            at: Timestamp::from_unix_seconds(40),
        })
    );
}

// MIS-0023: each drive records its own size caps (DEC-0018).

use crate::drive::content::{ContentIssue, DriveEntry, EntryKind};
use crate::progress::Refusal;

const TEN_MB: DriveCaps = DriveCaps {
    bytes: 10_485_760,
    files: 1_000,
};
const FIFTY_MB: DriveCaps = DriveCaps {
    bytes: 52_428_800,
    files: 10_000,
};

fn named(name: &str) -> Drive {
    Drive::new(
        DriveId::new(4),
        name,
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    )
}

/// The drive as a store written before caps existed holds it: the same JSON, no `caps`.
fn without_caps(drive: &Drive) -> String {
    let mut value = serde_json::to_value(drive).unwrap();
    value.as_object_mut().unwrap().remove("caps");
    serde_json::to_string(&value).unwrap()
}

fn sized(path: &str, size: u64) -> DriveEntry {
    DriveEntry {
        path: path.to_owned(),
        size,
        kind: EntryKind::Text,
    }
}

#[test]
fn a_new_drive_records_ten_mebibytes_and_a_thousand_files() {
    for drive in [
        named("scratch"),
        named("references"),
        Drive::for_mission(DriveId::new(1), MissionId::new(3)),
    ] {
        assert_eq!(drive.caps, Some(TEN_MB), "{}", drive.name);
        assert_eq!(drive.caps(), TEN_MB, "{}", drive.name);
        let text = serde_json::to_string(&drive).unwrap();
        assert!(
            text.contains(r#""caps":{"bytes":10485760,"files":1000}"#),
            "{text}"
        );
        assert_eq!(serde_json::from_str::<Drive>(&text).unwrap(), drive);
    }
}

#[test]
fn a_drive_named_notebook_records_fifty_mebibytes_and_ten_thousand_files() {
    let notebook = named("notebook");
    assert_eq!(notebook.caps, Some(FIFTY_MB));
    assert_eq!(notebook.caps(), FIFTY_MB);
    // The name decides, not a likeness to it.
    assert_eq!(named("Notebook").caps(), TEN_MB);
    assert_eq!(named("notebook-old").caps(), TEN_MB);
}

#[test]
fn a_snapshot_without_caps_reads_with_the_defaults_of_its_name_and_writes_back_without_them() {
    for (drive, caps) in [
        (named("scratch"), TEN_MB),
        (
            Drive::for_mission(DriveId::new(1), MissionId::new(3)),
            TEN_MB,
        ),
        (named("notebook"), FIFTY_MB),
    ] {
        let old = without_caps(&drive);
        assert!(!old.contains("caps"), "{old}");
        let read: Drive = serde_json::from_str(&old).unwrap();
        assert_eq!(read.caps, None, "{old}");
        assert_eq!(read.caps(), caps, "{old}");
        let written = serde_json::to_string(&read).unwrap();
        assert!(!written.contains("caps"), "{written}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&written).unwrap(),
            serde_json::from_str::<serde_json::Value>(&old).unwrap()
        );
        let none: [DriveEvent; 0] = [];
        assert_eq!(read.replay(&none).unwrap(), read);
        let cleaned = read
            .replay(&[DriveEvent::Cleaned {
                at: Timestamp::from_unix_seconds(9),
            }])
            .unwrap();
        assert_eq!(cleaned.caps, None);
        assert!(!serde_json::to_string(&cleaned).unwrap().contains("caps"));
    }
}

#[test]
fn a_caps_changed_event_replaces_the_caps() {
    let event = DriveEvent::CapsChanged {
        bytes: 3_000,
        files: 7,
    };
    let wanted = DriveCaps {
        bytes: 3_000,
        files: 7,
    };
    for drive in [
        named("scratch"),
        named("notebook"),
        serde_json::from_str::<Drive>(&without_caps(&named("notebook"))).unwrap(),
    ] {
        let changed = drive.apply(&event).unwrap();
        assert_eq!(changed.caps, Some(wanted));
        assert_eq!(changed.caps(), wanted);
        // Nothing else of the drive changes.
        assert_eq!(
            Drive {
                caps: drive.caps,
                ..changed.clone()
            },
            drive
        );
        let text = serde_json::to_string(&changed).unwrap();
        assert_eq!(serde_json::from_str::<Drive>(&text).unwrap(), changed);
        assert_eq!(drive.replay(std::slice::from_ref(&event)).unwrap(), changed);
    }
    assert_eq!(
        serde_json::to_string(&event).unwrap(),
        r#"{"caps_changed":{"bytes":3000,"files":7}}"#
    );
}

#[test]
fn a_zero_cap_is_refused() {
    let drive = named("scratch");
    let drive_id = drive.id;
    for (bytes, files, cap) in [(0, 5, "bytes"), (5, 0, "files"), (0, 0, "bytes")] {
        let refusal = drive
            .apply(&DriveEvent::CapsChanged { bytes, files })
            .unwrap_err();
        assert_eq!(
            refusal,
            Refusal::ZeroCap {
                drive: drive_id,
                cap
            },
            "{bytes} {files}"
        );
        assert!(refusal.to_string().contains(cap), "{refusal}");
    }
}

#[test]
fn content_issues_judges_by_the_drives_own_caps() {
    let mut drive = named("scratch");
    drive = drive
        .apply(&DriveEvent::CapsChanged {
            bytes: 10,
            files: 2,
        })
        .unwrap();
    assert_eq!(drive.content_issues(&[sized("a", 4), sized("b", 6)]), []);
    assert_eq!(
        drive.content_issues(&[sized("a", 4), sized("b", 7)]),
        [ContentIssue::TooLarge { bytes: 11, max: 10 }]
    );
    assert_eq!(
        drive.content_issues(&[sized("a", 1), sized("b", 1), sized("c", 1)]),
        [ContentIssue::TooManyFiles { files: 3, max: 2 }]
    );

    // Over the old fixed 2 MB and 200 files: the notebook takes it, a drive of 10 MB
    // and 1,000 files takes the 201 files, and refuses 11 MB.
    let notebook = named("notebook");
    let many: Vec<DriveEntry> = (0..201).map(|n| sized(&format!("n{n}"), 1)).collect();
    assert_eq!(notebook.content_issues(&many), []);
    assert_eq!(named("scratch").content_issues(&many), []);
    let large = [sized("big", 11 * 1024 * 1024)];
    assert_eq!(notebook.content_issues(&large), []);
    assert_eq!(
        named("scratch").content_issues(&large),
        [ContentIssue::TooLarge {
            bytes: 11 * 1024 * 1024,
            max: 10_485_760,
        }]
    );
    let thousand_and_one: Vec<DriveEntry> =
        (0..1_001).map(|n| sized(&format!("n{n}"), 1)).collect();
    assert_eq!(
        named("scratch").content_issues(&thousand_and_one),
        [ContentIssue::TooManyFiles {
            files: 1_001,
            max: 1_000,
        }]
    );
    assert_eq!(notebook.content_issues(&thousand_and_one), []);
}

// MIS-0044: a drive record with a zero cap is refused (NB-0081).

#[test]
fn a_drive_with_a_zero_cap_fails_validate() {
    for (bytes, files, cap) in [(0, 1, "bytes"), (1, 0, "files"), (0, 0, "bytes")] {
        let mut zero = drive(&[], Readers::Everyone);
        zero.caps = Some(DriveCaps { bytes, files });
        assert_eq!(
            zero.validate(),
            Err(SnapshotIssue::DriveZeroCap {
                drive: DriveId::new(1),
                cap
            }),
            "{bytes} {files}"
        );
        let text = zero.validate().unwrap_err().to_string();
        assert!(text.contains("DRV-0001") && text.contains(cap), "{text}");
        assert_eq!(text.lines().count(), 1);
    }
    let mut one = drive(&[], Readers::Everyone);
    one.caps = Some(DriveCaps { bytes: 1, files: 1 });
    assert_eq!(one.validate(), Ok(()));
}

// MIS-0085: four scopes (DEC-0047), each with its lifetime, its writers and its cleaning.

use crate::id::{InitiativeId, SessionId};
use crate::initiative::InitiativeStatus;
use crate::progress::SnapshotIssue;

const SCOPES: [Scope; 4] = [
    Scope::Project,
    Scope::Initiative,
    Scope::Mission,
    Scope::Session,
];

fn ini(number: u32) -> InitiativeId {
    InitiativeId::new(number)
}

fn ses(number: u32) -> SessionId {
    SessionId::new(number)
}

/// A drive of `scope` as a human would create it: only the fields its scope takes.
fn of_scope(scope: Scope) -> Drive {
    match scope {
        Scope::Initiative => Drive::for_initiative(DriveId::new(1), ini(1)),
        Scope::Session => Drive::for_session(DriveId::new(1), "work", ses(1), Role::Reviewer),
        Scope::Project => {
            let mut drive = Drive::new(
                DriveId::new(1),
                "refs",
                Scope::Project,
                Lifetime::Permanent,
                Layout::Free,
            );
            drive.writers = Scope::Project.default_writers();
            drive
        }
        Scope::Mission | Scope::Shared => mission_drive(),
    }
}

#[test]
fn shared_reads_as_project_and_the_four_scopes_round_trip() {
    assert_eq!("shared".parse::<Scope>().unwrap(), Scope::Project);
    assert_eq!(Scope::Project.to_string(), "project");
    assert_eq!(Scope::Project.as_str(), "project");
    for scope in SCOPES {
        assert_eq!(scope.to_string().parse::<Scope>().unwrap(), scope);
    }
    assert_eq!(
        Lifetime::Initiative
            .to_string()
            .parse::<Lifetime>()
            .unwrap(),
        Lifetime::Initiative
    );
    // A stored `shared` reads back as `project` and is written back as `project`.
    let mut value = serde_json::to_value(of_scope(Scope::Project)).unwrap();
    value["scope"] = "shared".into();
    let read: Drive = serde_json::from_value(value).unwrap();
    assert_eq!(read.scope, Scope::Project);
    assert_eq!(serde_json::to_value(&read).unwrap()["scope"], "project");
}

#[test]
fn each_scope_has_its_lifetime() {
    assert_eq!(Scope::Project.lifetime(), Lifetime::Permanent);
    assert_eq!(Scope::Initiative.lifetime(), Lifetime::Initiative);
    assert_eq!(Scope::Mission.lifetime(), Lifetime::Mission);
    assert_eq!(Scope::Session.lifetime(), Lifetime::Mission);
}

#[test]
fn each_scope_has_its_default_writers() {
    assert_eq!(Scope::Project.default_writers(), [Role::Reviewer]);
    assert_eq!(
        Scope::Initiative.default_writers(),
        [Role::Author, Role::Reviewer]
    );
    assert_eq!(Scope::Mission.default_writers(), Vec::<Role>::new());
    assert_eq!(Scope::Session.default_writers(), Vec::<Role>::new());
}

#[test]
fn the_constructors_follow_dec_0047_and_dec_0048() {
    let initiative = Drive::for_initiative(DriveId::new(4), ini(2));
    assert_eq!(initiative.name, "INI-0002");
    assert_eq!(initiative.scope, Scope::Initiative);
    assert_eq!(initiative.lifetime, Lifetime::Initiative);
    assert_eq!(initiative.layout, Layout::Free);
    assert_eq!(initiative.writers, [Role::Author, Role::Reviewer]);
    assert_eq!(initiative.initiative, Some(ini(2)));
    assert_eq!(initiative.session, None);
    assert_eq!(initiative.validate(), Ok(()));

    let session = Drive::for_session(DriveId::new(5), "scratch", ses(3), Role::Coder);
    assert_eq!(session.name, "scratch");
    assert_eq!(session.scope, Scope::Session);
    assert_eq!(session.lifetime, Lifetime::Mission);
    assert_eq!(session.layout, Layout::Free);
    assert_eq!(session.writers, [Role::Coder]);
    assert_eq!(session.session, Some(ses(3)));
    assert_eq!(session.initiative, None);
    assert_eq!(session.validate(), Ok(()));
}

#[test]
fn a_drive_that_names_neither_writes_back_as_before() {
    let text = serde_json::to_string(&mission_drive()).unwrap();
    assert!(
        !text.contains("initiative") && !text.contains("session"),
        "{text}"
    );
    let text = serde_json::to_string(&of_scope(Scope::Initiative)).unwrap();
    assert!(text.contains(r#""initiative":"INI-0001""#), "{text}");
    assert_eq!(
        serde_json::from_str::<Drive>(&text).unwrap(),
        of_scope(Scope::Initiative)
    );
    let text = serde_json::to_string(&of_scope(Scope::Session)).unwrap();
    assert!(text.contains(r#""session":"SES-0001""#), "{text}");
}

#[test]
fn validate_refuses_a_binding_the_scope_does_not_match() {
    let id = DriveId::new(1);
    let mut no_initiative = of_scope(Scope::Initiative);
    no_initiative.initiative = None;
    assert_eq!(
        no_initiative.validate(),
        Err(SnapshotIssue::DriveWithoutInitiative { drive: id })
    );
    let mut no_session = of_scope(Scope::Session);
    no_session.session = None;
    assert_eq!(
        no_session.validate(),
        Err(SnapshotIssue::DriveWithoutSession { drive: id })
    );
    for scope in [Scope::Project, Scope::Mission] {
        let mut drive = of_scope(scope);
        assert_eq!(drive.validate(), Ok(()), "{scope}");
        drive.initiative = Some(ini(1));
        assert_eq!(
            drive.validate(),
            Err(SnapshotIssue::DriveForeignInitiative { drive: id }),
            "{scope}"
        );
        drive.initiative = None;
        drive.session = Some(ses(1));
        assert_eq!(
            drive.validate(),
            Err(SnapshotIssue::DriveForeignSession { drive: id }),
            "{scope}"
        );
    }
    let mut both = of_scope(Scope::Initiative);
    both.session = Some(ses(1));
    assert_eq!(
        both.validate(),
        Err(SnapshotIssue::DriveForeignSession { drive: id })
    );
    let mut both = of_scope(Scope::Session);
    both.initiative = Some(ini(1));
    assert_eq!(
        both.validate(),
        Err(SnapshotIssue::DriveForeignInitiative { drive: id })
    );
    for scope in SCOPES {
        assert_eq!(of_scope(scope).validate(), Ok(()), "{scope}");
    }
}

fn human() -> Role {
    Role::Human(HumanForm::Terminal)
}

#[test]
fn the_human_may_save_each_scope_from_anywhere() {
    for scope in SCOPES {
        let drive = of_scope(scope);
        assert!(drive.may_save_from(human(), None, None), "{scope}");
        assert!(
            drive.may_save_from(human(), Some(ses(9)), Some(ini(9))),
            "{scope}"
        );
    }
}

#[test]
fn an_initiative_drive_is_saved_by_the_author_and_by_a_reviewer_of_its_initiative() {
    let drive = of_scope(Scope::Initiative);
    assert!(drive.may_save_from(Role::Author, None, None));
    assert!(drive.may_save_from(Role::Author, Some(ses(1)), Some(ini(9))));
    assert!(drive.may_save_from(Role::Reviewer, Some(ses(1)), Some(ini(1))));
    assert!(!drive.may_save_from(Role::Reviewer, Some(ses(1)), Some(ini(2))));
    assert!(!drive.may_save_from(Role::Reviewer, Some(ses(1)), None));
    assert!(!drive.may_save_from(Role::Reviewer, None, None));
    for role in [Role::Coder, Role::Fixer] {
        assert!(
            !drive.may_save_from(role, Some(ses(1)), Some(ini(1))),
            "{role}"
        );
        assert!(!drive.may_save_from(role, None, None), "{role}");
    }
}

#[test]
fn a_session_drive_is_saved_from_its_session_only() {
    let drive = of_scope(Scope::Session);
    assert!(drive.may_save_from(Role::Reviewer, Some(ses(1)), None));
    assert!(drive.may_save_from(Role::Reviewer, Some(ses(1)), Some(ini(4))));
    assert!(!drive.may_save_from(Role::Reviewer, Some(ses(2)), None));
    assert!(!drive.may_save_from(Role::Reviewer, None, None));
    // The session is the drive's, but the role is not its writer.
    assert!(!drive.may_save_from(Role::Coder, Some(ses(1)), None));
}

#[test]
fn a_project_or_mission_drive_is_saved_as_may_save_says() {
    for scope in [Scope::Project, Scope::Mission] {
        let drive = of_scope(scope);
        for role in Role::ALL {
            for (session, initiative) in [(None, None), (Some(ses(1)), Some(ini(1)))] {
                assert_eq!(
                    drive.may_save_from(role, session, initiative),
                    drive.may_save(role),
                    "{scope} {role}"
                );
            }
        }
    }
    assert!(of_scope(Scope::Project).may_write(Role::Reviewer));
    assert!(of_scope(Scope::Mission).may_save_from(Role::Coder, None, None));
}

const SIX_UNDER_WAY: [MissionState; 6] = [
    MissionState::Draft,
    MissionState::Ready,
    MissionState::Running,
    MissionState::Review,
    MissionState::Problem,
    MissionState::Held,
];

#[test]
fn a_project_drive_is_never_cleaned() {
    let mut drive = of_scope(Scope::Project);
    assert_eq!(
        drive.may_clean(&[], BoundState::None),
        Err(CleanRefusal::Permanent {
            drive: DriveId::new(1)
        })
    );
    // A stored lifetime of `mission` does not make it cleanable.
    drive.lifetime = Lifetime::Mission;
    for owners in [vec![], owner(MissionState::Done).to_vec()] {
        assert_eq!(
            drive.may_clean(&owners, BoundState::None),
            Err(CleanRefusal::Project {
                drive: DriveId::new(1)
            })
        );
    }
    // `permanent` is judged before the scope, and a cleaned drive after it.
    let mut cleaned = cleaned_at(&drive, 5);
    assert_eq!(
        cleaned.may_clean(&[], BoundState::None),
        Err(CleanRefusal::Project {
            drive: DriveId::new(1)
        })
    );
    cleaned.lifetime = Lifetime::Permanent;
    assert_eq!(
        cleaned.may_clean(&[], BoundState::None),
        Err(CleanRefusal::Permanent {
            drive: DriveId::new(1)
        })
    );
}

#[test]
fn an_initiative_drive_is_cleaned_once_its_initiative_is_over() {
    let drive = of_scope(Scope::Initiative);
    let id = DriveId::new(1);
    assert_eq!(
        drive.may_clean(&[], BoundState::None),
        Err(CleanRefusal::NoInitiative { drive: id })
    );
    for status in [InitiativeStatus::Draft, InitiativeStatus::Active] {
        let refused = drive.may_clean(&[], BoundState::Initiative(status));
        assert_eq!(
            refused,
            Err(CleanRefusal::InitiativeOpen {
                drive: id,
                initiative: ini(1),
                status
            }),
            "{status}"
        );
        let line = refused.unwrap_err().to_string();
        assert!(
            line.contains("INI-0001") && line.contains(status.as_str()),
            "{line}"
        );
    }
    for status in [InitiativeStatus::Done, InitiativeStatus::Abandoned] {
        assert_eq!(
            drive.may_clean(&[], BoundState::Initiative(status)),
            Ok(()),
            "{status}"
        );
        assert_eq!(
            drive.may_clean(&owner(MissionState::Done), BoundState::Initiative(status)),
            Ok(()),
            "{status}"
        );
        // A mission under way that declares the drive keeps it.
        assert_eq!(
            drive.may_clean(
                &owner(MissionState::Running),
                BoundState::Initiative(status)
            ),
            Err(CleanRefusal::Unfinished {
                drive: id,
                mission: MissionId::new(3),
                state: MissionState::Running
            }),
            "{status}"
        );
    }
    // A cleaned drive is refused as cleaned, whatever its initiative.
    assert!(matches!(
        cleaned_at(&drive, 5).may_clean(&[], BoundState::Initiative(InitiativeStatus::Done)),
        Err(CleanRefusal::Cleaned { .. })
    ));
}

#[test]
fn a_session_drive_is_cleaned_once_its_missions_are_over() {
    let drive = of_scope(Scope::Session);
    let id = DriveId::new(1);
    let mission = MissionId::new(3);
    assert_eq!(
        drive.may_clean(&[], BoundState::None),
        Err(CleanRefusal::NoSession { drive: id })
    );
    // An initiative's state does not stand for a session's.
    assert_eq!(
        drive.may_clean(&[], BoundState::Initiative(InitiativeStatus::Done)),
        Err(CleanRefusal::NoSession { drive: id })
    );
    for state in SIX_UNDER_WAY {
        assert_eq!(
            drive.may_clean(&[], BoundState::Session(mission, state)),
            Err(CleanRefusal::Unfinished {
                drive: id,
                mission,
                state
            }),
            "{state}"
        );
    }
    for state in [MissionState::Done, MissionState::Abandoned] {
        assert_eq!(
            drive.may_clean(&[], BoundState::Session(mission, state)),
            Ok(()),
            "{state}"
        );
    }
    // A mission that declares the drive and is under way keeps it, named.
    assert_eq!(
        drive.may_clean(
            &[(MissionId::new(4), MissionState::Review)],
            BoundState::Session(mission, MissionState::Done)
        ),
        Err(CleanRefusal::Unfinished {
            drive: id,
            mission: MissionId::new(4),
            state: MissionState::Review
        })
    );
}

#[test]
fn a_mission_drive_is_cleaned_as_before_whatever_binds_it() {
    let drive = mission_drive();
    for bound in [
        BoundState::None,
        BoundState::Initiative(InitiativeStatus::Active),
        BoundState::Session(MissionId::new(9), MissionState::Running),
    ] {
        assert_eq!(drive.may_clean(&owner(MissionState::Done), bound), Ok(()));
        assert_eq!(
            drive.may_clean(&[], bound),
            Err(CleanRefusal::NoMission {
                drive: DriveId::new(1)
            })
        );
        assert!(matches!(
            drive.may_clean(&owner(MissionState::Running), bound),
            Err(CleanRefusal::Unfinished { .. })
        ));
    }
}
