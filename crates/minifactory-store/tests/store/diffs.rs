//! MIS-0012 milestone 1: the files of one save of a drive, read under the drive's
//! readers rule, without writing anything.

use minifactory_model::{Drive, DriveId, Layout, Lifetime, Readers, Role, Scope};
use minifactory_store::{Store, StoreError};

use crate::common::*;
use crate::drives::{Folder, HUMAN, create_drive, drv, fill, free_drive};

type Files = Vec<(String, Vec<u8>)>;

fn expected(files: &[(&str, &[u8])]) -> Files {
    files
        .iter()
        .map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()))
        .collect()
}

/// What a call must leave as it was: the refs, the objects and the working tree.
fn written(repo: &Repo) -> (Vec<(String, String)>, String, String) {
    (
        repo.minifactory_refs(),
        repo.git(&["count-objects", "-v"]),
        repo.git(&["status", "--porcelain", "--ignored"]),
    )
}

/// The first save of a drive: three files, one of them in a folder.
const FIRST: &[(&str, &[u8])] = &[
    ("b/c.txt", b"c\n"),
    ("gone.md", b"gone\n"),
    ("notes.md", b"# Notes\n"),
];

/// The second: `notes.md` modified, `gone.md` removed, `a.md` added.
const SECOND: &[(&str, &[u8])] = &[
    ("a.md", b"new\n"),
    ("b/c.txt", b"c\n"),
    ("notes.md", b"# Notes\n\nMore.\n"),
];

/// Saves `FIRST`, then `SECOND`, as the coder, through a folder.
fn two_saves(store: &Store, id: DriveId) {
    let folder = Folder::new();
    fill(&folder.path, FIRST);
    let first = store
        .save_drive(id, &folder.path, Role::Coder, None, "first")
        .unwrap();
    std::fs::remove_file(folder.path.join("gone.md")).unwrap();
    fill(&folder.path, SECOND);
    store
        .save_drive(id, &folder.path, Role::Coder, Some(first.head), "second")
        .unwrap();
}

#[test]
fn each_save_returns_exactly_its_files_and_bytes_sorted_by_path() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    two_saves(&store, id);
    let before = written(&repo);

    assert_eq!(store.drive_save_files(id, 0, Role::Coder).unwrap(), []);
    assert_eq!(
        store.drive_save_files(id, 1, Role::Coder).unwrap(),
        expected(FIRST)
    );
    // The last save.
    assert_eq!(
        store.drive_save_files(id, 2, Role::Coder).unwrap(),
        expected(SECOND)
    );
    assert_eq!(written(&repo), before);
}

#[test]
fn files_come_sorted_by_path_whatever_the_order_of_the_tree() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    // Git orders a tree `a` as `a/`, after `a.md` and before `a0.md`.
    fill(
        &folder.path,
        &[("a0.md", b"3\n"), ("a/x.md", b"2\n"), ("a.md", b"1\n")],
    );
    store
        .save_drive(id, &folder.path, Role::Coder, None, "first")
        .unwrap();
    let paths: Vec<String> = store
        .drive_save_files(id, 1, Role::Coder)
        .unwrap()
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    let mut sorted = paths.clone();
    sorted.sort();
    assert_eq!(paths, sorted);
    assert_eq!(paths, ["a.md", "a/x.md", "a0.md"]);
}

#[test]
fn a_drive_never_saved_returns_nothing_for_save_zero_and_refuses_save_one() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let before = written(&repo);

    assert_eq!(store.drive_save_files(id, 0, Role::Coder).unwrap(), []);
    let err = store.drive_save_files(id, 1, Role::Coder).unwrap_err();
    assert!(
        matches!(err, StoreError::NoSuchSave { drive, save: 1, saves: 0 } if drive == id),
        "{err}"
    );
    let line = err.to_string();
    assert!(
        line.contains("DRV-0001") && line.contains("0 saves"),
        "{line}"
    );
    assert_eq!(written(&repo), before);
}

#[test]
fn a_save_number_past_the_last_is_refused_naming_the_drive_and_its_saves() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    two_saves(&store, id);
    let before = written(&repo);

    for save in [3, 4, usize::MAX] {
        let err = store.drive_save_files(id, save, Role::Coder).unwrap_err();
        assert!(
            matches!(err, StoreError::NoSuchSave { drive, save: asked, saves: 2 } if drive == id && asked == save),
            "{err}"
        );
        let line = err.to_string();
        assert!(
            line.contains("DRV-0001") && line.contains("2 saves"),
            "{line}"
        );
        assert_eq!(line.lines().count(), 1, "{line}");
    }
    assert_eq!(written(&repo), before);
}

#[test]
fn a_role_outside_the_readers_reads_nothing_and_a_reader_reads() {
    let repo = Repo::new();
    let store = repo.store();
    let mut drive = Drive::new(
        drv(1),
        "private",
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    );
    drive.writers = vec![Role::Coder];
    drive.readers = Readers::Only(vec![Role::Reviewer]);
    create_drive(&store, drive);
    two_saves(&store, drv(1));
    let before = written(&repo);

    // Refused before the save number is looked at: in range, save 0, and past the last.
    for role in [Role::Coder, Role::Author, Role::Fixer] {
        for save in [0, 1, 2, 3] {
            let err = store.drive_save_files(drv(1), save, role).unwrap_err();
            assert!(
                matches!(
                    err,
                    StoreError::DriveRefused { drive, role: refused, action: "read", .. }
                        if drive == drv(1) && refused == role
                ),
                "{role} save {save}: {err}"
            );
            let line = err.to_string();
            assert!(
                line.contains(role.as_str()) && line.contains("reviewer"),
                "{line}"
            );
        }
    }
    for role in [
        Role::Reviewer,
        HUMAN,
        Role::Human(minifactory_model::HumanForm::Mcp),
    ] {
        assert_eq!(
            store.drive_save_files(drv(1), 2, role).unwrap(),
            expected(SECOND),
            "{role}"
        );
    }
    assert_eq!(written(&repo), before);
}

#[test]
fn on_a_drive_everyone_reads_every_role_reads() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    two_saves(&store, id);
    let before = written(&repo);
    for role in Role::ALL {
        assert_eq!(
            store.drive_save_files(id, 1, role).unwrap(),
            expected(FIRST),
            "{role}"
        );
    }
    assert_eq!(written(&repo), before);
}

#[test]
fn a_drive_that_does_not_exist_gets_the_error_of_a_restore() {
    let repo = Repo::new();
    let store = repo.store();
    let before = written(&repo);
    let restore = store
        .restore_drive(drv(1), &Folder::new().sibling("x"), HUMAN, false)
        .unwrap_err();
    assert!(matches!(restore, StoreError::Missing { .. }), "{restore}");
    for save in [0, 1] {
        let err = store.drive_save_files(drv(1), save, HUMAN).unwrap_err();
        assert!(matches!(err, StoreError::Missing { .. }), "{err}");
        assert_eq!(err.to_string(), restore.to_string());
    }
    assert_eq!(written(&repo), before);
}
