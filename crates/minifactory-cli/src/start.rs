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
use crate::instructions;
use crate::output::Output;
use crate::shown;

/// The folder of the workspace, in the root of the worktree.
pub const FOLDER: &str = ".minifactory";

pub fn run(id: &str, refresh: bool, role: Option<Role>) -> Result<Output> {
    let store = crate::init::open()?;
    let (mission, role) = target(&store, id, role)?;
    let what = format!("cannot start {id}");
    let root = worktree_root(&what)?;
    let agent = crate::run::default_agent(&what)?;
    let prepared = prepare(&store, &root, mission, role, agent.as_ref(), refresh, &what)?;
    let folder = root.join(FOLDER);
    let mut output = Output::new(
        vec![prepared.readme.display().to_string()],
        json!({
            "readme": prepared.readme.display().to_string(),
            "sync_id": prepared.sync_id,
            "written": prepared.written,
            "removed": prepared.removed,
            "skill": prepared.skill,
        }),
    );
    // The drives load for a session; a mission started by hand has none to hold them for.
    let named = id.starts_with("SES-").then_some(id);
    if let Some(session) = crate::watch::session_of(named)? {
        let drives = crate::watch::load(&store, &folder, session, role)
            .map_err(|err| Failure::new(&what, format!("the drives: {err}"), None))?;
        output.insert("drives", json!(drives));
    }
    Ok(output)
}

/// What a start wrote.
pub(crate) struct Prepared {
    pub readme: PathBuf,
    pub sync_id: u64,
    pub written: Vec<String>,
    pub removed: Vec<String>,
    pub skill: Option<String>,
}

/// The workspace of `mission` for `role` in the worktree `root`: the pack from the server,
/// and the role's method as `agent` loads it. The runner calls it for several sessions in
/// one process, so nothing here reads the current directory.
pub(crate) fn prepare(
    store: &crate::state::Store,
    root: &Path,
    mission: MissionId,
    role: Role,
    agent: Option<&crate::run::AgentConfig>,
    refresh: bool,
    what: &str,
) -> Result<Prepared, Failure> {
    let mut pack = store
        .client()
        .and_then(|client| Ok(client.workspace(mission, role)?))
        .map_err(|err| Failure::store(what, &err))?;
    let folder = root.join(FOLDER);
    let method = method_of(role, agent, what)?;
    if let Method::File(text) = &method {
        point_to_file(&mut pack, text);
    }
    fill_context(root, &mut pack);
    exclude(root, &format!("/{FOLDER}/"), what)?;
    let skill = load_method(root, role, &method, true, what)?;
    let changes = write(&folder, &pack, refresh)
        .map_err(|why| Failure::new(what, format!("{}: {why}", folder.display()), None))?;
    Ok(Prepared {
        readme: folder.join("README.md"),
        sync_id: pack.sync_id,
        written: changes.written,
        removed: changes.removed,
        skill,
    })
}

/// The workspace of the triage agent's session in `root`, which is no worktree: the project
/// pack the server composes for the job's token, and the role's method as `agent` loads it.
/// Nothing is kept out of git, since the folder holds no repository.
pub(crate) fn prepare_project(
    client: &minifactory_cli::client::Client,
    root: &Path,
    agent: Option<&crate::run::AgentConfig>,
    what: &str,
) -> Result<Prepared, Failure> {
    let mut pack = client
        .triage_workspace()
        .map_err(|err| Failure::new(what, err, None))?;
    let folder = root.join(FOLDER);
    let method = method_of(Role::Triage, agent, what)?;
    if let Method::File(text) = &method {
        point_to_file(&mut pack, text);
    }
    let skill = load_method(root, Role::Triage, &method, false, what)?;
    let changes = write(&folder, &pack, false)
        .map_err(|why| Failure::new(what, format!("{}: {why}", folder.display()), None))?;
    Ok(Prepared {
        readme: folder.join("README.md"),
        sync_id: pack.sync_id,
        written: changes.written,
        removed: changes.removed,
        skill,
    })
}

/// The largest context file copied whole. A bigger one is named, not copied, so a mission
/// that lists a data file does not fill the workspace.
const CONTEXT_CAP: u64 = 256 * 1024;

const CONTEXT_FOLDER: &str = "context/";

/// Replaces the placeholders the server wrote under `context/` with the files as they are
/// on the base of the worktree: where its branch left the default branch, else its head.
/// A path the base lacks keeps the placeholder, which names it.
fn fill_context(root: &Path, pack: &mut Workspace) {
    let Some(base) = base_commit(root) else {
        return;
    };
    for file in &mut pack.files {
        let Some(path) = file.path.strip_prefix(CONTEXT_FOLDER) else {
            continue;
        };
        // The model refuses such a path at planning; a pack from elsewhere is not trusted.
        if safe(path).is_err() {
            continue;
        }
        let object = format!("{base}:{path}");
        let Some(size) = git_bytes(root, &["cat-file", "-s", &object])
            .and_then(|bytes| String::from_utf8(bytes).ok()?.trim().parse::<u64>().ok())
        else {
            continue;
        };
        if size > CONTEXT_CAP {
            file.content = format!(
                "`{path}` is {size} bytes, over the cap of {CONTEXT_CAP} bytes, so it is not copied. Read it with git on the base.\n"
            );
            continue;
        }
        let Some(bytes) = git_bytes(root, &["cat-file", "blob", &object]) else {
            continue;
        };
        file.content = match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => format!("`{path}` is not text, so it is not copied.\n"),
        };
    }
}

/// Where the branch of the worktree left the default branch, else the head; none in a
/// repository with no commit.
fn base_commit(root: &Path) -> Option<String> {
    ["merge-base origin/main HEAD", "rev-parse --verify HEAD"]
        .iter()
        .find_map(|command| {
            let args: Vec<&str> = command.split(' ').collect();
            let bytes = git_bytes(root, &args)?;
            let commit = String::from_utf8(bytes).ok()?.trim().to_owned();
            (!commit.is_empty()).then_some(commit)
        })
}

/// The output of git when it succeeds, none otherwise.
fn git_bytes(dir: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}

/// What the watcher owns inside the folder: the pack never writes it, and a start never
/// removes it, so a change the agent has not sent survives a second start.
fn kept(path: &str) -> bool {
    path.starts_with("drives/") || path.starts_with("sync/") || path == "conflicts.md"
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

/// Where the role's method goes (DEC-0116).
enum Method {
    /// A skill, in this folder of the worktree.
    Skill(String),
    /// A tool with no skills folder: the text, in `INSTRUCTIONS.md` of the workspace.
    File(&'static str),
}

/// The method file of a tool that reads no skills.
const INSTRUCTIONS_FILE: &str = "INSTRUCTIONS.md";

/// The folder of Claude Code, the tool a project runs under unless `agent.toml` says
/// another.
const CLAUDE_SKILLS: &str = ".claude/skills";

fn method_of(
    role: Role,
    agent: Option<&crate::run::AgentConfig>,
    what: &str,
) -> Result<Method, Failure> {
    let folder = match agent {
        None => Some(CLAUDE_SKILLS.to_owned()),
        Some(agent) => agent.skills.clone().or_else(|| {
            let program = agent.command.first().map(Path::new)?;
            (program.file_stem()? == "claude").then(|| CLAUDE_SKILLS.to_owned())
        }),
    };
    let text = instructions::text_of(role)
        .ok_or_else(|| Failure::new(what, format!("{role} has no method to load"), None))?;
    Ok(match (folder, instructions::skill_of(role)) {
        (Some(folder), Some(_)) => Method::Skill(folder),
        (Some(_) | None, _) => Method::File(text),
    })
}

/// The pack says where to read; for a tool with no skills the README also names the file.
fn point_to_file(pack: &mut Workspace, text: &str) {
    for file in &mut pack.files {
        if file.path == "README.md" {
            file.content.push_str(&format!(
                "\n## Your method\n\nThis tool loads no skills: read `{INSTRUCTIONS_FILE}` first.\n"
            ));
        }
    }
    pack.files.push(minifactory_protocol::WorkspaceFile {
        path: INSTRUCTIONS_FILE.to_owned(),
        content: text.to_owned(),
        read_only: true,
    });
}

/// Writes the role's skill into the skills folder, leaves out of commits what it wrote,
/// and removes the skill of another role a session before left. Returns the path of the
/// skill, none when the method is a file.
fn load_method(
    root: &Path,
    role: Role,
    method: &Method,
    tracked: bool,
    what: &str,
) -> Result<Option<String>, Failure> {
    let Method::Skill(folder) = method else {
        return Ok(None);
    };
    let Some(skill) = instructions::skill_of(role) else {
        return Ok(None);
    };
    let failed = |path: &Path, err: std::io::Error| {
        Failure::new(what, format!("{}: {err}", path.display()), None)
    };
    let skills = root.join(folder);
    for other in instructions::all_skills() {
        let held = skills.join(other.name);
        if other.name != skill.name && held.exists() {
            std::fs::remove_dir_all(&held).map_err(|err| failed(&held, err))?;
        }
    }
    let own = skills.join(skill.name);
    if own.exists() {
        std::fs::remove_dir_all(&own).map_err(|err| failed(&own, err))?;
    }
    std::fs::create_dir_all(&own).map_err(|err| failed(&own, err))?;
    let file = own.join("SKILL.md");
    std::fs::write(&file, skill.file()).map_err(|err| failed(&file, err))?;
    if tracked {
        exclude(root, &format!("/{folder}/{}/", skill.name), what)?;
    }
    Ok(Some(file.display().to_string()))
}

/// Removes the skill `load_method` wrote for `role`, so the next session in this worktree
/// starts with only what its own `start` loads. A tool that reads a file is left alone:
/// the file is part of the workspace the pack owns.
pub(crate) fn unload_method(root: &Path, role: Role, what: &str) -> Result<(), Failure> {
    let agent = crate::run::default_agent(what)?;
    let Method::Skill(folder) = method_of(role, agent.as_ref(), what)? else {
        return Ok(());
    };
    let Some(skill) = instructions::skill_of(role) else {
        return Ok(());
    };
    let own = root.join(folder).join(skill.name);
    if own.exists() {
        std::fs::remove_dir_all(&own)
            .map_err(|err| Failure::new(what, format!("{}: {err}", own.display()), None))?;
    }
    Ok(())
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

pub(crate) fn worktree_root(what: &str) -> Result<PathBuf, Failure> {
    let here = std::env::current_dir().map_err(|err| {
        Failure::new(
            what,
            format!("cannot read the current directory: {err}"),
            None,
        )
    })?;
    git(&here, &["rev-parse", "--show-toplevel"], what).map(PathBuf::from)
}

/// Adds `line` to `info/exclude`, once, so `git status` and `git add -A` leave the path
/// alone. A worktree shares the file of its repository.
fn exclude(root: &Path, line: &str, what: &str) -> Result<(), Failure> {
    let listed = git(root, &["rev-parse", "--git-path", "info/exclude"], what)?;
    let file = root.join(listed);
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
            if !wanted.contains(&held) && !kept(&held) {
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
        // Removing the last file of a folder removed the folder.
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("{}: {err}", parent.display()))?;
        }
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
        if !kept(&held) {
            remove_file(&folder.join(held))?;
        }
    }
    remove_empty(folder)
}

/// Removes the folders under `at` that hold nothing, and `at` itself when nothing of the
/// watcher's is in it.
fn remove_empty(at: &Path) -> Result<(), String> {
    let Ok(entries) = std::fs::read_dir(at) else {
        return Ok(());
    };
    for entry in entries {
        let path = entry
            .map_err(|err| format!("{}: {err}", at.display()))?
            .path();
        if path.is_dir() {
            remove_empty(&path)?;
        }
    }
    // Fails while something is left, which is what is wanted.
    std::fs::remove_dir(at).ok();
    Ok(())
}

fn seal(path: &Path) -> Result<(), String> {
    let mut permissions = std::fs::metadata(path)
        .map_err(|err| format!("{}: {err}", path.display()))?
        .permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(path, permissions).map_err(|err| format!("{}: {err}", path.display()))
}
