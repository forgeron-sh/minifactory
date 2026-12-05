//! A drive's folder on disk (DEC-0004): reading it for a save and giving it the access
//! of the role that uses it. What a drive holds is the server's (DEC-0109); only the
//! folder is local.

use std::path::{Path, PathBuf};

use minifactory_model::{DriveEntry, DriveLimits, EntryKind};

use crate::StoreError;

/// The directory git keeps its own files in: a drive holding one is refused, so it is
/// listed as one entry and never walked.
const GIT_DIR: &str = ".git";

/// One file of a folder or of a tree: how the limits see it, and its bytes when it is
/// a regular file that was read.
pub struct File {
    pub entry: DriveEntry,
    pub bytes: Option<Vec<u8>>,
}

/// What a walk of a folder finds at one path, before any file is read.
enum Found {
    File(PathBuf, u64),
    Link(PathBuf),
    /// A `.git` directory, or anything that is neither a file, a link nor a directory.
    Other(EntryKind),
}

pub fn folder_error(path: &Path, reason: impl ToString) -> StoreError {
    StoreError::DriveFolder {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// Every path under `dir`, named from the folder's root with `/`, in name order.
fn walk(dir: &Path, prefix: &str, found: &mut Vec<(String, Found)>) -> Result<(), StoreError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|err| folder_error(dir, err))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(|err| folder_error(dir, err))?;
    entries.sort();
    for path in entries {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| folder_error(&path, "its name is not UTF-8"))?;
        let relative = if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}/{name}")
        };
        let metadata = std::fs::symlink_metadata(&path).map_err(|err| folder_error(&path, err))?;
        if metadata.is_symlink() {
            found.push((relative, Found::Link(path)));
        } else if metadata.is_dir() && name.eq_ignore_ascii_case(GIT_DIR) {
            // Text, so the issue it gets is the one about git's directory.
            found.push((relative, Found::Other(EntryKind::Text)));
        } else if metadata.is_dir() {
            walk(&path, &relative, found)?;
        } else if metadata.is_file() {
            found.push((relative, Found::File(path, metadata.len())));
        } else {
            found.push((relative, Found::Other(EntryKind::NotAFile)));
        }
    }
    Ok(())
}

/// Reads the folder for a save. Its files are read only when their sizes fit the
/// drive's cap, so a folder holding a huge file is refused for its size without reading
/// it.
pub fn read_folder(folder: &Path, limits: &DriveLimits) -> Result<Vec<File>, StoreError> {
    // Not following a link: the folder is what the drive holds, not what it points at.
    let metadata = std::fs::symlink_metadata(folder).map_err(|err| folder_error(folder, err))?;
    if metadata.is_symlink() {
        return Err(folder_error(folder, "it is a symbolic link"));
    }
    if !metadata.is_dir() {
        return Err(folder_error(folder, "it is not a folder"));
    }
    let mut found = Vec::new();
    walk(folder, "", &mut found)?;
    let total: u64 = found
        .iter()
        .map(|(_, found)| match found {
            Found::File(_, size) => *size,
            Found::Link(_) | Found::Other(_) => 0,
        })
        .fold(0, u64::saturating_add);
    let read = total <= limits.max_bytes;
    found
        .into_iter()
        .map(|(path, found)| {
            Ok(match found {
                Found::File(file, _) if read => {
                    let bytes = std::fs::read(&file).map_err(|err| folder_error(&file, err))?;
                    File {
                        entry: DriveEntry::file(path, &bytes),
                        bytes: Some(bytes),
                    }
                }
                Found::File(_, size) => File {
                    entry: DriveEntry {
                        path,
                        size,
                        kind: EntryKind::Unread,
                    },
                    bytes: None,
                },
                Found::Link(link) => {
                    // Read for `status`, which compares a link by the path it holds.
                    let target =
                        std::fs::read_link(&link).map_err(|err| folder_error(&link, err))?;
                    File {
                        entry: DriveEntry {
                            path,
                            size: 0,
                            kind: EntryKind::Symlink,
                        },
                        bytes: Some(target.to_string_lossy().into_owned().into_bytes()),
                    }
                }
                Found::Other(kind) => File {
                    entry: DriveEntry {
                        path,
                        size: 0,
                        kind,
                    },
                    bytes: None,
                },
            })
        })
        .collect()
}

/// Makes every directory under `path`, and `path` itself, writable by its owner again,
/// so a read-only restore can be replaced.
pub fn make_writable(path: &Path) -> Result<(), StoreError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|err| folder_error(path, err))?;
    if !metadata.is_dir() {
        return Ok(());
    }
    let mut permissions = metadata.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(permissions.mode() | 0o700);
    }
    #[cfg(not(unix))]
    permissions.set_readonly(false);
    std::fs::set_permissions(path, permissions).map_err(|err| folder_error(path, err))?;
    for entry in std::fs::read_dir(path).map_err(|err| folder_error(path, err))? {
        let entry = entry.map_err(|err| folder_error(path, err))?;
        make_writable(&entry.path())?;
    }
    Ok(())
}

/// Takes write permission away from everything under `path`, children before their
/// directory, since a read-only directory takes no new file.
fn make_read_only(path: &Path) -> Result<(), StoreError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|err| folder_error(path, err))?;
    if metadata.is_dir() {
        for entry in std::fs::read_dir(path).map_err(|err| folder_error(path, err))? {
            let entry = entry.map_err(|err| folder_error(path, err))?;
            make_read_only(&entry.path())?;
        }
    }
    let mut permissions = metadata.permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(path, permissions).map_err(|err| folder_error(path, err))
}

/// Gives the folder of a drive the access of the role that is about to use it: nothing
/// under it writable when `read_only`, owner-writable everywhere otherwise. Content and
/// markers are untouched, so changes never saved stay there. A session does not restore
/// its drive, so the access the session before it left (a reader's restore is read-only)
/// would otherwise stay.
pub fn fit_folder(folder: &Path, read_only: bool) -> Result<(), StoreError> {
    if read_only {
        make_read_only(folder)
    } else {
        make_owner_writable(folder)
    }
}

/// [`make_writable`] for files too, which a restore replaces but a writer edits in place.
fn make_owner_writable(path: &Path) -> Result<(), StoreError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|err| folder_error(path, err))?;
    let mut permissions = metadata.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let owner = if metadata.is_dir() { 0o700 } else { 0o600 };
        permissions.set_mode(permissions.mode() | owner);
    }
    #[cfg(not(unix))]
    permissions.set_readonly(false);
    if !metadata.file_type().is_symlink() {
        std::fs::set_permissions(path, permissions).map_err(|err| folder_error(path, err))?;
    }
    if metadata.is_dir() {
        for entry in std::fs::read_dir(path).map_err(|err| folder_error(path, err))? {
            let entry = entry.map_err(|err| folder_error(path, err))?;
            make_owner_writable(&entry.path())?;
        }
    }
    Ok(())
}

/// Removes whatever is at `path`, a read-only folder included.
pub fn remove(path: &Path) -> Result<(), StoreError> {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return Ok(());
    };
    if metadata.is_dir() {
        make_writable(path)?;
        std::fs::remove_dir_all(path).map_err(|err| folder_error(path, err))
    } else {
        std::fs::remove_file(path).map_err(|err| folder_error(path, err))
    }
}

