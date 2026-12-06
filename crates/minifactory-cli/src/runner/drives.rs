//! The drives of a running session: restored in its worktree before it starts, and saved
//! when writing stops (DEC-0020) and once more when it ends.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use minifactory_model::{Drive, DriveId, MissionSnapshot, Role};

use crate::actor::Actor;
use crate::drive;
use crate::failure::Failure;
use crate::output::warn_now;
use crate::state::Store;

/// What a folder holds, as far as a change can be seen: each file's size and time.
type Fingerprint = BTreeMap<PathBuf, (u64, Option<SystemTime>)>;

fn fingerprint(folder: &Path) -> Fingerprint {
    let mut seen = Fingerprint::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        // A folder that cannot be read is read as empty: the next look tries again.
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_dir() {
                pending.push(path);
            } else {
                seen.insert(path, (meta.len(), meta.modified().ok()));
            }
        }
    }
    seen
}

/// A drive the session writes: its folder and what was last saved or seen of it.
struct Watched {
    id: DriveId,
    folder: PathBuf,
    saved: Fingerprint,
    seen: Fingerprint,
    changed: Instant,
}

/// The drives of one session, saved by the job's own token.
pub struct Drives {
    watched: Vec<Watched>,
    role: Role,
    quiet: Duration,
}

impl Drives {
    /// Restores the drives of the mission in `reader`'s worktree, each one the role may
    /// read, and keeps those it may also save. `reader` reads with the runner's token, so
    /// a drive is restored whatever the job token is scoped to.
    pub fn restore(
        reader: &Store,
        mission: &MissionSnapshot,
        role: Role,
        quiet: Duration,
    ) -> Result<Self, Failure> {
        let mut ids: Vec<DriveId> = Vec::new();
        for id in mission.mission.drive.iter().chain(&mission.mission.drives) {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        let mut watched = Vec::new();
        for id in ids {
            let what = format!("cannot restore {id} for the {role}");
            let drive = match reader.read::<Drive>(id) {
                Ok(Some(entry)) => entry.snapshot,
                Ok(None) => continue,
                Err(err) => return Err(Failure::store(&what, &err)),
            };
            if drive.cleaned.is_some() || !drive.may_restore(role) {
                continue;
            }
            let writable = drive.may_save(role);
            let (_, folder) = drive::restore_folder(reader, &drive, role, !writable, |err| {
                Failure::store(&what, &err)
            })?;
            if writable {
                let held = fingerprint(&folder);
                watched.push(Watched {
                    id,
                    folder,
                    saved: held.clone(),
                    seen: held,
                    changed: Instant::now(),
                });
            }
        }
        Ok(Self {
            watched,
            role,
            quiet,
        })
    }

    /// Saves each drive whose folder changed and has been still for the quiet time.
    pub fn tick(&mut self, saver: &Store, now: Instant) {
        for drive in &mut self.watched {
            let here = fingerprint(&drive.folder);
            if here != drive.seen {
                drive.seen = here;
                drive.changed = now;
                continue;
            }
            if drive.seen != drive.saved && now.duration_since(drive.changed) >= self.quiet {
                if save(saver, drive.id, self.role) {
                    drive.saved = drive.seen.clone();
                } else {
                    // Tried again after another quiet time, not at every tick.
                    drive.changed = now;
                }
            }
        }
    }

    /// Saves every drive that changed since its last save, as the session ends.
    pub fn finish(&mut self, saver: &Store) {
        for drive in &mut self.watched {
            let here = fingerprint(&drive.folder);
            if here != drive.saved && save(saver, drive.id, self.role) {
                drive.saved = here;
            }
        }
    }
}

/// One save as `role`, from the head the folder was restored at. A failure is a warning:
/// the session's work is in its folder, and the end of the job does not wait on it.
fn save(saver: &Store, id: DriveId, role: Role) -> bool {
    let writer = saver.writer();
    let Ok(writer) = writer else {
        warn_now(&format!("{id} not saved: cannot take the store"));
        return false;
    };
    match drive::save_folder(
        &writer,
        id,
        Actor::Agent(role),
        "saved when writing stopped",
    ) {
        Ok(_) => true,
        Err(failure) => {
            warn_now(&format!("{id} not saved: {failure}"));
            false
        }
    }
}
