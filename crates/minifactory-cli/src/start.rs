//! `minifactory start`: the workspace of DEC-0115, written as files under `.minifactory/`
//! of the worktree. The server composes the pack; this side writes it read-only, keeps it
//! out of git, and refreshes it.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use anyhow::Result;
use minifactory_model::{EntityKind, MissionId, Role, Session, SessionId};
use minifactory_protocol::Workspace;
use serde_json::json;

use crate::actor::Actor;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;

/// The folder of the workspace, in the root of the worktree.
pub const FOLDER: &str = ".minifactory";

pub fn run(id: &str, refresh: bool, role: Option<Role>) -> Result<Output> {
    let store = crate::init::open()?;
    let (mission, role) = target(&store, id, role)?;
    let what = format!("cannot start {id}");
    let pack = store
        .client()
        .and_then(|client| Ok(client.workspace(mission, role)?))
        .map_err(|err| Failure::store(&what, &err))?;
    let root = worktree_root(&what)?;
    let folder = root.join(FOLDER);
    exclude(&root, &what)?;
    let changes = write(&folder, &pack, refresh)
        .map_err(|why| Failure::new(&what, format!("{}: {why}", folder.display()), None))?;
    let readme = folder.join("README.md");
    Ok(Output::new(
        vec![readme.display().to_string()],
        json!({
            "readme": readme.display().to_string(),
            "sync_id": pack.sync_id,
            "written": changes.written,
            "removed": changes.removed,
        }),
    ))
}

/// The mission and the role: a session gives both, a mission takes the role asked for,
/// else the role marker's, else coder.
fn target(store: &crate::state::Store, id: &str, asked: Option<Role>) -> Result<(MissionId, Role)> {
    if id.starts_with("SES-") {
        let session: SessionId = shown::parse(id, EntityKind::Session)?;
        let found: Session = shown::read(store, session)?;
        let mission = found.mission.ok_or_else(|| {
            Failure::new(
                format!("cannot start {id}"),
                "the session is bound to the project and has no mission",
                None,
            )
        })?;
        return Ok((mission, asked.unwrap_or(found.role)));
    }
    let mission: MissionId = shown::parse(id, EntityKind::Mission)?;
    let role = match asked {
        Some(role) => role,
        None => match Actor::from_env()? {
            Actor::Agent(role) => role,
            Actor::Human => Role::Coder,
        },
    };
    Ok((mission, role))
}

fn git(dir: &Path, args: &[&str], what: &str) -> Result<String, Failure> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|err| Failure::new(what, format!("cannot run git: {err}"), None))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned())
    } else {
        let error = String::from_utf8_lossy(&output.stderr);
        Err(Failure::new(
            what,
            format!(
                "git {}: {}",
                args.join(" "),
                error.lines().next().unwrap_or("failed")
            ),
            None,
        ))
    }
}

fn worktree_root(what: &str) -> Result<PathBuf, Failure> {
    let here = std::env::current_dir().map_err(|err| {
        Failure::new(
            what,
            format!("cannot read the current directory: {err}"),
            None,
        )
    })?;
    git(&here, &["rev-parse", "--show-toplevel"], what).map(PathBuf::from)
}

/// Adds the folder to `info/exclude`, once, so `git status` and `git add -A` leave it
/// alone. A worktree shares the file of its repository.
fn exclude(root: &Path, what: &str) -> Result<(), Failure> {
    let listed = git(root, &["rev-parse", "--git-path", "info/exclude"], what)?;
    let file = root.join(listed);
    let line = format!("/{FOLDER}/");
    let held = std::fs::read_to_string(&file).unwrap_or_default();
    if held.lines().any(|held| held == line) {
        return Ok(());
    }
    let failed = |err: std::io::Error| {
        Failure::new(
            what,
            format!("cannot write {}: {err}", file.display()),
            None,
        )
    };
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    let separator = if held.is_empty() || held.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    std::fs::write(&file, format!("{held}{separator}{line}\n")).map_err(failed)
}

struct Changes {
    written: Vec<String>,
    removed: Vec<String>,
}

/// Makes the folder hold exactly the pack. Without `refresh` the folder is emptied first;
/// with it a file whose content is the pack's is left as it is.
fn write(folder: &Path, pack: &Workspace, refresh: bool) -> Result<Changes, String> {
    if !refresh && folder.exists() {
        remove_tree(folder)?;
    }
    let mut changes = Changes {
        written: Vec::new(),
        removed: Vec::new(),
    };
    let mut wanted = BTreeSet::new();
    for file in &pack.files {
        let relative = safe(&file.path)?;
        wanted.insert(file.path.clone());
        let target = folder.join(relative);
        if refresh && std::fs::read_to_string(&target).is_ok_and(|held| held == file.content) {
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("{}: {err}", parent.display()))?;
        }
        replace(&target, &file.content)?;
        if file.read_only {
            seal(&target)?;
        }
        changes.written.push(file.path.clone());
    }
    if refresh {
        for held in held_files(folder, folder)? {
            if !wanted.contains(&held) {
                remove_file(&folder.join(&held))?;
                changes.removed.push(held);
            }
        }
    }
    Ok(changes)
}

/// A path the pack names, refused where it would leave the folder.
fn safe(path: &str) -> Result<&Path, String> {
    let relative = Path::new(path);
    let plain = relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if path.is_empty() || !plain {
        return Err(format!(
            "the pack names {path:?}, which is not inside {FOLDER}/"
        ));
    }
    Ok(relative)
}

/// Every file under `at`, as a path with `/` relative to `root`.
fn held_files(root: &Path, at: &Path) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(at) else {
        return Ok(found);
    };
    for entry in entries {
        let path = entry
            .map_err(|err| format!("{}: {err}", at.display()))?
            .path();
        if path.is_dir() {
            found.extend(held_files(root, &path)?);
        } else if let Ok(relative) = path.strip_prefix(root) {
            let parts: Vec<String> = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            found.push(parts.join("/"));
        }
    }
    Ok(found)
}

/// A read-only file is replaced by writing a new one, not by writing into it.
fn replace(target: &Path, content: &str) -> Result<(), String> {
    if target.exists() {
        remove_file(target)?;
    }
    std::fs::write(target, content).map_err(|err| format!("{}: {err}", target.display()))
}

#[expect(
    clippy::permissions_set_readonly_false,
    reason = "the files are the tool's own, made read-only by `seal`; removal must undo it on Windows"
)]
fn remove_file(path: &Path) -> Result<(), String> {
    if let Ok(meta) = std::fs::metadata(path) {
        let mut permissions = meta.permissions();
        permissions.set_readonly(false);
        std::fs::set_permissions(path, permissions)
            .map_err(|err| format!("{}: {err}", path.display()))?;
    }
    std::fs::remove_file(path).map_err(|err| format!("{}: {err}", path.display()))?;
    // Left-over empty folders of a removed milestone would show a layout the pack lacks.
    if let Some(parent) = path.parent() {
        // Fails while the folder still holds files, which is what is wanted.
        std::fs::remove_dir(parent).ok();
    }
    Ok(())
}

fn remove_tree(folder: &Path) -> Result<(), String> {
    for held in held_files(folder, folder)? {
        remove_file(&folder.join(held))?;
    }
    if folder.exists() {
        std::fs::remove_dir_all(folder).map_err(|err| format!("{}: {err}", folder.display()))?;
    }
    Ok(())
}

fn seal(path: &Path) -> Result<(), String> {
    let mut permissions = std::fs::metadata(path)
        .map_err(|err| format!("{}: {err}", path.display()))?
        .permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(path, permissions).map_err(|err| format!("{}: {err}", path.display()))
}
