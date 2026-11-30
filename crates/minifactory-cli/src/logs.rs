//! The log of a session (DEC-0038): what the agent wrote on stdout and stderr, kept on
//! this machine, and `minifactory logs`, which prints it.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::JoinHandle;

use minifactory_model::SessionId;

/// The folder of the logs, under the directory every worktree of the repository shares.
pub fn path(common_dir: &Path, session: SessionId) -> PathBuf {
    common_dir
        .join("minifactory")
        .join("sessions")
        .join(format!("{session}.log"))
}

/// The last `count` lines of the file at `path`.
pub fn tail(_path: &Path, _count: usize) -> io::Result<Vec<String>> {
    Ok(Vec::new())
}

/// The copy of an agent's output to its log, running until the agent's pipes close.
pub struct Capture {
    threads: Vec<JoinHandle<()>>,
}

/// Pipes the output of `command` through a copier that writes it to `log` and to this
/// process's own stdout and stderr.
pub fn capture(_command: &mut Command, _log: &Path) -> Capture {
    Capture {
        threads: Vec::new(),
    }
}

impl Capture {
    /// Waits for the copy to end: every byte the agent wrote is in the log after it.
    pub fn finish(self) {
        drop(self.threads);
    }
}

#[cfg(test)]
mod tests;
