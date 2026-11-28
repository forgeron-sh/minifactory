//! MIS-0023: the store judges each drive's content by the drive's own caps (DEC-0018),
//! on save, on restore and on reading a save, never by one fixed cap.

use std::path::Path;

use minifactory_model::{ContentIssue, Drive, DriveEvent, DriveId, Layout, Lifetime, Role, Scope};
use minifactory_store::layout::content_ref;
use minifactory_store::{Record, Store, StoreError};

use crate::common::*;
use crate::drives::{Folder, HUMAN, create_drive, drv, fill};

const MB: usize = 1024 * 1024;

/// A free drive `n` named `name`, with the caps of its name.
fn named(store: &Store, n: u32, name: &str) -> DriveId {
    let mut drive = Drive::new(
        drv(n),
        name,
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    );
    drive.writers = vec![Role::Reviewer];
    create_drive(store, drive);
    drv(n)
}

fn set_caps(store: &Store, id: DriveId, bytes: u64, files: u64) {
    let head = store.head(id).unwrap();
    store
        .append::<Drive>(
            id,
            head,
            &Record::Event(DriveEvent::CapsChanged { bytes, files }),
            HUMAN_ACTOR,
        )
        .unwrap();
}

/// Over 10 MB in total, over the old fixed 2 MB in one file.
fn fill_large(folder: &Path) {
    let block = vec![b'a'; 3 * MB];
    for n in 0..4 {
        fill(folder, &[(&format!("big/{n}.txt"), &block)]);
    }
}

/// 1,001 files: over the old 200 and over the 1,000 of an ordinary drive.
fn fill_many(folder: &Path) {
    for n in 0..1_001 {
        fill(folder, &[(&format!("notes/{n:04}.md"), b"x")]);
    }
}

/// The issues a refused save names, after checking that nothing moved.
fn refused_save(repo: &Repo, store: &Store, id: DriveId, folder: &Path) -> Vec<ContentIssue> {
    let refs = repo.minifactory_refs();
    let err = store
        .save_drive(id, folder, HUMAN, store.drive_head(id).unwrap(), "refused")
        .unwrap_err();
    assert_eq!(repo.minifactory_refs(), refs);
    let line = err.to_string();
    match err {
        StoreError::DriveContent { issues, .. } => {
            for issue in &issues {
                assert!(line.contains(&issue.to_string()), "{line}");
            }
            issues
        }
        other => panic!("not a content refusal: {other}"),
    }
}

const LARGE_BYTES: u64 = 12 * 1024 * 1024;

#[test]
fn the_notebook_accepts_a_save_an_ordinary_drive_refuses() {
    let repo = Repo::new();
    let store = repo.store();
    let notebook = named(&store, 1, "notebook");
    let ordinary = named(&store, 2, "references");

    let large = Folder::new();
    fill_large(&large.path);
    let saved = store
        .save_drive(notebook, &large.path, HUMAN, None, "large")
        .unwrap();
    assert_eq!(saved.size.bytes, LARGE_BYTES);
    assert_eq!(
        refused_save(&repo, &store, ordinary, &large.path),
        [ContentIssue::TooLarge {
            bytes: LARGE_BYTES,
            max: 10_485_760,
        }]
    );

    let many = Folder::new();
    fill_many(&many.path);
    let saved = store
        .save_drive(notebook, &many.path, HUMAN, Some(saved.head), "many")
        .unwrap();
    assert_eq!(saved.size.files, 1_001);
    assert_eq!(
        refused_save(&repo, &store, ordinary, &many.path),
        [ContentIssue::TooManyFiles {
            files: 1_001,
            max: 1_000,
        }]
    );
}

#[test]
fn raised_caps_accept_what_was_refused() {
    let repo = Repo::new();
    let store = repo.store();
    let id = named(&store, 1, "references");
    let large = Folder::new();
    fill_large(&large.path);
    assert_eq!(
        refused_save(&repo, &store, id, &large.path),
        [ContentIssue::TooLarge {
            bytes: LARGE_BYTES,
            max: 10_485_760,
        }]
    );
    set_caps(&store, id, 20 * 1024 * 1024, 1_000);
    let saved = store
        .save_drive(id, &large.path, HUMAN, None, "raised bytes")
        .unwrap();
    assert!(saved.written);

    let many = Folder::new();
    fill_many(&many.path);
    assert_eq!(
        refused_save(&repo, &store, id, &many.path),
        [ContentIssue::TooManyFiles {
            files: 1_001,
            max: 1_000,
        }]
    );
    set_caps(&store, id, 20 * 1024 * 1024, 2_000);
    let saved = store
        .save_drive(id, &many.path, HUMAN, Some(saved.head), "raised files")
        .unwrap();
    assert_eq!(saved.size.files, 1_001);
}

#[test]
fn lowered_caps_refuse_the_next_save_naming_the_cap() {
    let repo = Repo::new();
    let store = repo.store();
    let id = named(&store, 1, "references");
    let folder = Folder::new();
    fill(
        &folder.path,
        &[("a.md", &[b'a'; 40]), ("b.md", &[b'b'; 40]), ("c.md", b"c")],
    );
    let saved = store
        .save_drive(id, &folder.path, HUMAN, None, "before")
        .unwrap();
    assert_eq!(saved.size.bytes, 81);

    set_caps(&store, id, 50, 1_000);
    fill(&folder.path, &[("c.md", b"cc")]);
    let issues = refused_save(&repo, &store, id, &folder.path);
    assert_eq!(issues, [ContentIssue::TooLarge { bytes: 82, max: 50 }]);
    assert!(issues[0].to_string().contains("cap of 50"), "{issues:?}");

    set_caps(&store, id, 1_000, 2);
    let issues = refused_save(&repo, &store, id, &folder.path);
    assert_eq!(issues, [ContentIssue::TooManyFiles { files: 3, max: 2 }]);
    assert!(issues[0].to_string().contains("cap of 2"), "{issues:?}");
}

#[test]
fn restore_and_reading_a_save_judge_by_the_drives_caps() {
    let repo = Repo::new();
    let store = repo.store();
    let id = named(&store, 1, "notebook");
    let folder = Folder::new();
    fill_large(&folder.path);
    fill_many(&folder.path);
    store
        .save_drive(id, &folder.path, HUMAN, None, "over the old cap")
        .unwrap();

    // Over the old fixed 2 MB and 200 files, within the notebook's caps.
    let restored = folder.sibling("restored");
    store
        .restore_drive(id, &restored, Role::Coder, false)
        .unwrap();
    let files = store.drive_save_files(id, 1, Role::Coder).unwrap();
    assert_eq!(files.len(), 1_005);
    assert_eq!(store.verify_contents().unwrap(), []);

    // Lowered below what the save holds, every reader of the save judges by the new cap.
    set_caps(&store, id, 50 * 1024 * 1024, 1_000);
    let cap = ContentIssue::TooManyFiles {
        files: 1_005,
        max: 1_000,
    };
    let names_the_cap = |err: StoreError| match err {
        StoreError::DriveContent { issues, .. } => assert_eq!(issues, std::slice::from_ref(&cap)),
        other => panic!("not a content refusal: {other}"),
    };
    names_the_cap(
        store
            .restore_drive(id, &folder.sibling("again"), Role::Coder, false)
            .unwrap_err(),
    );
    names_the_cap(store.drive_save_files(id, 1, Role::Coder).unwrap_err());
    let flagged = store.verify_contents().unwrap();
    assert_eq!(flagged.len(), 1, "{flagged:?}");
    assert_eq!(flagged[0].reference, content_ref(id));
    assert!(flagged[0].reason.contains("cap of 1000"), "{flagged:?}");
}
