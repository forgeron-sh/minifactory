//! The content hash of files, which the CLI records when a work item's tests are
//! written and when its implementation is done (DEC-0003).

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use gix::object::Kind;
use minifactory_model::ContentHash;

use crate::layout::LOCAL_DIR;
use crate::{Store, StoreError};

/// The directory git keeps its own files in, which no hash covers.
const GIT_DIR: &str = ".git";

fn unhashable(path: &Path, reason: impl Into<String>) -> StoreError {
    StoreError::Unhashable {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
}

/// `path` without `.` and `..`, made absolute from the current directory, without
/// following links: the hash names a file by where the caller says it is.
fn absolute(path: &Path) -> Result<PathBuf, StoreError> {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|err| unhashable(path, err.to_string()))?
            .join(path)
    };
    let mut clean = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                clean.pop();
            }
            Component::CurDir => {}
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                clean.push(component);
            }
        }
    }
    Ok(clean)
}

/// Where `path` lies in the working tree: the base it is read from and the path from the
/// root. The root as given, or, when the caller's path went through a link to the root
/// such as a temporary directory, the shortest folder of the path that is the root.
fn locate(path: &Path, root: &Path, canonical_root: Option<&Path>) -> Option<(PathBuf, PathBuf)> {
    if let Ok(relative) = path.strip_prefix(root) {
        return Some((root.to_path_buf(), relative.to_path_buf()));
    }
    let canonical_root = canonical_root?;
    let mut folders: Vec<&Path> = path.ancestors().collect();
    folders.reverse();
    folders.into_iter().find_map(|folder| {
        let is_root = folder.canonicalize().ok().as_deref() == Some(canonical_root);
        if !is_root {
            return None;
        }
        let relative = path.strip_prefix(folder).ok()?;
        Some((folder.to_path_buf(), relative.to_path_buf()))
    })
}

impl Store {
    /// The hash of the files at `paths`, each a file or a directory of files, in the
    /// model's [`ContentHash`] format.
    ///
    /// Each file is named by its path from the working tree's root, with `/`, so the hash
    /// does not depend on where the command runs nor on how a path is written, and a
    /// file given twice counts once. A link is hashed as the path it holds, as git does.
    /// A path that goes through a link to a directory is refused, whether the link
    /// points inside the tree or outside it; a link as the last component is not.
    /// The manifest lists, in path order, each path, a NUL, and its git blob id, one per
    /// line; the hash is that manifest's git blob id. Git computes the same value with
    /// `git hash-object`, so anyone can check a recorded hash without this crate.
    pub fn content_hash(&self, paths: &[impl AsRef<Path>]) -> Result<ContentHash, StoreError> {
        self.hashed(paths, false)
    }

    /// [`Store::content_hash`] of files that are committed: each file's blob at `HEAD`
    /// for the same path must equal the working tree's, so a file that is untracked, only
    /// staged, or modified since its commit is refused, naming the first such path.
    /// Tests are recorded by this hash, and a test the commit does not hold is a test the
    /// reviewer cannot read at the hash (DEC-0053).
    pub fn committed_content_hash(
        &self,
        paths: &[impl AsRef<Path>],
    ) -> Result<ContentHash, StoreError> {
        self.hashed(paths, true)
    }

    fn hashed(
        &self,
        paths: &[impl AsRef<Path>],
        committed: bool,
    ) -> Result<ContentHash, StoreError> {
        let root_given = self
            .repo
            .workdir()
            .ok_or_else(|| unhashable(self.common_dir(), "the repository has no working tree"))?;
        let root = absolute(root_given)?;
        let canonical_root = root.canonicalize().ok();
        let mut files: BTreeMap<String, gix::ObjectId> = BTreeMap::new();
        if paths.is_empty() {
            return Err(unhashable(&root, "no path given"));
        }
        for given in paths {
            let given = given.as_ref();
            let path = absolute(given)?;
            let (base, relative) = locate(&path, &root, canonical_root.as_deref())
                .ok_or_else(|| unhashable(given, "it is outside the working tree"))?;
            // A folder that is a link would name a file that is elsewhere than where the
            // hash says it is. The last component may be one: it is hashed as the path it
            // holds.
            let mut folder = base;
            let mut parts = relative.components().peekable();
            while let Some(part) = parts.next() {
                if parts.peek().is_none() {
                    break;
                }
                folder.push(part);
                let is_link =
                    std::fs::symlink_metadata(&folder).is_ok_and(|metadata| metadata.is_symlink());
                if is_link {
                    return Err(unhashable(given, "it goes through a symbolic link"));
                }
            }
            if relative
                .components()
                .any(|component| component.as_os_str() == GIT_DIR)
            {
                return Err(unhashable(given, "it is in git's own directory"));
            }
            // The drives' folders are excluded from the code's history, so from its hash.
            if relative
                .components()
                .next()
                .is_some_and(|component| component.as_os_str() == LOCAL_DIR)
            {
                return Err(unhashable(given, "it is in the drives' folder"));
            }
            let mut own = BTreeMap::new();
            self.hash_into(&path, &relative, &mut own)?;
            if own.is_empty() {
                return Err(unhashable(given, "it holds no file"));
            }
            files.extend(own);
        }
        if committed {
            self.require_committed(&root, &files)?;
        }
        let mut manifest = Vec::new();
        for (path, blob) in &files {
            manifest.extend_from_slice(format!("{path}\0{blob}\n").as_bytes());
        }
        let hash = gix::objs::compute_hash(self.repo.object_hash(), Kind::Blob, &manifest)
            .map_err(|err| unhashable(&root, err.to_string()))?;
        hash.to_string()
            .parse()
            .map_err(|err: minifactory_model::IdError| unhashable(&root, err.to_string()))
    }

    /// Fails on the first of `files`, in path order, whose blob at `HEAD` is not the
    /// working tree's: also when the repository has no commit yet.
    fn require_committed(
        &self,
        root: &Path,
        files: &BTreeMap<String, gix::ObjectId>,
    ) -> Result<(), StoreError> {
        let tree = self
            .repo
            .head_commit()
            .ok()
            .and_then(|commit| commit.tree().ok());
        for (path, blob) in files {
            let committed = match &tree {
                Some(tree) => tree
                    .lookup_entry_by_path(path)
                    .map_err(|err| unhashable(&root.join(path), err.to_string()))?
                    .map(|entry| entry.object_id()),
                None => None,
            };
            if committed != Some(*blob) {
                return Err(unhashable(
                    Path::new(path),
                    if committed.is_none() {
                        "it is not committed"
                    } else {
                        "it differs from its commit at HEAD"
                    },
                ));
            }
        }
        Ok(())
    }

    /// Adds the file at `path`, or every file under it, named by `relative`.
    fn hash_into(
        &self,
        path: &Path,
        relative: &Path,
        files: &mut BTreeMap<String, gix::ObjectId>,
    ) -> Result<(), StoreError> {
        let metadata =
            std::fs::symlink_metadata(path).map_err(|err| unhashable(path, err.to_string()))?;
        let bytes = if metadata.is_dir() {
            let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
                .map_err(|err| unhashable(path, err.to_string()))?
                .map(|entry| entry.map(|entry| entry.path()))
                .collect::<Result<_, _>>()
                .map_err(|err| unhashable(path, err.to_string()))?;
            entries.sort();
            for entry in entries {
                let Some(name) = entry.file_name() else {
                    continue;
                };
                if name == GIT_DIR || (relative.as_os_str().is_empty() && name == LOCAL_DIR) {
                    continue;
                }
                self.hash_into(&entry, &relative.join(name), files)?;
            }
            return Ok(());
        } else if metadata.is_symlink() {
            let target =
                std::fs::read_link(path).map_err(|err| unhashable(path, err.to_string()))?;
            target.to_string_lossy().into_owned().into_bytes()
        } else {
            std::fs::read(path).map_err(|err| unhashable(path, err.to_string()))?
        };
        let blob = gix::objs::compute_hash(self.repo.object_hash(), Kind::Blob, &bytes)
            .map_err(|err| unhashable(path, err.to_string()))?;
        files.insert(slashed(relative), blob);
        Ok(())
    }
}

/// A relative path with `/` between its parts, as git names files.
fn slashed(relative: &Path) -> String {
    relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}
