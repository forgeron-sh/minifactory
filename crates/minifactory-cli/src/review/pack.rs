//! What the context pack and the gate read from a repository (DEC-0086 stages 1 and 3):
//! git is asked here, so the model's assembly stays pure.

use std::path::Path;
use std::process::{Command, Stdio};

use minifactory_model::review::{Caller, DiffId, RuleDocument};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReadError {
    #[error("cannot run git: {0}")]
    Spawn(#[from] std::io::Error),
    #[error("git {args}: {why}")]
    Git { args: String, why: String },
    #[error("git printed text that is not UTF-8")]
    NotUtf8,
}

fn git(repo: &Path, args: &[&str], stdin: Option<&str>) -> Result<String, ReadError> {
    let output = git_raw(repo, args, stdin)?;
    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|_| ReadError::NotUtf8)
    } else {
        Err(failed(args, &output))
    }
}

fn failed(args: &[&str], output: &std::process::Output) -> ReadError {
    let error = String::from_utf8_lossy(&output.stderr);
    ReadError::Git {
        args: args.join(" "),
        why: error.lines().next().unwrap_or("failed").to_owned(),
    }
}

/// Like [`git`], for the commands whose exit status 1 is an answer ("no match", "not
/// there"), which is none; any other failure stays an error.
fn git_or_none(repo: &Path, args: &[&str]) -> Result<Option<String>, ReadError> {
    let output = git_raw(repo, args, None)?;
    if output.status.success() {
        Ok(Some(
            String::from_utf8(output.stdout).map_err(|_| ReadError::NotUtf8)?,
        ))
    } else if output.status.code() == Some(1) {
        Ok(None)
    } else {
        Err(failed(args, &output))
    }
}

fn git_raw(
    repo: &Path,
    args: &[&str],
    stdin: Option<&str>,
) -> Result<std::process::Output, ReadError> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        use std::io::Write;
        pipe.write_all(text.as_bytes())?;
    }
    Ok(child.wait_with_output()?)
}

/// The documents at `paths`, read from the commit `base` and from nowhere else; `read_at` is the commit's full id, which `PackInputs.base` must be: what the
/// mission branch did to them is not seen. A path the base does not have is left out.
pub fn rules_from_base(
    repo: &Path,
    base: &str,
    paths: &[String],
) -> Result<Vec<RuleDocument>, ReadError> {
    let commit = git(
        repo,
        &["rev-parse", "--verify", &format!("{base}^{{commit}}")],
        None,
    )?;
    let commit = commit.trim().to_owned();
    let mut documents = Vec::new();
    for path in paths {
        let spec = format!("{commit}:{path}");
        let Some(text) = git_or_none(repo, &["rev-parse", "--verify", "--quiet", &spec])?
            .map(|_| git(repo, &["show", &spec], None))
            .transpose()?
        else {
            continue;
        };
        documents.push(RuleDocument {
            path: path.clone(),
            text,
            read_at: commit.clone(),
        });
    }
    Ok(documents)
}

/// The diff of the change from where it left the base, as the review reads it.
pub fn diff(repo: &Path, base: &str, head: &str) -> Result<String, ReadError> {
    git(repo, &["diff", &format!("{base}...{head}")], None)
}

/// The commits of the change, one line each.
pub fn log(repo: &Path, base: &str, head: &str) -> Result<String, ReadError> {
    git(
        repo,
        &["log", "--oneline", &format!("{base}..{head}")],
        None,
    )
}

/// The diff's identity by content: the same changes on other commits, after a rebase or a
/// force-push, give the same one. Whitespace counts (`--verbatim`).
pub fn diff_id(repo: &Path, base: &str, head: &str) -> Result<DiffId, ReadError> {
    let patch = diff(repo, base, head)?;
    let printed = git(repo, &["patch-id", "--verbatim"], Some(&patch))?;
    // An empty diff prints nothing: it is its own identity.
    let id = printed.split_whitespace().next().unwrap_or("empty");
    Ok(DiffId(id.to_owned()))
}

/// The lines of the head that name any of `items`, outside the files the diff changes.
pub fn callers_of(
    repo: &Path,
    head: &str,
    items: &[String],
    changed: &[String],
) -> Result<Vec<Caller>, ReadError> {
    let mut callers = Vec::new();
    for item in items {
        // Exit status 1 is "no match"; any other failure is the caller's to see.
        let Some(found) = git_or_none(repo, &["grep", "-n", "-w", "-F", "-e", item, head])? else {
            continue;
        };
        for line in found.lines() {
            let mut parts = line.splitn(4, ':');
            let (_, Some(path), Some(number), Some(text)) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let Ok(number) = number.parse() else { continue };
            if changed.iter().any(|file| file == path) {
                continue;
            }
            callers.push(Caller {
                path: path.to_owned(),
                line: number,
                text: text.trim().to_owned(),
            });
        }
    }
    Ok(callers)
}

#[cfg(test)]
mod tests;
