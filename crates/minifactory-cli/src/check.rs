//! `minifactory check mission`: the mission check of DEC-0086 stage 2, run as a check of
//! the pull request. It reads the mission from `work/missions/`, where a repository that
//! does not run on Minifactory keeps it (DEC-0001), and everything else from git at the
//! head and at the base.

use std::process::Command;

use minifactory_model::mission_check::{
    self, Changed, LoggedCommit, MissionCheck, SourcePair, parse_mission,
};
use minifactory_model::{EntityKind, MissionId};
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;
use crate::shown;

/// The base when none is given: the branch a mission's pull request merges into.
const DEFAULT_BASE: &str = "origin/main";

const MISSIONS: &str = "work/missions";

pub fn mission(id: &str, base: Option<&str>) -> anyhow::Result<Output> {
    let id: MissionId = shown::parse(id, EntityKind::Mission)?;
    let what = format!("cannot check {id}");
    let git = Git { what: &what };
    let base = base.unwrap_or(DEFAULT_BASE);
    let fork = git
        .run(&["merge-base", base, "HEAD"])
        .map_err(|why| {
            Failure::new(
                &what,
                format!("no common commit of {base} and HEAD: {why}"),
                Some("give the branch it merges into with --base".to_owned()),
            )
        })?
        .trim()
        .to_owned();
    let folder = folder_of(&git, id)?;
    let mission_text = git
        .show("HEAD", &format!("{folder}/mission.md"))
        .ok_or_else(|| {
            Failure::new(&what, format!("{folder}/mission.md is not committed"), None)
        })?;
    let mission = parse_mission(&mission_text)
        .map_err(|err| Failure::new(&what, format!("{folder}/mission.md: {err}"), None))?;
    let report = git.show("HEAD", &format!("{folder}/report.md"));
    let changed = changed(&git, &fork)?;
    let commits = commits(&git, &fork)?;
    let sources: Vec<SourcePair> = changed
        .iter()
        .filter(|change| {
            change.path.ends_with(".rs")
                || change
                    .from
                    .as_ref()
                    .is_some_and(|from| from.ends_with(".rs"))
        })
        .map(|change| SourcePair {
            path: change.path.clone(),
            before: git.show(&fork, change.from.as_deref().unwrap_or(&change.path)),
            after: git.show("HEAD", &change.path),
        })
        .collect();
    let lock_before = git.show(&fork, "Cargo.lock");
    let lock_after = git.show("HEAD", "Cargo.lock");
    let breaches = mission_check::check(&MissionCheck {
        folder: &folder,
        touches: &mission.touches,
        milestones: mission.milestones,
        changed: &changed,
        commits: &commits,
        sources: &sources,
        lock_before: lock_before.as_deref(),
        lock_after: lock_after.as_deref(),
        report: report.as_deref(),
    });
    let mut lines: Vec<String> = breaches.iter().map(ToString::to_string).collect();
    lines.extend(workspace_paths(&commits));
    let output = Output::new(
        lines.clone(),
        json!({ "mission": id.to_string(), "passed": lines.is_empty(), "breaches": lines }),
    );
    Ok(if lines.is_empty() {
        output
    } else {
        output.with_code(crate::failure::FAILED)
    })
}

/// The paths of `.minifactory/` that a commit holds, each said once (DEC-0115): the
/// workspace is generated and its exclusion does not stop `git add -f`.
fn workspace_paths(commits: &[LoggedCommit]) -> Vec<String> {
    let prefix = format!("{}/", crate::start::FOLDER);
    let mut paths: Vec<&str> = commits
        .iter()
        .flat_map(|commit| commit.paths.iter())
        .map(String::as_str)
        .filter(|path| path.starts_with(&prefix))
        .collect();
    paths.sort_unstable();
    paths.dedup();
    paths
        .into_iter()
        .map(|path| format!("{path}: the workspace is generated and never committed"))
        .collect()
}

/// Git, run in the current directory, its failure told as `what`.
struct Git<'a> {
    what: &'a str,
}

impl Git<'_> {
    /// Its standard output, or its first line of error.
    fn run(&self, args: &[&str]) -> Result<String, String> {
        let output = Command::new("git")
            .args(args)
            .output()
            .map_err(|err| format!("cannot run git: {err}"))?;
        if output.status.success() {
            String::from_utf8(output.stdout)
                .map_err(|_| "git printed a path that is not UTF-8".to_owned())
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            Err(error.lines().next().unwrap_or("git failed").to_owned())
        }
    }

    /// [`Git::run`], its failure made the command's.
    fn read(&self, args: &[&str]) -> Result<String, Failure> {
        self.run(args)
            .map_err(|why| Failure::new(self.what, format!("git {}: {why}", args.join(" ")), None))
    }

    /// The text of `path` at `rev`, or none where it does not exist there.
    fn show(&self, rev: &str, path: &str) -> Option<String> {
        self.run(&["cat-file", "blob", &format!("{rev}:{path}")])
            .ok()
    }
}

/// The mission's folder at the head: `work/missions/<ID>` or `work/missions/<ID>-<slug>`.
fn folder_of(git: &Git<'_>, id: MissionId) -> Result<String, Failure> {
    let listed = git.read(&[
        "ls-tree",
        "-z",
        "--name-only",
        "HEAD",
        &format!("{MISSIONS}/"),
    ])?;
    let own = id.to_string();
    let prefix = format!("{own}-");
    let found: Vec<&str> = listed
        .split('\0')
        .filter_map(|path| {
            path.strip_prefix(&format!("{MISSIONS}/"))
                .map(|name| (path, name))
        })
        .filter(|(_, name)| *name == own || name.starts_with(&prefix))
        .map(|(path, _)| path)
        .collect();
    match found.as_slice() {
        [one] => Ok((*one).to_owned()),
        [] => Err(Failure::new(
            git.what,
            format!("no folder {MISSIONS}/{own}-… holds the mission at HEAD"),
            None,
        )),
        [_, _, ..] => Err(Failure::new(
            git.what,
            format!(
                "more than one folder of {MISSIONS}/ is {own}: {}",
                found.join(", ")
            ),
            None,
        )),
    }
}

/// The paths changed from the fork to the head, a rename with the path it had.
fn changed(git: &Git<'_>, fork: &str) -> Result<Vec<Changed>, Failure> {
    let listed = git.read(&["diff", "--name-status", "-M", "-z", fork, "HEAD"])?;
    let mut fields = listed.split('\0').filter(|field| !field.is_empty());
    let mut found = Vec::new();
    while let Some(status) = fields.next() {
        // A rename or a copy names two paths, the old one first; any other status one.
        let two = status.starts_with('R') || status.starts_with('C');
        let first = fields.next();
        let (path, from) = if two {
            (fields.next(), first)
        } else {
            (first, None)
        };
        let Some(path) = path else {
            return Err(Failure::new(
                git.what,
                "git diff ended in the middle of an entry",
                None,
            ));
        };
        found.push(Changed {
            path: path.to_owned(),
            from: from.map(str::to_owned),
        });
    }
    Ok(found)
}

/// The commits from the fork to the head, oldest first, merges left out: a merge from
/// the base brings nothing of the milestones' own order.
fn commits(git: &Git<'_>, fork: &str) -> Result<Vec<LoggedCommit>, Failure> {
    let listed = git.read(&[
        "rev-list",
        "--reverse",
        "--no-merges",
        &format!("{fork}..HEAD"),
    ])?;
    listed
        .lines()
        .map(|id| {
            let subject = git.read(&["log", "-1", "--format=%s", id])?;
            let paths = git.read(&[
                "diff-tree",
                "--no-commit-id",
                "--name-only",
                "-r",
                "-z",
                "--root",
                id,
            ])?;
            let short = git.read(&["rev-parse", "--short", id])?;
            Ok(LoggedCommit {
                id: short.trim().to_owned(),
                subject: subject.trim().to_owned(),
                paths: paths
                    .split('\0')
                    .filter(|path| !path.is_empty())
                    .map(str::to_owned)
                    .collect(),
            })
        })
        .collect()
}
