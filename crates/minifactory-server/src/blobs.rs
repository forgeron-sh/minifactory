//! Drive files and session logs: files on disk, one file per saved file, nothing large in
//! the database, behind a trait so an object store can replace the disk later (DEC-0104).

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use minifactory_model::{DriveId, SessionId, check_path};
use minifactory_protocol::{Bundle, BundleFile};

use crate::error::ServerError;

/// Where a project keeps its files. Every write goes through the project's writer, which
/// checks a save against its drive before it calls `write_save`.
pub trait Blobs: Send + Sync {
    /// Writes every file of one save, or none: a save is seen whole or not at all.
    fn write_save(&self, drive: DriveId, save: u64, bundle: &Bundle) -> Result<(), ServerError>;

    /// Removes a save the database did not record, after its transaction failed.
    fn remove_save(&self, drive: DriveId, save: u64) -> Result<(), ServerError>;

    fn read_save(&self, drive: DriveId, save: u64) -> Result<Option<Bundle>, ServerError>;

    /// Writes one version of one file of a drive (DEC-0117).
    fn write_file(
        &self,
        drive: DriveId,
        version: u64,
        path: &str,
        bytes: &[u8],
    ) -> Result<(), ServerError>;

    fn read_file(
        &self,
        drive: DriveId,
        version: u64,
        path: &str,
    ) -> Result<Option<Vec<u8>>, ServerError>;

    /// Removes one version of a file; one that is not there is no error.
    fn remove_file(&self, drive: DriveId, version: u64, path: &str) -> Result<(), ServerError>;

    /// Removes every version of every file of a drive.
    fn remove_files(&self, drive: DriveId) -> Result<(), ServerError>;

    /// Adds `bytes` at the end of a session's log; returns the log's size after.
    fn append_log(&self, session: SessionId, bytes: &[u8]) -> Result<u64, ServerError>;

    fn read_log(&self, session: SessionId) -> Result<Option<Vec<u8>>, ServerError>;

    /// Removes every save and every log: an import that starts over begins from nothing.
    fn clear(&self) -> Result<(), ServerError>;
}

/// `blobs/drives/<DRV-ID>/<save>/`, `blobs/files/<DRV-ID>/<version>/<path>` and
/// `blobs/logs/<SES-ID>.log` under a project's directory.
pub struct DiskBlobs {
    root: PathBuf,
}

impl DiskBlobs {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn save_dir(&self, drive: DriveId, save: u64) -> PathBuf {
        self.root
            .join("drives")
            .join(drive.to_string())
            .join(save.to_string())
    }

    fn file_path(&self, drive: DriveId, version: u64, path: &str) -> Result<PathBuf, ServerError> {
        // The writer judged the path already; one that could leave the folder must never
        // reach the disk, whoever calls this.
        check_path(path).map_err(|issue| ServerError::Refused(format!("{path:?}: {issue}")))?;
        Ok(self
            .root
            .join("files")
            .join(drive.to_string())
            .join(version.to_string())
            .join(path))
    }

    fn log_file(&self, session: SessionId) -> PathBuf {
        self.root.join("logs").join(format!("{session}.log"))
    }
}

/// A directory's entries flushed to disk, so a rename into it survives a power loss.
fn sync_dir(dir: &Path) -> Result<(), ServerError> {
    File::open(dir)
        .and_then(|handle| handle.sync_all())
        .map_err(ServerError::io(dir))
}

impl Blobs for DiskBlobs {
    fn write_save(&self, drive: DriveId, save: u64, bundle: &Bundle) -> Result<(), ServerError> {
        let target = self.save_dir(drive, save);
        let parent = target
            .parent()
            .ok_or_else(|| ServerError::Refused(format!("{} has no parent", target.display())))?
            .to_path_buf();
        let partial = parent.join(format!(".partial-{save}"));
        if partial.exists() {
            fs::remove_dir_all(&partial).map_err(ServerError::io(&partial))?;
        }
        fs::create_dir_all(&partial).map_err(ServerError::io(&partial))?;
        for file in &bundle.files {
            // The writer judged the paths already; a path that could leave the folder
            // must never reach the disk, whoever calls this.
            check_path(&file.path)
                .map_err(|issue| ServerError::Refused(format!("{:?}: {issue}", file.path)))?;
            let path = partial.join(&file.path);
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder).map_err(ServerError::io(folder))?;
            }
            let mut handle = File::create(&path).map_err(ServerError::io(&path))?;
            handle
                .write_all(&file.bytes)
                .and_then(|()| handle.sync_all())
                .map_err(ServerError::io(&path))?;
        }
        // A save the database does not record, left by a process stopped between the
        // rename and the commit: its number is free again.
        self.remove_save(drive, save)?;
        fs::rename(&partial, &target).map_err(ServerError::io(&target))?;
        sync_dir(&parent)
    }

    fn remove_save(&self, drive: DriveId, save: u64) -> Result<(), ServerError> {
        let target = self.save_dir(drive, save);
        match fs::remove_dir_all(&target) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(ServerError::io(&target)(err)),
        }
    }

    fn read_save(&self, drive: DriveId, save: u64) -> Result<Option<Bundle>, ServerError> {
        let dir = self.save_dir(drive, save);
        if !dir.is_dir() {
            return Ok(None);
        }
        let mut files = Vec::new();
        let mut pending = vec![dir.clone()];
        while let Some(folder) = pending.pop() {
            for entry in fs::read_dir(&folder).map_err(ServerError::io(&folder))? {
                let entry = entry.map_err(ServerError::io(&folder))?;
                let path = entry.path();
                let kind = entry.file_type().map_err(ServerError::io(&path))?;
                if kind.is_dir() {
                    pending.push(path);
                } else {
                    let relative = path
                        .strip_prefix(&dir)
                        .map_err(|err| ServerError::Refused(err.to_string()))?;
                    let segments: Vec<String> = relative
                        .components()
                        .map(|part| part.as_os_str().to_string_lossy().into_owned())
                        .collect();
                    let bytes = fs::read(&path).map_err(ServerError::io(&path))?;
                    files.push(BundleFile {
                        path: segments.join("/"),
                        bytes,
                    });
                }
            }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(Some(Bundle { files }))
    }

    fn write_file(
        &self,
        drive: DriveId,
        version: u64,
        path: &str,
        bytes: &[u8],
    ) -> Result<(), ServerError> {
        let target = self.file_path(drive, version, path)?;
        if let Some(folder) = target.parent() {
            fs::create_dir_all(folder).map_err(ServerError::io(folder))?;
        }
        let mut handle = File::create(&target).map_err(ServerError::io(&target))?;
        handle
            .write_all(bytes)
            .and_then(|()| handle.sync_all())
            .map_err(ServerError::io(&target))?;
        match target.parent() {
            Some(folder) => sync_dir(folder),
            None => Ok(()),
        }
    }

    fn read_file(
        &self,
        drive: DriveId,
        version: u64,
        path: &str,
    ) -> Result<Option<Vec<u8>>, ServerError> {
        let target = self.file_path(drive, version, path)?;
        match fs::read(&target) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(ServerError::io(&target)(err)),
        }
    }

    fn remove_file(&self, drive: DriveId, version: u64, path: &str) -> Result<(), ServerError> {
        let target = self.file_path(drive, version, path)?;
        match fs::remove_file(&target) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(ServerError::io(&target)(err)),
        }
    }

    fn remove_files(&self, drive: DriveId) -> Result<(), ServerError> {
        let target = self.root.join("files").join(drive.to_string());
        match fs::remove_dir_all(&target) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(ServerError::io(&target)(err)),
        }
    }

    fn append_log(&self, session: SessionId, bytes: &[u8]) -> Result<u64, ServerError> {
        let path = self.log_file(session);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(ServerError::io(folder))?;
        }
        let mut handle = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(ServerError::io(&path))?;
        handle
            .write_all(bytes)
            .and_then(|()| handle.sync_all())
            .and_then(|()| handle.metadata())
            .map(|metadata| metadata.len())
            .map_err(ServerError::io(&path))
    }

    fn clear(&self) -> Result<(), ServerError> {
        for folder in ["drives", "files", "logs"] {
            let path = self.root.join(folder);
            match fs::remove_dir_all(&path) {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => return Err(ServerError::io(&path)(err)),
            }
        }
        Ok(())
    }

    fn read_log(&self, session: SessionId) -> Result<Option<Vec<u8>>, ServerError> {
        let path = self.log_file(session);
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(ServerError::io(&path)(err)),
        }
    }
}
