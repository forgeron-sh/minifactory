//! MIS-0007: the content hash the CLI records at "tests written" and "implementation
//! done", computed from files and never typed by an agent.

use std::path::{Path, PathBuf};

use minifactory_model::ContentHash;
use minifactory_store::StoreError;

use crate::common::*;

fn write(root: &Path, path: &str, text: &str) -> PathBuf {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    path
}

/// The hash as git computes it with its own binary: the blob id of a manifest that
/// lists each file's path from the working tree's root, a NUL, and its blob id.
fn expected(repo: &Repo, files: &[&str]) -> ContentHash {
    let mut sorted = files.to_vec();
    sorted.sort_unstable();
    let mut manifest = Vec::new();
    for file in sorted {
        let blob = repo.git(&["hash-object", "--", file]);
        manifest.extend_from_slice(format!("{file}\0{blob}\n").as_bytes());
    }
    git_with_input(&repo.path, &["hash-object", "--stdin"], &manifest)
        .parse()
        .unwrap()
}

#[test]
fn the_hash_of_files_is_git_blob_ids_listed_by_path() {
    let repo = Repo::new();
    let store = repo.store();
    let a = write(&repo.path, "tests/a.rs", "fn a() {}\n");
    let b = write(&repo.path, "tests/b.rs", "fn b() {}\n");
    let hash = store.content_hash(&[b.clone(), a.clone()]).unwrap();
    assert_eq!(hash, expected(&repo, &["tests/a.rs", "tests/b.rs"]));
    assert_eq!(hash.to_string().len(), 40);
    assert_eq!(
        store.content_hash(&[a, b]).unwrap(),
        hash,
        "order does not count"
    );
    // A directory stands for every file under it.
    assert_eq!(
        store.content_hash(&[repo.path.join("tests")]).unwrap(),
        hash
    );
}

#[test]
fn changing_renaming_or_adding_a_file_changes_the_hash() {
    let repo = Repo::new();
    let store = repo.store();
    let a = write(&repo.path, "tests/a.rs", "fn a() {}\n");
    let tests = repo.path.join("tests");
    let first = store.content_hash(std::slice::from_ref(&tests)).unwrap();
    write(&repo.path, "tests/a.rs", "fn a() { changed() }\n");
    let changed = store.content_hash(std::slice::from_ref(&tests)).unwrap();
    assert_ne!(changed, first);
    write(&repo.path, "tests/a.rs", "fn a() {}\n");
    assert_eq!(
        store.content_hash(std::slice::from_ref(&tests)).unwrap(),
        first
    );
    std::fs::rename(&a, repo.path.join("tests/renamed.rs")).unwrap();
    assert_ne!(
        store.content_hash(std::slice::from_ref(&tests)).unwrap(),
        first
    );
    std::fs::rename(repo.path.join("tests/renamed.rs"), &a).unwrap();
    write(&repo.path, "tests/nested/c.rs", "");
    let added = store.content_hash(&[tests]).unwrap();
    assert_ne!(added, first);
    assert_eq!(added, expected(&repo, &["tests/a.rs", "tests/nested/c.rs"]));
}

#[test]
fn the_hash_does_not_depend_on_how_a_path_is_written() {
    let repo = Repo::new();
    let store = repo.store();
    write(&repo.path, "src/lib.rs", "pub fn f() {}\n");
    let plain = store.content_hash(&[repo.path.join("src/lib.rs")]).unwrap();
    let roundabout = repo.path.join("src/../src/./lib.rs");
    assert_eq!(store.content_hash(&[roundabout]).unwrap(), plain);
    assert_eq!(
        store
            .content_hash(&[repo.path.join("src/lib.rs"), repo.path.join("src")])
            .unwrap(),
        plain,
        "a file given twice counts once"
    );
}

#[test]
fn a_path_that_is_missing_outside_the_tree_or_empty_is_refused() {
    let repo = Repo::new();
    let store = repo.store();
    write(&repo.path, "src/lib.rs", "");
    std::fs::create_dir_all(repo.path.join("empty")).unwrap();
    let outside = tempfile::tempdir().unwrap();
    let foreign = write(outside.path(), "other.rs", "");
    for paths in [
        vec![repo.path.join("missing.rs")],
        vec![foreign.clone()],
        vec![repo.path.join("empty")],
        vec![],
    ] {
        let err = store.content_hash(&paths).unwrap_err();
        assert!(
            matches!(err, StoreError::Unhashable { .. }),
            "{paths:?}: {err}"
        );
        assert_eq!(err.to_string().lines().count(), 1);
    }
    // The git directory is never part of a hash.
    let err = store.content_hash(&[repo.path.join(".git")]).unwrap_err();
    assert!(matches!(err, StoreError::Unhashable { .. }), "{err}");
    let all = store
        .content_hash(std::slice::from_ref(&repo.path))
        .unwrap();
    assert_eq!(all, expected(&repo, &["src/lib.rs"]));
}

/// MIS-0008: the drives' folders at the root of the working tree are excluded from the
/// code's history, so the hash of the code does not cover them either.
#[test]
fn the_drives_folder_at_the_root_is_not_hashed() {
    let repo = Repo::new();
    let store = repo.store();
    write(&repo.path, "src/a.rs", "fn a() {}\n");
    let before = store
        .content_hash(std::slice::from_ref(&repo.path))
        .unwrap();
    write(
        &repo.path,
        ".minifactory/drives/DRV-0001/notes.md",
        "notes\n",
    );
    assert_eq!(
        store
            .content_hash(std::slice::from_ref(&repo.path))
            .unwrap(),
        before
    );
    assert_eq!(before, expected(&repo, &["src/a.rs"]));
    // Elsewhere than at the root, a folder of that name is code like any other.
    write(&repo.path, "src/.minifactory/x", "x\n");
    assert_eq!(
        store
            .content_hash(std::slice::from_ref(&repo.path))
            .unwrap(),
        expected(&repo, &["src/.minifactory/x", "src/a.rs"])
    );
    assert!(matches!(
        store.content_hash(&[repo.path.join(".minifactory")]),
        Err(StoreError::Unhashable { .. })
    ));
}

// MIS-0044: a path that goes through a symbolic link names a file that is not where the
// hash says it is.

/// The hash of a manifest of `(path, blob id)` lines, as git computes it.
fn manifest_hash(repo: &Repo, lines: &[(&str, &str)]) -> ContentHash {
    let mut manifest = Vec::new();
    for (path, blob) in lines {
        manifest.extend_from_slice(format!("{path}\0{blob}\n").as_bytes());
    }
    git_with_input(&repo.path, &["hash-object", "--stdin"], &manifest)
        .parse()
        .unwrap()
}

fn blob_of(repo: &Repo, text: &str) -> String {
    git_with_input(&repo.path, &["hash-object", "--stdin"], text.as_bytes())
}

#[test]
fn a_path_through_a_link_to_a_directory_is_refused_inside_or_outside_the_tree() {
    let repo = Repo::new();
    let store = repo.store();
    write(&repo.path, "src/file", "inside\n");
    let outside = tempfile::tempdir().unwrap();
    write(outside.path(), "file", "outside\n");
    std::os::unix::fs::symlink(outside.path(), repo.path.join("out")).unwrap();
    std::os::unix::fs::symlink("src", repo.path.join("in")).unwrap();
    std::os::unix::fs::symlink("src", repo.path.join("deep")).unwrap();
    write(&repo.path, "src/nested/leaf", "leaf\n");
    for path in ["out/file", "in/file", "deep/nested/leaf"] {
        let err = store.content_hash(&[repo.path.join(path)]).unwrap_err();
        assert!(
            matches!(&err, StoreError::Unhashable { reason, .. } if reason.contains("symbolic link")),
            "{path}: {err}"
        );
        assert_eq!(err.to_string().lines().count(), 1, "{err}");
    }
}

#[test]
fn a_link_given_directly_or_met_in_a_walk_is_hashed_as_the_path_it_holds() {
    let repo = Repo::new();
    let store = repo.store();
    write(&repo.path, "src/lib.rs", "pub fn f() {}\n");
    std::os::unix::fs::symlink("lib.rs", repo.path.join("src/link.rs")).unwrap();
    let held = blob_of(&repo, "lib.rs");
    let lib = repo.git(&["hash-object", "--", "src/lib.rs"]);
    assert_eq!(
        store
            .content_hash(&[repo.path.join("src/link.rs")])
            .unwrap(),
        manifest_hash(&repo, &[("src/link.rs", &held)])
    );
    assert_eq!(
        store.content_hash(&[repo.path.join("src")]).unwrap(),
        manifest_hash(&repo, &[("src/lib.rs", &lib), ("src/link.rs", &held)])
    );
}

#[test]
fn a_working_tree_reached_through_a_link_to_it_hashes_as_before() {
    let repo = Repo::new();
    let store = repo.store();
    write(&repo.path, "src/lib.rs", "pub fn f() {}\n");
    let aliases = tempfile::tempdir().unwrap();
    let alias = aliases.path().join("alias");
    std::os::unix::fs::symlink(&repo.path, &alias).unwrap();
    assert_eq!(
        store.content_hash(&[alias.join("src/lib.rs")]).unwrap(),
        expected(&repo, &["src/lib.rs"])
    );
    assert_eq!(
        store.content_hash(&[alias.join("src")]).unwrap(),
        expected(&repo, &["src/lib.rs"])
    );
}
