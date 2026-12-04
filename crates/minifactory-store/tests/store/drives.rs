//! MIS-0008 milestone 2: a drive's content is a chain of commits on its own ref, one per
//! save, whose tree is the folder. A save is a compare-and-swap against the head the
//! folder was restored at, and a restore writes the head's files and nothing else.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use minifactory_model::drive::DriveCaps;
use minifactory_model::{
    ContentIssue, Drive, DriveId, HumanForm, Layout, MissionId, Readers, Role, Scope,
};
use minifactory_store::layout::{content_ref, ref_of};
use minifactory_store::{Record, Store, StoreError};

use crate::common::*;

pub const HUMAN: Role = Role::Human(HumanForm::Terminal);

pub fn drv(n: u32) -> DriveId {
    DriveId::new(n)
}

/// Creates `drive` through the store, allocating its identifier first.
pub fn create_drive(store: &Store, drive: Drive) {
    allocated_up_to(store, drive.id);
    store
        .append::<Drive>(drive.id, None, &Record::Created(drive), HUMAN_ACTOR)
        .unwrap();
}

/// A free drive DRV-0001 that the coder writes and everyone reads.
pub fn free_drive(store: &Store) -> DriveId {
    let mut drive = Drive::new(drv(1), "scratch", Scope::Project, Layout::Free);
    drive.writers = vec![Role::Coder];
    create_drive(store, drive);
    drv(1)
}

/// The mission drive of MIS-0001, DRV-0001.
pub fn mission_drive(store: &Store) -> DriveId {
    create_drive(store, Drive::for_mission(drv(1), MissionId::new(1)));
    drv(1)
}

/// Writes each `(path, text)` under `folder`.
pub fn fill(folder: &Path, files: &[(&str, &[u8])]) {
    for (path, bytes) in files {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
}

/// Every file under `folder`, by its path from it with `/`, and its bytes.
pub fn files_of(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let relative = path.strip_prefix(root).unwrap();
                let name = relative
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                files.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(folder, folder, &mut files);
    files
}

/// Every file of the tree of `reference`, by path, and its bytes, read with git.
pub fn files_at(repo: &Path, reference: &str) -> BTreeMap<String, Vec<u8>> {
    let listing = git(repo, &["ls-tree", "-r", "--name-only", "-z", reference]);
    listing
        .split('\0')
        .filter(|name| !name.is_empty())
        .map(|name| {
            let bytes = std::process::Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(["cat-file", "blob", &format!("{reference}:{name}")])
                .output()
                .unwrap()
                .stdout;
            (name.to_owned(), bytes)
        })
        .collect()
}

pub fn count_commits(repo: &Path, reference: &str) -> usize {
    git(repo, &["rev-list", "--count", reference])
        .parse()
        .unwrap()
}

/// The number of objects in the repository, loose and packed.
fn objects(repo: &Path) -> String {
    git(repo, &["count-objects", "-v"])
}

/// Whether a read-only folder refuses a new file here: not for root.
pub fn permissions_enforced(probe: &Path) -> bool {
    std::fs::create_dir(probe).unwrap();
    let mut permissions = std::fs::metadata(probe).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(probe, permissions).unwrap();
    std::fs::write(probe.join("x"), "x").is_err()
}

/// A folder in its own temporary directory.
pub struct Folder {
    _dir: tempfile::TempDir,
    pub path: PathBuf,
}

impl Folder {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("DRV-0001");
        std::fs::create_dir(&path).unwrap();
        Self { _dir: dir, path }
    }

    /// A path next to the folder, which does not exist yet.
    pub fn sibling(&self, name: &str) -> PathBuf {
        self.path.parent().unwrap().join(name)
    }
}

const NOTES: &[(&str, &[u8])] = &[
    ("notes.md", b"# Notes\n"),
    ("a/b/deep.txt", "\u{e9}t\u{e9}\n".as_bytes()),
    ("a/empty.md", b""),
];

#[test]
fn a_save_writes_one_commit_whose_tree_equals_the_folder() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, NOTES);
    assert_eq!(store.drive_head(id).unwrap(), None);

    let saved = store
        .save_drive(id, &folder.path, Role::Coder, None, "first notes")
        .unwrap();
    assert!(saved.written);
    let reference = content_ref(id);
    assert_eq!(reference, "refs/minifactory/drive-content/DRV-0001");
    assert_eq!(repo.ref_target(&reference).unwrap(), saved.head.to_string());
    assert_eq!(store.drive_head(id).unwrap(), Some(saved.head));
    assert_eq!(count_commits(&repo.path, &reference), 1);
    assert_eq!(files_at(&repo.path, &reference), files_of(&folder.path));
    // The tree holds the folder only: no event.json or state.json.
    assert_eq!(
        git(&repo.path, &["ls-tree", "--name-only", &reference]),
        "a\nnotes.md"
    );
    assert_eq!(saved.size.files, 3);
    assert_eq!(saved.size.bytes, 8 + 6);
    // The drive's entity ref is untouched.
    assert_eq!(count_commits(&repo.path, &ref_of(id)), 1);

    // Unchanged: no second commit, same head.
    let again = store
        .save_drive(id, &folder.path, Role::Coder, Some(saved.head), "again")
        .unwrap();
    assert!(!again.written);
    assert_eq!(again.head, saved.head);
    assert_eq!(count_commits(&repo.path, &reference), 1);

    // Changed: one more commit, after the first.
    fill(&folder.path, &[("notes.md", b"# Notes\n\nMore.\n")]);
    std::fs::remove_file(folder.path.join("a/empty.md")).unwrap();
    let second = store
        .save_drive(id, &folder.path, Role::Coder, Some(saved.head), "more")
        .unwrap();
    assert!(second.written);
    assert_eq!(count_commits(&repo.path, &reference), 2);
    assert_eq!(
        git(&repo.path, &["rev-parse", &format!("{reference}^")]),
        saved.head.to_string()
    );
    assert_eq!(files_at(&repo.path, &reference), files_of(&folder.path));

    let history = store.drive_history(id).unwrap();
    let heads: Vec<_> = history.iter().map(|save| save.head).collect();
    assert_eq!(heads, [saved.head, second.head]);
    let messages: Vec<&str> = history.iter().map(|save| save.message.as_str()).collect();
    assert_eq!(messages, ["first notes", "more"]);
    let size = store.drive_size(id).unwrap().unwrap();
    assert_eq!((size.files, size.bytes), (2, 15 + 6));
}

#[test]
fn a_restore_reproduces_the_folder_byte_for_byte() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, NOTES);
    let saved = store
        .save_drive(id, &folder.path, Role::Coder, None, "notes")
        .unwrap();

    let destination = folder.sibling("restored");
    assert_eq!(
        store
            .restore_drive(id, &destination, Role::Coder, false)
            .unwrap(),
        Some(saved.head)
    );
    assert_eq!(files_of(&destination), files_of(&folder.path));

    // Over a folder that holds other files: they are gone, the saved ones are back.
    fill(
        &destination,
        &[("stale.md", b"stale"), ("notes.md", b"changed")],
    );
    store
        .restore_drive(id, &destination, Role::Coder, false)
        .unwrap();
    assert_eq!(files_of(&destination), files_of(&folder.path));
    assert!(
        !std::fs::metadata(destination.join("notes.md"))
            .unwrap()
            .permissions()
            .readonly()
    );
}

#[test]
fn a_restore_asked_read_only_leaves_no_file_or_folder_writable() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, NOTES);
    store
        .save_drive(id, &folder.path, Role::Coder, None, "notes")
        .unwrap();

    let destination = folder.sibling("read-only");
    store
        .restore_drive(id, &destination, Role::Reviewer, true)
        .unwrap();
    assert_eq!(files_of(&destination), files_of(&folder.path));
    for path in ["notes.md", "a/b/deep.txt", "a/empty.md", "a", "a/b", ""] {
        let metadata = std::fs::metadata(destination.join(path)).unwrap();
        assert!(metadata.permissions().readonly(), "{path:?}");
    }
    // Root writes through permissions, so the write is tried where they are enforced.
    if permissions_enforced(&folder.sibling("probe")) {
        assert!(std::fs::write(destination.join("new.md"), "x").is_err());
        assert!(std::fs::write(destination.join("notes.md"), "x").is_err());
    }

    // A later restore replaces a read-only folder all the same.
    store
        .restore_drive(id, &destination, Role::Coder, false)
        .unwrap();
    assert!(
        !std::fs::metadata(destination.join("notes.md"))
            .unwrap()
            .permissions()
            .readonly()
    );
}

#[test]
fn a_restore_of_a_drive_never_saved_makes_an_empty_folder() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    let destination = folder.sibling("nothing");
    assert_eq!(
        store
            .restore_drive(id, &destination, Role::Coder, false)
            .unwrap(),
        None
    );
    assert!(destination.is_dir());
    assert_eq!(files_of(&destination), BTreeMap::new());
}

#[test]
fn a_save_whose_expected_head_is_stale_is_refused_naming_the_new_head_and_writes_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let first = Folder::new();
    fill(&first.path, &[("a.md", b"first writer\n")]);
    let won = store
        .save_drive(id, &first.path, Role::Coder, None, "first")
        .unwrap();

    // A second writer restored nothing, then wrote: its expected head is stale.
    let second = Folder::new();
    fill(&second.path, &[("b.md", b"second writer\n")]);
    let refs = repo.minifactory_refs();
    let before = objects(&repo.path);
    let err = store
        .save_drive(id, &second.path, Role::Coder, None, "second")
        .unwrap_err();
    match &err {
        StoreError::DriveMoved {
            reference,
            expected,
            actual,
        } => {
            assert_eq!(reference, &content_ref(id));
            assert_eq!(*expected, None);
            assert_eq!(*actual, Some(won.head));
        }
        other => panic!("not a moved drive: {other}"),
    }
    let line = err.to_string();
    assert!(line.contains(&won.head.to_string()), "{line}");
    assert_eq!(line.lines().count(), 1);
    assert_eq!(repo.minifactory_refs(), refs);
    assert_eq!(objects(&repo.path), before);

    // Also when the stale head is a real one.
    fill(&first.path, &[("a.md", b"first writer, again\n")]);
    let moved = store
        .save_drive(id, &first.path, Role::Coder, Some(won.head), "again")
        .unwrap();
    let err = store
        .save_drive(id, &second.path, Role::Coder, Some(won.head), "late")
        .unwrap_err();
    assert!(
        matches!(err, StoreError::DriveMoved { actual: Some(actual), .. } if actual == moved.head),
        "{err}"
    );
    assert_eq!(
        files_at(&repo.path, &content_ref(id)),
        files_of(&first.path)
    );
}

#[test]
fn a_role_outside_writers_cannot_save_and_one_outside_readers_cannot_restore() {
    let repo = Repo::new();
    let store = repo.store();
    let mut drive = Drive::new(drv(1), "scratch", Scope::Project, Layout::Free);
    drive.writers = vec![Role::Coder];
    drive.readers = Readers::Only(vec![Role::Coder, Role::Reviewer]);
    create_drive(&store, drive);
    let folder = Folder::new();
    fill(&folder.path, &[("a.md", b"a\n")]);

    for role in [Role::Reviewer, Role::Fixer, Role::Author] {
        let err = store
            .save_drive(drv(1), &folder.path, role, None, "no")
            .unwrap_err();
        assert!(
            matches!(err, StoreError::DriveRefused { drive, role: refused, .. } if drive == drv(1) && refused == role),
            "{err}"
        );
        let line = err.to_string();
        assert!(
            line.contains(role.as_str()) && line.contains("DRV-0001"),
            "{line}"
        );
    }
    assert_eq!(store.drive_head(drv(1)).unwrap(), None);
    let saved = store
        .save_drive(drv(1), &folder.path, HUMAN, None, "the human")
        .unwrap();
    fill(&folder.path, &[("b.md", b"b\n")]);
    store
        .save_drive(
            drv(1),
            &folder.path,
            Role::Coder,
            Some(saved.head),
            "the coder",
        )
        .unwrap();

    for role in [Role::Fixer, Role::Author] {
        let destination = folder.sibling(role.as_str());
        let err = store
            .restore_drive(drv(1), &destination, role, false)
            .unwrap_err();
        assert!(
            matches!(err, StoreError::DriveRefused { role: refused, .. } if refused == role),
            "{err}"
        );
        assert!(!destination.exists());
    }
    for role in [Role::Reviewer, Role::Coder, HUMAN] {
        let destination = folder.sibling(&format!("as-{role}"));
        store
            .restore_drive(drv(1), &destination, role, false)
            .unwrap();
        assert_eq!(files_of(&destination), files_of(&folder.path));
    }
}

#[test]
fn a_save_or_restore_of_a_drive_that_does_not_exist_is_refused() {
    let repo = Repo::new();
    let store = repo.store();
    let folder = Folder::new();
    fill(&folder.path, &[("a.md", b"a\n")]);
    let err = store
        .save_drive(drv(1), &folder.path, HUMAN, None, "no")
        .unwrap_err();
    assert!(matches!(err, StoreError::Missing { .. }), "{err}");
    let err = store
        .restore_drive(drv(1), &folder.sibling("x"), HUMAN, false)
        .unwrap_err();
    assert!(matches!(err, StoreError::Missing { .. }), "{err}");
    assert_eq!(repo.minifactory_refs(), []);
}

/// What a refused save must leave: no ref moved, and the error naming every issue.
fn refused(repo: &Repo, store: &Store, id: DriveId, folder: &Path) -> Vec<ContentIssue> {
    let refs = repo.minifactory_refs();
    let err = store
        .save_drive(id, folder, HUMAN, store.drive_head(id).unwrap(), "refused")
        .unwrap_err();
    assert_eq!(repo.minifactory_refs(), refs);
    let line = err.to_string();
    assert_eq!(line.lines().count(), 1, "{line}");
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

#[test]
fn a_save_is_refused_naming_every_file_outside_the_rules() {
    let repo = Repo::new();
    let store = repo.store();
    let id = mission_drive(&store);
    let folder = Folder::new();
    fill(
        &folder.path,
        &[
            ("findings/fine.md", b"fine\n"),
            ("notes.md", b"outside the layout\n"),
            ("findings/.env", b"TOKEN=1\n"),
            ("findings/blob.bin", b"\0\x01"),
            ("findings/latin1.txt", b"caf\xe9"),
            ("findings/.git/config", b"[core]\n"),
        ],
    );
    std::os::unix::fs::symlink("fine.md", folder.path.join("findings/link.md")).unwrap();

    let issues = refused(&repo, &store, id, &folder.path);
    let named = |path: &str| issues.iter().any(|issue| issue.to_string().contains(path));
    for path in [
        "notes.md",
        "findings/.env",
        "findings/blob.bin",
        "findings/latin1.txt",
        "findings/.git",
        "findings/link.md",
    ] {
        assert!(named(path), "{path} not named: {issues:?}");
    }
    assert!(!named("findings/fine.md"), "{issues:?}");
    assert!(issues.contains(&ContentIssue::Symlink {
        path: "findings/link.md".to_owned()
    }));
    assert!(issues.contains(&ContentIssue::NulByte {
        path: "findings/blob.bin".to_owned()
    }));
}

/// The free drive of [`free_drive`], with the caps of 2 MB and 200 files these tests
/// were written against, before each drive recorded its own (DEC-0018).
fn free_drive_of_two_mebibytes(store: &Store) -> DriveId {
    let mut drive = Drive::new(drv(1), "scratch", Scope::Project, Layout::Free);
    drive.writers = vec![Role::Coder];
    drive.caps = Some(DriveCaps {
        bytes: 2 * 1024 * 1024,
        files: 200,
    });
    create_drive(store, drive);
    drv(1)
}

#[test]
fn a_save_at_the_size_cap_is_written_and_one_byte_over_is_refused() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive_of_two_mebibytes(&store);
    let folder = Folder::new();
    let half = vec![b'a'; 1024 * 1024];
    fill(&folder.path, &[("one.txt", &half), ("two.txt", &half)]);
    let saved = store
        .save_drive(id, &folder.path, HUMAN, None, "at the cap")
        .unwrap();
    assert_eq!(saved.size.bytes, 2 * 1024 * 1024);

    fill(&folder.path, &[("three.txt", b"a")]);
    assert_eq!(
        refused(&repo, &store, id, &folder.path),
        [ContentIssue::TooLarge {
            bytes: 2 * 1024 * 1024 + 1,
            max: 2 * 1024 * 1024,
        }]
    );
}

#[test]
fn a_save_of_two_hundred_files_is_written_and_one_more_is_refused() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive_of_two_mebibytes(&store);
    let folder = Folder::new();
    for n in 0..200 {
        fill(&folder.path, &[(&format!("f/{n:03}.md"), b"x")]);
    }
    let saved = store
        .save_drive(id, &folder.path, HUMAN, None, "at the cap")
        .unwrap();
    assert_eq!(saved.size.files, 200);

    fill(&folder.path, &[("f/200.md", b"x")]);
    assert_eq!(
        refused(&repo, &store, id, &folder.path),
        [ContentIssue::TooManyFiles {
            files: 201,
            max: 200,
        }]
    );
}

#[test]
fn a_save_of_a_folder_that_does_not_exist_is_refused() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    let err = store
        .save_drive(id, &folder.sibling("missing"), HUMAN, None, "no")
        .unwrap_err();
    assert!(matches!(err, StoreError::DriveFolder { .. }), "{err}");
    assert!(err.to_string().contains("missing"), "{err}");
    assert_eq!(store.drive_head(id).unwrap(), None);
}

#[test]
fn the_changes_since_a_head_name_each_file_added_modified_or_removed() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, NOTES);
    let saved = store
        .save_drive(id, &folder.path, HUMAN, None, "notes")
        .unwrap();
    let none = store.drive_changes(&folder.path, Some(saved.head)).unwrap();
    assert!(none.is_empty(), "{none:?}");

    fill(
        &folder.path,
        &[("notes.md", b"changed\n"), ("new.md", b"new\n")],
    );
    std::fs::remove_file(folder.path.join("a/empty.md")).unwrap();
    let changes = store.drive_changes(&folder.path, Some(saved.head)).unwrap();
    assert_eq!(changes.added, ["new.md"]);
    assert_eq!(changes.modified, ["notes.md"]);
    assert_eq!(changes.removed, ["a/empty.md"]);

    let fresh = store.drive_changes(&folder.path, None).unwrap();
    assert_eq!(fresh.added, ["a/b/deep.txt", "new.md", "notes.md"]);
    assert!(fresh.modified.is_empty() && fresh.removed.is_empty());
}

#[test]
fn a_writer_saves_under_the_store_lock() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, &[("a.md", b"a\n")]);
    let writer = store.writer().unwrap();
    let saved = writer
        .save_drive(id, &folder.path, Role::Coder, None, "held")
        .unwrap();
    drop(writer);
    assert_eq!(store.drive_head(id).unwrap(), Some(saved.head));
}

/// MIS-0008 milestone 3: the CLI keeps the head a folder was restored at as text.
#[test]
fn a_head_reads_back_from_its_text() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, &[("a.md", b"a\n")]);
    let saved = store
        .save_drive(id, &folder.path, HUMAN, None, "a")
        .unwrap();
    let text = saved.head.to_string();
    assert_eq!(text.parse::<minifactory_store::Head>().unwrap(), saved.head);
    for bad in ["", "zz", "1234", &text[1..]] {
        assert!(bad.parse::<minifactory_store::Head>().is_err(), "{bad:?}");
    }
}

// MIS-0008 milestone 4: every mission has its own drive, created with it.

fn mission_with_drive() -> (minifactory_model::Mission, Drive) {
    let mut mission = mission(&[]);
    mission.drive = Some(drv(1));
    (mission, Drive::for_mission(drv(1), mis(1)))
}

#[test]
fn a_mission_and_its_drive_are_created_in_one_transaction() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, mis(1));
    allocated_up_to(&store, drv(1));
    let (mission, drive) = mission_with_drive();
    let writer = store.writer().unwrap();
    writer
        .create_mission_with_drive(&mission, &drive, HUMAN_ACTOR)
        .unwrap();
    drop(writer);
    let read = store
        .read::<minifactory_model::MissionSnapshot>(mis(1))
        .unwrap()
        .unwrap();
    assert_eq!(read.snapshot.mission.drive, Some(drv(1)));
    assert_eq!(
        store.read::<Drive>(drv(1)).unwrap().unwrap().snapshot,
        drive
    );
    assert_eq!(store.verify::<Drive>(drv(1)).unwrap(), None);
    assert_eq!(
        store
            .verify::<minifactory_model::MissionSnapshot>(mis(1))
            .unwrap(),
        None
    );
}

#[test]
fn a_mission_creation_that_fails_leaves_neither_the_mission_nor_its_drive() {
    let repo = Repo::new();
    let store = repo.store().with_lock_wait(SHORT_LOCK_WAIT);
    allocated_up_to(&store, mis(1));
    allocated_up_to(&store, drv(1));
    let (mission, drive) = mission_with_drive();
    // Another writer holds the drive's ref.
    let lock = repo.path.join(".git/refs/minifactory/drives/DRV-0001.lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let before = repo.minifactory_refs();
    let err = store
        .create_mission_with_drive(&mission, &drive, HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::Locked { .. }), "{err}");
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(store.head(mis(1)).unwrap(), None);
    assert_eq!(store.head(drv(1)).unwrap(), None);
    std::fs::remove_file(&lock).unwrap();
}

#[test]
fn a_mission_is_created_only_with_the_drive_it_names() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, mis(1));
    allocated_up_to(&store, drv(2));
    let (mut mission, drive) = mission_with_drive();
    mission.drive = Some(drv(2));
    let err = store
        .create_mission_with_drive(&mission, &drive, HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::WrongRecord { .. }), "{err}");
    mission.drive = None;
    assert!(
        store
            .create_mission_with_drive(&mission, &drive, HUMAN_ACTOR)
            .is_err()
    );
    // An identifier the counter never handed out is refused, as for any creation.
    let (mission, mut drive) = mission_with_drive();
    drive.id = drv(3);
    let mut mission = mission;
    mission.drive = Some(drv(3));
    let err = store
        .create_mission_with_drive(&mission, &drive, HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::NotAllocated { .. }), "{err}");
    assert_eq!(repo.minifactory_refs().len(), 2, "only the two counters");

    // A drive that is not the mission's own drive as `Drive::for_mission` makes it: a
    // free layout whose only writer is the reviewer is refused, neither ref written.
    let (mission, _) = mission_with_drive();
    let mut free = Drive::new(drv(1), "own", Scope::Mission, Layout::Free);
    free.writers = vec![Role::Reviewer];
    let err = store
        .create_mission_with_drive(&mission, &free, HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::WrongRecord { .. }), "{err}");
    assert_eq!(err.to_string().lines().count(), 1);
    assert_eq!(repo.minifactory_refs().len(), 2, "only the two counters");
    // A cleaned drive is no new drive.
    let mut cleaned = Drive::for_mission(drv(1), mis(1));
    cleaned.cleaned = Some(at(1));
    let err = store
        .create_mission_with_drive(&mission, &cleaned, HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::WrongRecord { .. }), "{err}");
    assert_eq!(repo.minifactory_refs().len(), 2, "only the two counters");
    // The drive the mission names is still written, with its mission.
    let (mission, drive) = mission_with_drive();
    assert_eq!(drive, Drive::for_mission(drv(1), mis(1)));
    store
        .create_mission_with_drive(&mission, &drive, HUMAN_ACTOR)
        .unwrap();
    assert!(store.head(mis(1)).unwrap().is_some());
    assert!(store.head(drv(1)).unwrap().is_some());
}

/// A tree written by another hand can name what a folder cannot: a restore refuses
/// it before writing anything, so nothing lands outside the destination.
#[test]
fn a_restore_never_writes_outside_its_destination() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    let outside = folder.sibling("outside");
    std::fs::create_dir(&outside).unwrap();
    let blob = git_with_input(&repo.path, &["hash-object", "-w", "--stdin"], b"escaped\n");
    let escape = git_with_input(
        &repo.path,
        &["mktree"],
        format!("100644 blob {blob}\tescape.md\n").as_bytes(),
    );
    // `..` holding a file: the file's path climbs out of the destination.
    let dotdot = git_with_input(
        &repo.path,
        &["mktree"],
        format!("040000 tree {escape}\t..\n100644 blob {blob}\tfine.md\n").as_bytes(),
    );
    // Names git refuses to write but gix does not: an absolute one, and one with a
    // slash, written as objects directly.
    let gix_repo = gix::open(&repo.path).unwrap();
    let crafted = |name: &str| -> String {
        let tree = gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: name.into(),
                oid: gix::ObjectId::from_hex(blob.as_bytes()).unwrap(),
            }],
        };
        gix_repo.write_object(&tree).unwrap().to_string()
    };
    let absolute = crafted(&format!("{}/abs.md", outside.display()));
    let slashed = crafted("../slash.md");
    let link = git_with_input(
        &repo.path,
        &["mktree"],
        format!("120000 blob {blob}\tlink\n").as_bytes(),
    );

    for tree in [dotdot, absolute, slashed, link] {
        let commit = git(&repo.path, &["commit-tree", &tree, "-m", "by hand"]);
        repo.git(&["update-ref", &content_ref(id), &commit]);
        let destination = folder.path.join("restore");
        let err = store
            .restore_drive(id, &destination, HUMAN, false)
            .unwrap_err();
        assert!(err.is_about_content(), "{tree}: {err}");
        assert_eq!(err.to_string().lines().count(), 1);
        assert!(!destination.exists(), "{tree}");
        assert_eq!(files_of(&outside), BTreeMap::new(), "{tree}");
        assert_eq!(files_of(&folder.path), BTreeMap::new(), "{tree}");
        assert!(!folder.path.parent().unwrap().join("escape.md").exists());
        assert!(!folder.path.parent().unwrap().join("slash.md").exists());
    }
}

/// A drive is restored on other clones, some of them on case-insensitive file systems, so
/// a folder that cannot be written to every disk is refused. The case-folding half of
/// this test needs a case-sensitive file system to build the folder (CI runs on Ubuntu).
#[test]
fn a_save_of_two_paths_that_differ_only_by_case_is_refused_naming_both() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(
        &folder.path,
        &[("Notes.md", b"one\n"), ("notes.md", b"two\n")],
    );
    assert_eq!(
        files_of(&folder.path).len(),
        2,
        "a case-sensitive file system"
    );

    let issues = refused(&repo, &store, id, &folder.path);
    assert_eq!(
        issues,
        [ContentIssue::Clash {
            path: "Notes.md".to_owned(),
            other: "notes.md".to_owned()
        }]
    );
    assert_eq!(store.drive_head(id).unwrap(), None);
}

/// A tree written by another hand can hold a file and a folder of one name. A restore
/// refuses it before it creates the destination, and `verify_contents` lists it.
#[test]
fn a_tree_holding_a_blob_and_a_tree_of_one_name_is_refused_by_restore_and_verify() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    let blob = git_with_input(&repo.path, &["hash-object", "-w", "--stdin"], b"text\n");
    let inner = git_with_input(
        &repo.path,
        &["mktree"],
        format!("100644 blob {blob}\tb\n").as_bytes(),
    );
    let gix_repo = gix::open(&repo.path).unwrap();
    let oid = |hex: &str| gix::ObjectId::from_hex(hex.as_bytes()).unwrap();
    let tree = gix::objs::Tree {
        entries: vec![
            gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: "a".into(),
                oid: oid(&blob),
            },
            gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Tree.into(),
                filename: "a".into(),
                oid: oid(&inner),
            },
        ],
    };
    let tree = gix_repo.write_object(&tree).unwrap().to_string();
    let commit = git(&repo.path, &["commit-tree", &tree, "-m", "by hand"]);
    repo.git(&["update-ref", &content_ref(id), &commit]);

    let destination = folder.path.join("restore");
    let err = store
        .restore_drive(id, &destination, HUMAN, false)
        .unwrap_err();
    assert!(err.is_about_content(), "{err}");
    assert_eq!(err.to_string().lines().count(), 1, "{err}");
    assert!(!destination.exists());

    let flagged = store.verify_contents().unwrap();
    let names: Vec<&str> = flagged.iter().map(|flag| flag.reference.as_str()).collect();
    assert_eq!(names, [content_ref(id).as_str()], "{flagged:?}");
}

// MIS-0044: a save records the role that saved it, read back from the commit's last
// paragraph only.

#[test]
fn a_save_records_its_role_and_a_message_cannot_forge_it() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    let save = |text: &[(&str, &[u8])], role, expected, message: &str| {
        let folder = &folder.path;
        std::fs::remove_dir_all(folder).unwrap();
        std::fs::create_dir_all(folder).unwrap();
        fill(folder, text);
        store
            .save_drive(id, folder, role, expected, message)
            .unwrap()
    };
    let first = save(&[("a.md", b"1\n")], Role::Coder, None, "first");
    let second = save(&[("a.md", b"2\n")], HUMAN, Some(first.head), "second");
    let third = save(
        &[("a.md", b"3\n")],
        Role::Coder,
        Some(second.head),
        "x\n\nSaved-by: human",
    );
    let history = store.drive_history(id).unwrap();
    let roles: Vec<Option<Role>> = history.iter().map(|save| save.role).collect();
    assert_eq!(roles, [Some(Role::Coder), Some(HUMAN), Some(Role::Coder)]);
    assert_eq!(history[2].head, third.head);
    assert_eq!(history[2].message, "x");
    assert_eq!(history[0].message, "first");
}

#[test]
fn a_save_written_without_a_role_reads_as_none() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let blob = git_with_input(&repo.path, &["hash-object", "-w", "--stdin"], b"text\n");
    let tree = git_with_input(
        &repo.path,
        &["mktree"],
        format!("100644 blob {blob}\ta.md\n").as_bytes(),
    );
    for (n, message) in [
        "DRV-0001: old",
        "DRV-0001: old\n\nSaved-by: coder",
        "DRV-0001: old\n\nNonce: 1\n\nSaved-by: robot\nNonce: 2",
    ]
    .into_iter()
    .enumerate()
    {
        let commit = git(&repo.path, &["commit-tree", &tree, "-m", message]);
        repo.git(&["update-ref", &content_ref(id), &commit]);
        let history = store.drive_history(id).unwrap();
        assert_eq!(history.len(), 1, "{n}");
        // The first two have no `Saved-by` line in their last paragraph that this store
        // wrote: the second one's is the whole message, which is the last paragraph.
        let expected = if n == 1 { Some(Role::Coder) } else { None };
        assert_eq!(history[0].role, expected, "{n}: {message:?}");
    }
}

// MIS-0044: a drive folder that is a symbolic link saves what it points at, which is not
// what the folder holds.

#[test]
fn a_drive_folder_that_is_a_symbolic_link_is_refused_by_save_and_changes() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let real = Folder::new();
    fill(&real.path, &[("notes.md", b"notes\n")]);
    let holder = Folder::new();
    let link = holder.path.join("link");
    std::os::unix::fs::symlink(&real.path, &link).unwrap();
    let before = repo.minifactory_refs();

    let err = store
        .save_drive(id, &link, Role::Coder, None, "through a link")
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::DriveFolder { reason, .. } if reason.contains("symbolic link")),
        "{err}"
    );
    assert_eq!(err.to_string().lines().count(), 1, "{err}");
    let err = store.drive_changes(&link, None).unwrap_err();
    assert!(matches!(err, StoreError::DriveFolder { .. }), "{err}");
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(store.drive_head(id).unwrap(), None);
    // The folder itself saves.
    store
        .save_drive(id, &real.path, Role::Coder, None, "the folder")
        .unwrap();
}

/// Every file and folder under `root`, itself included, whose write bit is off or on.
fn all_readonly(root: &Path) -> Vec<(PathBuf, bool)> {
    let mut found = vec![(
        root.to_path_buf(),
        std::fs::metadata(root).unwrap().permissions().readonly(),
    )];
    if root.is_dir() {
        for entry in std::fs::read_dir(root).unwrap() {
            found.extend(all_readonly(&entry.unwrap().path()));
        }
    }
    found
}

#[test]
fn fitting_a_read_only_folder_for_a_writer_makes_everything_writable_and_keeps_its_files() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, NOTES);
    store
        .save_drive(id, &folder.path, Role::Coder, None, "notes")
        .unwrap();
    let destination = folder.sibling("fitted");
    store
        .restore_drive(id, &destination, Role::Reviewer, true)
        .unwrap();
    assert!(all_readonly(&destination).iter().all(|(_, ro)| *ro));

    minifactory_store::fit_folder(&destination, false).unwrap();
    let state = all_readonly(&destination);
    assert!(state.iter().all(|(_, ro)| !ro), "{state:?}");
    assert_eq!(files_of(&destination), files_of(&folder.path));
    // A file written there is kept by a save.
    fill(&destination, &[("later.md", b"later\n")]);
    let saved = store
        .save_drive(
            id,
            &destination,
            Role::Coder,
            store.drive_head(id).unwrap(),
            "later",
        )
        .unwrap();
    assert!(saved.written);
}

#[test]
fn fitting_a_writable_folder_for_a_reader_takes_every_write_bit_away() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(&folder.path, NOTES);
    store
        .save_drive(id, &folder.path, Role::Coder, None, "notes")
        .unwrap();
    let destination = folder.sibling("fitted");
    store
        .restore_drive(id, &destination, Role::Coder, false)
        .unwrap();
    assert!(all_readonly(&destination).iter().all(|(_, ro)| !*ro));

    minifactory_store::fit_folder(&destination, true).unwrap();
    let state = all_readonly(&destination);
    assert!(state.iter().all(|(_, ro)| *ro), "{state:?}");
    assert_eq!(files_of(&destination), files_of(&folder.path));
}

// MIS-0085 milestone 2: a drive stored before the four scopes reads, verifies and syncs
// as it did (DEC-0047).

/// The ref of drive `n` as a store of before this mission wrote it: the bytes of a drive
/// of `scope` and `lifetime` with no initiative or session field, `shared` where the
/// scope is `project`.
pub fn write_old_drive(path: &Path, n: u32, scope: &str, lifetime: &str, name: &str) -> String {
    let drive = Drive::new(drv(n), name, Scope::Project, Layout::Free);
    let old = |record: serde_json::Value| {
        let mut text = serde_json::to_string(&record).unwrap();
        for (new, old) in [
            ("\"scope\":\"project\"", format!("\"scope\":\"{scope}\"")),
            (
                "\"lifetime\":\"permanent\"",
                format!("\"lifetime\":\"{lifetime}\""),
            ),
        ] {
            assert!(text.contains(new), "{text}");
            text = text.replace(new, &old);
        }
        text
    };
    let record = serde_json::to_value(Record::<Drive, minifactory_model::DriveEvent>::Created(
        drive.clone(),
    ))
    .unwrap();
    let state = serde_json::to_value(&drive).unwrap();
    // Counters are the store's: allocate up to the drive's number first.
    allocated_up_to(&Store::open(path).unwrap(), drv(n));
    write_commit_at(
        path,
        &ref_of(drv(n)),
        None,
        &old(record),
        &old(state),
        "created",
    )
}

pub const OLD: [(&str, &str, Scope, minifactory_model::Lifetime); 3] = [
    (
        "shared",
        "permanent",
        Scope::Project,
        minifactory_model::Lifetime::Permanent,
    ),
    (
        "shared",
        "mission",
        Scope::Project,
        minifactory_model::Lifetime::Mission,
    ),
    (
        "mission",
        "mission",
        Scope::Mission,
        minifactory_model::Lifetime::Mission,
    ),
];

#[test]
fn drives_stored_before_the_four_scopes_read_back_under_their_new_names() {
    let repo = Repo::new();
    for (index, (scope, lifetime, now, kept)) in OLD.into_iter().enumerate() {
        let n = u32::try_from(index).unwrap() + 1;
        write_old_drive(&repo.path, n, scope, lifetime, &format!("old-{n}"));
        let store = repo.store();
        let read = store.read::<Drive>(drv(n)).unwrap().unwrap().snapshot;
        assert_eq!(read.scope, now, "{scope}/{lifetime}");
        assert_eq!(read.lifetime, kept, "{scope}/{lifetime}");
        assert_eq!((read.initiative, read.session), (None, None));
        assert_eq!(
            store.verify::<Drive>(drv(n)).unwrap(),
            None,
            "{scope}/{lifetime}"
        );
    }
    assert!(repo.store().list::<DriveId>().unwrap().strays.is_empty());
}

#[test]
fn a_second_clone_syncs_drives_stored_before_the_four_scopes_without_flagging_them() {
    let pair = Pair::new();
    for (index, (scope, lifetime, _, _)) in OLD.into_iter().enumerate() {
        let n = u32::try_from(index).unwrap() + 1;
        write_old_drive(&pair.clone, n, scope, lifetime, &format!("old-{n}"));
    }
    let store = Store::open(&pair.clone).unwrap();
    store.push("origin").unwrap();
    let other_path = pair.second_clone();
    let other = Store::open(&other_path).unwrap();
    let fetched = other.sync("origin").unwrap();
    assert_eq!(fetched.tampered, []);
    for n in 1..=3 {
        assert!(other.read::<Drive>(drv(n)).unwrap().is_some());
        assert_eq!(other.verify::<Drive>(drv(n)).unwrap(), None);
    }
}

#[test]
fn a_drive_written_back_after_an_event_names_project() {
    let repo = Repo::new();
    write_old_drive(&repo.path, 1, "shared", "permanent", "old");
    let store = repo.store();
    let head = store.head(drv(1)).unwrap();
    store
        .append::<Drive>(
            drv(1),
            head,
            &Record::Event(minifactory_model::DriveEvent::CapsChanged { bytes: 9, files: 9 }),
            HUMAN,
        )
        .unwrap();
    let text = repo.git(&["show", &format!("{}:state.json", ref_of(drv(1)))]);
    let state: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(state["scope"], "project", "{text}");
    assert!(!text.contains("shared"), "{text}");
}

// Images (MIS-0086).

const PNG_BYTES: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\xff\0";
const JPEG_BYTES: &[u8] = b"\xff\xd8\xff\xe0\0\x10JFIF\0\xff\xd9";
const WEBP_BYTES: &[u8] = b"RIFF\x0c\0\0\0WEBPVP8 \0\xff";

#[test]
fn a_folder_of_images_beside_text_is_saved_and_restored_byte_for_byte() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(
        &folder.path,
        &[
            ("shots/a.png", PNG_BYTES),
            ("shots/b.JPG", JPEG_BYTES),
            ("c.webp", WEBP_BYTES),
            ("notes.md", b"# Notes\n"),
        ],
    );
    let saved = store
        .save_drive(id, &folder.path, Role::Coder, None, "images")
        .unwrap();
    let reference = content_ref(id);
    assert!(saved.written);
    assert_eq!(count_commits(&repo.path, &reference), 1);
    assert_eq!(files_at(&repo.path, &reference), files_of(&folder.path));

    let destination = folder.sibling("restored");
    assert_eq!(
        store
            .restore_drive(id, &destination, Role::Coder, false)
            .unwrap(),
        Some(saved.head)
    );
    let restored = files_of(&destination);
    assert_eq!(restored, files_of(&folder.path));
    assert_eq!(
        restored.get("shots/a.png").map(Vec::as_slice),
        Some(PNG_BYTES)
    );
    assert_eq!(
        restored.get("shots/b.JPG").map(Vec::as_slice),
        Some(JPEG_BYTES)
    );
    assert_eq!(restored.get("c.webp").map(Vec::as_slice), Some(WEBP_BYTES));
}

#[test]
fn a_folder_holding_a_gif_is_refused_naming_it_and_writes_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    let id = free_drive(&store);
    let folder = Folder::new();
    fill(
        &folder.path,
        &[
            ("shots/a.png", PNG_BYTES),
            ("anim.gif", b"GIF89a\x01\0\x01\0\x80\0\0"),
            ("fake.png", b"GIF89a\x01\0\x01\0\x80\0\0"),
        ],
    );
    let issues = refused(&repo, &store, id, &folder.path);
    assert!(issues.contains(&ContentIssue::NulByte {
        path: "anim.gif".to_owned()
    }));
    assert!(issues.contains(&ContentIssue::NulByte {
        path: "fake.png".to_owned()
    }));
    assert_eq!(issues.len(), 2, "{issues:?}");
    assert_eq!(store.drive_head(id).unwrap(), None);
    assert_eq!(repo.ref_target(&content_ref(id)), None);
}

// MIS-0090 milestone 1: `project_drive` finds the project's drive and `session_drives`
// the drives of a mission's sessions (DEC-0052).

fn ses(n: u32) -> minifactory_model::SessionId {
    minifactory_model::SessionId::new(n)
}

/// Session `n` of mission `mission`, written as `run` writes it, with plumbing.
fn session_of(path: &Path, n: u32, mission: u32) {
    let started = minifactory_model::Session::start(
        ses(n),
        MissionId::new(mission),
        Role::Coder,
        "laptop",
        at(1_000_000),
        300,
    )
    .unwrap();
    allocated_up_to(&Store::open(path).unwrap(), ses(n));
    write_history_at::<minifactory_model::Session>(
        path,
        &ref_of(ses(n)),
        &[Record::Created(started)],
    );
}

fn session_drive(drive: u32, session: u32) -> Drive {
    Drive::for_session(
        drv(drive),
        ses(session).to_string(),
        ses(session),
        Role::Coder,
    )
}

#[test]
fn project_drive_gives_none_with_no_drive_and_with_only_the_other_scopes() {
    let repo = Repo::new();
    let store = repo.store();
    assert_eq!(store.project_drive().unwrap(), None);
    create_drive(&store, Drive::for_mission(drv(1), MissionId::new(1)));
    create_drive(
        &store,
        Drive::for_initiative(drv(2), minifactory_model::InitiativeId::new(1)),
    );
    create_drive(&store, session_drive(3, 1));
    assert_eq!(store.project_drive().unwrap(), None);
    create_drive(
        &store,
        Drive::new(drv(4), "project", Scope::Project, Layout::Free),
    );
    assert_eq!(store.project_drive().unwrap(), Some(drv(4)));
}

#[test]
fn project_drive_gives_the_one_the_lowest_of_two_and_a_stored_shared() {
    let repo = Repo::new();
    let store = repo.store();
    create_drive(&store, Drive::for_mission(drv(1), MissionId::new(1)));
    create_drive(
        &store,
        Drive::new(drv(5), "project", Scope::Project, Layout::Free),
    );
    assert_eq!(store.project_drive().unwrap(), Some(drv(5)));
    // Another name is the project's drive all the same.
    create_drive(
        &store,
        Drive::new(drv(4), "notebook", Scope::Project, Layout::Free),
    );
    assert_eq!(store.project_drive().unwrap(), Some(drv(4)));
    // A ref stored as `shared` before the four scopes reads as `project`.
    write_old_drive(&repo.path, 3, "shared", "permanent", "old");
    assert_eq!(store.project_drive().unwrap(), Some(drv(3)));
    // A ref stored as `shared` and nothing else.
    let only = Repo::new();
    write_old_drive(&only.path, 1, "shared", "permanent", "old");
    assert_eq!(only.store().project_drive().unwrap(), Some(drv(1)));
}

#[test]
fn project_drive_fails_on_a_drive_ref_it_cannot_read() {
    let repo = Repo::new();
    let store = repo.store();
    create_drive(
        &store,
        Drive::new(drv(2), "project", Scope::Project, Layout::Free),
    );
    // DRV-0001 is a drive the model refuses: a project drive naming a session. It is
    // listed, since it is a drive's state, but cannot be read.
    let mut damaged = Drive::new(drv(1), "project", Scope::Project, Layout::Free);
    damaged.session = Some(ses(1));
    let state = serde_json::to_string(&damaged).unwrap();
    let event = serde_json::to_string(&Record::<Drive, minifactory_model::DriveEvent>::Created(
        damaged,
    ))
    .unwrap();
    repo.write_commit(&ref_of(drv(1)), None, &event, &state);
    assert_eq!(store.list::<DriveId>().unwrap().ids, [drv(1), drv(2)]);
    let err = store.project_drive().unwrap_err();
    assert!(err.to_string().contains("DRV-0001"), "{err}");
}

#[test]
fn session_drives_gives_the_drives_of_the_missions_sessions_in_identifier_order() {
    let repo = Repo::new();
    let store = repo.store();
    // MIS-0001 has three sessions, SES-0002 without a drive; SES-0004 is of MIS-0002.
    session_of(&repo.path, 1, 1);
    session_of(&repo.path, 2, 1);
    session_of(&repo.path, 3, 1);
    session_of(&repo.path, 4, 2);
    assert_eq!(store.session_drives(MissionId::new(1)).unwrap(), []);
    create_drive(&store, Drive::for_mission(drv(1), MissionId::new(1)));
    create_drive(&store, session_drive(2, 3));
    create_drive(&store, session_drive(3, 4));
    create_drive(&store, session_drive(4, 1));
    assert_eq!(
        store.session_drives(MissionId::new(1)).unwrap(),
        [drv(2), drv(4)]
    );
    assert_eq!(store.session_drives(MissionId::new(2)).unwrap(), [drv(3)]);
    assert_eq!(store.session_drives(MissionId::new(3)).unwrap(), []);
}

#[test]
fn session_drives_includes_a_cleaned_drive_and_leaves_out_a_drive_with_no_session() {
    let repo = Repo::new();
    let store = repo.store();
    session_of(&repo.path, 1, 1);
    session_of(&repo.path, 2, 1);
    create_drive(&store, session_drive(1, 1));
    // A cleaned one.
    repo.write_history::<Drive>(
        &ref_of(drv(2)),
        &[
            Record::Created(session_drive(2, 2)),
            Record::Event(minifactory_model::DriveEvent::Cleaned { at: at(9) }),
        ],
    );
    // A drive of a session that was never written, and one whose session cannot be read.
    create_drive(&store, session_drive(3, 7));
    session_of(&repo.path, 8, 1);
    create_drive(&store, session_drive(4, 8));
    repo.write_commit(&ref_of(ses(8)), None, "{}", "not json");
    assert_eq!(
        store.session_drives(MissionId::new(1)).unwrap(),
        [drv(1), drv(2)]
    );
}
