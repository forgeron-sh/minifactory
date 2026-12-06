//! `minifactory project export <dir>` and `import <dir>` (DEC-0109): a project leaves a
//! server as plain files a human can read without it, and enters an empty project of any
//! server from them.
//!
//! ```text
//! <dir>/events.jsonl                every event, one per line, in `syncId` order
//! <dir>/snapshots.jsonl             the snapshot of every entity, as the export read it
//! <dir>/settings.jsonl              the factory's Settings events, in order
//! <dir>/saves.jsonl                 one line per save of a drive
//! <dir>/drives/<DRV>/<save>/<path>  the files of each save
//! <dir>/drive_files.jsonl           one line per live file of a drive, with its version
//! <dir>/drives/<DRV>/files/<path>   the live files of each drive (DEC-0117)
//! <dir>/logs/<SES>.log              the log of each session
//! <dir>/manifest.json               schema version, last `syncId`, counters, counts
//! ```
//!
//! The manifest is written last, so a directory without one is an export that stopped.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::Result;
use minifactory_cli::client::Client;
use minifactory_model::{DriveId, SessionId, check_path};
use minifactory_protocol::{
    Bundle, BundleFile, Entity, ExportManifest, ExportedEvent, ExportedFile, ExportedSave,
    ExportedSetting, Versioned,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;

const MANIFEST: &str = "manifest.json";
const EVENTS: &str = "events.jsonl";
const SNAPSHOTS: &str = "snapshots.jsonl";
const SAVES: &str = "saves.jsonl";
const SETTINGS: &str = "settings.jsonl";
const DRIVE_FILES: &str = "drive_files.jsonl";

/// How many events travel in one request of an import.
const BATCH: usize = 500;

fn client(what: &str) -> Result<Client> {
    let store = crate::init::open()?;
    store
        .client()
        .cloned()
        .map_err(|err| Failure::store(what, &err).into())
}

fn io(what: &str, path: &Path, err: &std::io::Error) -> Failure {
    Failure::new(what, format!("{}: {err}", path.display()), None)
}

fn server(what: &str, err: impl std::fmt::Display) -> Failure {
    Failure::new(what, err, None)
}

fn write_lines<T: Serialize>(
    what: &str,
    path: &Path,
    lines: impl IntoIterator<Item = T>,
) -> Result<(), Failure> {
    let file = File::create(path).map_err(|err| io(what, path, &err))?;
    let mut out = BufWriter::new(file);
    for line in lines {
        serde_json::to_writer(&mut out, &line).map_err(|err| server(what, err))?;
        out.write_all(b"\n").map_err(|err| io(what, path, &err))?;
    }
    out.flush().map_err(|err| io(what, path, &err))
}

fn read_lines<T: DeserializeOwned>(what: &str, path: &Path) -> Result<Vec<T>, Failure> {
    let file = File::open(path).map_err(|err| io(what, path, &err))?;
    let mut lines = Vec::new();
    for (number, line) in BufReader::new(file).lines().enumerate() {
        let line = line.map_err(|err| io(what, path, &err))?;
        if line.trim().is_empty() {
            continue;
        }
        lines.push(serde_json::from_str(&line).map_err(|err| {
            Failure::new(
                what,
                format!("{} line {}: {err}", path.display(), number + 1),
                None,
            )
        })?);
    }
    Ok(lines)
}

fn drive_dir(dir: &Path, drive: DriveId, save: u64) -> PathBuf {
    dir.join("drives")
        .join(drive.to_string())
        .join(save.to_string())
}

/// Where the live files of a drive are kept in an export. A save's folder is a number, so
/// the two never meet.
fn live_dir(dir: &Path, drive: DriveId) -> PathBuf {
    dir.join("drives").join(drive.to_string()).join("files")
}

/// The files under `root`, with `/` separators, sorted.
fn read_tree(what: &str, root: &Path) -> Result<Vec<BundleFile>, Failure> {
    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder).map_err(|err| io(what, &folder, &err))? {
            let entry = entry.map_err(|err| io(what, &folder, &err))?;
            let path = entry.path();
            let kind = entry.file_type().map_err(|err| io(what, &path, &err))?;
            if kind.is_symlink() {
                return Err(Failure::new(
                    what,
                    format!("{} is a link: an export holds files only", path.display()),
                    None,
                ));
            }
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            let relative = path
                .strip_prefix(root)
                .map_err(|err| server(what, err))?
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            let bytes = fs::read(&path).map_err(|err| io(what, &path, &err))?;
            files.push(BundleFile {
                path: relative,
                bytes,
            });
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

/// `minifactory project export <dir>`: the project's events, snapshots, saves and logs.
pub fn export(dir: &str) -> Result<Output> {
    let what = format!("cannot export to {dir}");
    let dir = PathBuf::from(dir);
    if dir.exists()
        && dir
            .read_dir()
            .map_err(|err| io(&what, &dir, &err))?
            .next()
            .is_some()
    {
        return Err(Failure::new(
            &what,
            format!("{} is not empty", dir.display()),
            Some("name a folder that does not exist yet".to_owned()),
        )
        .into());
    }
    let client = client(&what)?;
    fs::create_dir_all(&dir).map_err(|err| io(&what, &dir, &err))?;
    // One transaction of the server reads the manifest and the snapshots, so they agree;
    // the events and saves are read up to the manifest's `syncId`, which later writes
    // cannot change.
    let state = client.export_state().map_err(|err| server(&what, err))?;
    let manifest = state.manifest;
    let mut events = Vec::new();
    let mut after = 0;
    loop {
        let page = client
            .export_events(after, manifest.last_sync_id)
            .map_err(|err| server(&what, err))?;
        events.extend(page.events);
        after = page.next;
        if page.done {
            break;
        }
    }
    if u64::try_from(events.len()).ok() != Some(manifest.events) {
        return Err(Failure::new(
            &what,
            format!(
                "the server gave {} events and its manifest counts {}",
                events.len(),
                manifest.events
            ),
            Some("minifactory project export again".to_owned()),
        )
        .into());
    }
    write_lines(&what, &dir.join(EVENTS), &events)?;
    write_lines(&what, &dir.join(SNAPSHOTS), &state.entities)?;
    let settings = client
        .export_settings(manifest.last_sync_id)
        .map_err(|err| server(&what, err))?;
    if u64::try_from(settings.len()).ok() != Some(manifest.settings) {
        return Err(Failure::new(
            &what,
            format!(
                "the server gave {} settings events and its manifest counts {}",
                settings.len(),
                manifest.settings
            ),
            Some("minifactory project export again".to_owned()),
        )
        .into());
    }
    write_lines(&what, &dir.join(SETTINGS), &settings)?;
    let saves = client
        .export_saves(manifest.last_sync_id)
        .map_err(|err| server(&what, err))?;
    for save in &saves {
        let target = drive_dir(&dir, save.drive, save.save);
        fs::create_dir_all(&target).map_err(|err| io(&what, &target, &err))?;
        let files = client
            .drive_files(save.drive, save.save)
            .map_err(|err| server(&what, err))?;
        for file in files.files {
            // The server is not trusted with where a file goes.
            check_path(&file.path).map_err(|issue| {
                Failure::new(
                    &what,
                    format!("{:?} in {}: {issue}", file.path, save.drive),
                    None,
                )
            })?;
            let path = target.join(&file.path);
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder).map_err(|err| io(&what, folder, &err))?;
            }
            fs::write(&path, &file.bytes).map_err(|err| io(&what, &path, &err))?;
        }
    }
    write_lines(&what, &dir.join(SAVES), &saves)?;
    let live = client
        .export_files(manifest.last_sync_id)
        .map_err(|err| server(&what, err))?;
    if u64::try_from(live.len()).ok() != Some(manifest.drive_files) {
        return Err(Failure::new(
            &what,
            format!(
                "the server gave {} drive files and its manifest counts {}",
                live.len(),
                manifest.drive_files
            ),
            Some("minifactory project export again".to_owned()),
        )
        .into());
    }
    let mut drives: Vec<DriveId> = live.iter().map(|file| file.drive).collect();
    drives.dedup();
    for drive in drives {
        let target = live_dir(&dir, drive);
        fs::create_dir_all(&target).map_err(|err| io(&what, &target, &err))?;
        let bundle = client
            .export_file_bundle(drive, manifest.last_sync_id)
            .map_err(|err| server(&what, err))?;
        for file in bundle.files {
            // The server is not trusted with where a file goes.
            check_path(&file.path).map_err(|issue| {
                Failure::new(&what, format!("{:?} in {drive}: {issue}", file.path), None)
            })?;
            let path = target.join(&file.path);
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder).map_err(|err| io(&what, folder, &err))?;
            }
            fs::write(&path, &file.bytes).map_err(|err| io(&what, &path, &err))?;
        }
    }
    write_lines(&what, &dir.join(DRIVE_FILES), &live)?;
    let mut logs = 0_u64;
    for versioned in &state.entities {
        let Entity::Session(session) = &versioned.entity else {
            continue;
        };
        let id = session.id;
        if let Some(bytes) = client.read_log(id).map_err(|err| server(&what, err))? {
            let folder = dir.join("logs");
            fs::create_dir_all(&folder).map_err(|err| io(&what, &folder, &err))?;
            let path = folder.join(format!("{id}.log"));
            fs::write(&path, bytes).map_err(|err| io(&what, &path, &err))?;
            logs += 1;
        }
    }
    let path = dir.join(MANIFEST);
    let text = serde_json::to_string_pretty(&manifest).map_err(|err| server(&what, err))?;
    fs::write(&path, text + "\n").map_err(|err| io(&what, &path, &err))?;
    let line = format!(
        "export {}  {} events, {} entities, {} saves, {} drive files, {logs} logs",
        dir.display(),
        manifest.events,
        manifest.entities,
        saves.len(),
        live.len()
    );
    Ok(Output::new(
        vec![line.clone()],
        json!({
            "dir": dir.display().to_string(),
            "last_sync_id": manifest.last_sync_id,
            "events": manifest.events,
            "entities": manifest.entities,
            "saves": saves.len(),
            "drive_files": live.len(),
            "logs": logs,
        }),
    )
    .with_human(vec![crate::ui::ok(&line)]))
}

/// `minifactory project import <dir>`: an export into this repository's project, which
/// must be empty, or be one an earlier import left half done, which starts over.
pub fn import(dir: &str) -> Result<Output> {
    let what = format!("cannot import {dir}");
    let dir = PathBuf::from(dir);
    let path = dir.join(MANIFEST);
    let text = fs::read_to_string(&path).map_err(|err| {
        Failure::new(
            &what,
            format!("{}: {err}", path.display()),
            Some("name a folder `minifactory project export` finished".to_owned()),
        )
    })?;
    let manifest: ExportManifest = serde_json::from_str(&text)
        .map_err(|err| Failure::new(&what, format!("{}: {err}", path.display()), None))?;
    let events: Vec<ExportedEvent> = read_lines(&what, &dir.join(EVENTS))?;
    let snapshots: Vec<Versioned> = read_lines(&what, &dir.join(SNAPSHOTS))?;
    let saves: Vec<ExportedSave> = read_lines(&what, &dir.join(SAVES))?;
    // An export written before Settings travelled has no such file and no count.
    let settings_path = dir.join(SETTINGS);
    let settings: Vec<ExportedSetting> = if settings_path.is_file() {
        read_lines(&what, &settings_path)?
    } else {
        Vec::new()
    };
    // An export written before drive files travelled has none and counts none.
    let live_path = dir.join(DRIVE_FILES);
    let live: Vec<ExportedFile> = if live_path.is_file() {
        read_lines(&what, &live_path)?
    } else {
        Vec::new()
    };
    if u64::try_from(live.len()).ok() != Some(manifest.drive_files) {
        return Err(Failure::new(
            &what,
            format!(
                "{DRIVE_FILES} holds {} drive files and the manifest {}",
                live.len(),
                manifest.drive_files
            ),
            None,
        )
        .into());
    }
    if u64::try_from(settings.len()).ok() != Some(manifest.settings) {
        return Err(Failure::new(
            &what,
            format!(
                "settings.jsonl holds {} settings events and the manifest {}",
                settings.len(),
                manifest.settings
            ),
            None,
        )
        .into());
    }
    let client = client(&what)?;
    // An import that stops after this leaves the project importing; the same command
    // starts it over.
    let again = format!(
        "minifactory project import {} again starts it over",
        dir.display()
    );
    let failed =
        |err: minifactory_cli::client::ClientError| Failure::new(&what, err, Some(again.clone()));
    // What the folder can say is checked before the project is touched, so a damaged
    // export is refused with nothing written.
    for meta in &saves {
        if !drive_dir(&dir, meta.drive, meta.save).is_dir() && meta.files != 0 {
            return Err(Failure::new(
                &what,
                format!(
                    "{} holds no files for {} save {}",
                    dir.display(),
                    meta.drive,
                    meta.save
                ),
                None,
            )
            .into());
        }
    }
    if u64::try_from(saves.len()).ok() != Some(manifest.saves) {
        return Err(Failure::new(
            &what,
            format!(
                "saves.jsonl holds {} saves and the manifest {}",
                saves.len(),
                manifest.saves
            ),
            None,
        )
        .into());
    }
    let logs = dir.join("logs");
    let mut log_files = Vec::new();
    if logs.is_dir() {
        for entry in fs::read_dir(&logs).map_err(|err| io(&what, &logs, &err))? {
            let path = entry.map_err(|err| io(&what, &logs, &err))?.path();
            let session: SessionId = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .and_then(|stem| stem.parse().ok())
                .ok_or_else(|| {
                    Failure::new(
                        &what,
                        format!("{} is no session's log", path.display()),
                        None,
                    )
                })?;
            log_files.push((session, path));
        }
    }
    // The server refuses a schema it does not hold and a project that is not empty here,
    // before it writes anything.
    client
        .import_begin(&manifest)
        .map_err(|err| server(&what, err))?;
    for batch in events.chunks(BATCH) {
        client.import_events(batch).map_err(failed)?;
    }
    client.import_settings(&settings).map_err(failed)?;
    for meta in &saves {
        let source = drive_dir(&dir, meta.drive, meta.save);
        let files = if source.is_dir() {
            read_tree(&what, &source)?
        } else if meta.files == 0 {
            Vec::new()
        } else {
            return Err(Failure::new(
                &what,
                format!(
                    "{} holds no files for {} save {}",
                    dir.display(),
                    meta.drive,
                    meta.save
                ),
                None,
            )
            .into());
        };
        client
            .import_save(meta, &Bundle { files })
            .map_err(failed)?;
    }
    let mut drives: Vec<DriveId> = live.iter().map(|file| file.drive).collect();
    drives.dedup();
    for drive in drives {
        let own: Vec<ExportedFile> = live
            .iter()
            .filter(|file| file.drive == drive)
            .cloned()
            .collect();
        let source = live_dir(&dir, drive);
        if !source.is_dir() {
            return Err(Failure::new(
                &what,
                format!("{} holds no files for {drive}", dir.display()),
                None,
            )
            .into());
        }
        let content = Bundle {
            files: read_tree(&what, &source)?,
        };
        client.import_files(drive, &own, &content).map_err(failed)?;
    }
    let mut sent = 0_u64;
    for (session, path) in &log_files {
        let bytes = fs::read(path).map_err(|err| io(&what, path, &err))?;
        client.import_log(*session, &bytes).map_err(failed)?;
        sent += 1;
    }
    client.import_finish(&snapshots).map_err(failed)?;
    let line = format!(
        "import {}  {} events, {} entities, {} saves, {} drive files, {sent} logs",
        dir.display(),
        manifest.events,
        manifest.entities,
        saves.len(),
        live.len()
    );
    Ok(Output::new(
        vec![line.clone()],
        json!({
            "dir": dir.display().to_string(),
            "events": manifest.events,
            "entities": manifest.entities,
            "saves": saves.len(),
            "drive_files": live.len(),
            "logs": sent,
        }),
    )
    .with_human(vec![crate::ui::ok(&line)]))
}
