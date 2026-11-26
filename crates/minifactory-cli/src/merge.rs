//! `minifactory merge`: a done mission's branch is merged into the base in a temporary
//! worktree, checked, and the base moved (DEC-0022, DEC-0023, DEC-0024).

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use anyhow::Result;
use minifactory_model::{EntityKind, MissionId, MissionSnapshot, MissionState};
use minifactory_store::{Prepared, PreparedMerge, Store, StoreError};
use serde_json::{Value, json};

use crate::actor::{Actor, require_human};
use crate::checks::{self, Outcome, Verdict};
use crate::failure::Failure;
use crate::output::Output;
use crate::session::ignored_signals;
use crate::shown;
use crate::worktree;

/// Where the checks are named, from the root of a worktree (`checks.rs` keeps its own
/// copy private).
const CHECKS_FILE: &str = ".minifactory/checks.toml";

/// How many lines of a log that did not pass are shown.
const SHOWN_LINES: usize = 20;

/// How much of the end of a log is read to show those lines.
const TAIL_BYTES: u64 = 64 * 1024;

pub fn run(input: &str) -> Result<Output> {
    require_human(Actor::from_env()?, "merge")?;
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    let store = crate::init::open()?;
    let snapshot = shown::read::<MissionSnapshot>(&store, id)?;
    if snapshot.state != MissionState::Done {
        return Err(Failure::new(
            format!("cannot merge {id}"),
            format!(
                "it is {}, and only a done mission merges",
                snapshot.state.as_str()
            ),
            Some(format!(
                "a mission is done after a valid verdict, or after minifactory mission resolve; then run minifactory merge {id}"
            )),
        )
        .into());
    }
    let what = format!("cannot merge {id}");
    let prepared = store.prepare_merge(id).map_err(|err| {
        if matches!(err, StoreError::MergeConflict { .. }) {
            Failure::store_or(
                &what,
                &err,
                format!(
                    "resolve the conflict on minifactory/{id}, then run minifactory merge {id} again"
                ),
            )
        } else {
            Failure::store(&what, &err)
        }
    })?;
    let merge = match prepared {
        Prepared::AlreadyMerged => return Ok(already_merged(id)),
        Prepared::Ready(merge) => merge,
    };
    let outcomes = run_checks(&merge, &what)?;
    if let Some(failed) = outcomes.iter().find(|outcome| !outcome.verdict.passed()) {
        return Ok(failing(id, &merge, &outcomes, failed));
    }
    let fix = format!(
        "clean or commit the base worktree if it holds changes, then run minifactory merge {id} again"
    );
    store
        .move_base(&merge)
        .map_err(|err| Failure::store_or(&what, &err, fix))?;
    store
        .remove_merge_worktree(id)
        .map_err(|err| Failure::store(format!("{what}: the base moved, but"), &err))?;
    Ok(merged(&store, id, &merge, &outcomes))
}

fn already_merged(id: MissionId) -> Output {
    Output::new(
        vec![format!(
            "{id} is already merged: its branch is in the base, and nothing changed"
        )],
        json!({ "mission": id.to_string(), "merged": false, "already_merged": true }),
    )
}

/// The checks of the merged result, read from the temporary worktree and run there, up
/// to the first that does not pass.
fn run_checks(merge: &PreparedMerge, what: &str) -> Result<Vec<Outcome>> {
    let path = merge.path.join(CHECKS_FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Err(Failure::new(
                what,
                format!(
                    "{CHECKS_FILE} is missing from the merged result, and the orchestrator merges nothing without it"
                ),
                Some(format!("create it, then git add -f {CHECKS_FILE}")),
            )
            .into());
        }
        Err(err) => {
            return Err(
                Failure::new(what, format!("cannot read {}: {err}", path.display()), None).into(),
            );
        }
    };
    let checks = checks::parse(&text, CHECKS_FILE)?;
    let ignored = ignored_signals().map_err(|why| {
        Failure::new(
            what,
            why,
            Some(
                "run minifactory merge where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
    Ok(checks::run_all(&merge.path, &checks, ignored)?)
}

fn how(verdict: &Verdict) -> String {
    match verdict {
        Verdict::Passed => "passed".to_owned(),
        Verdict::Failed(code) => format!("failed with code {code}"),
        Verdict::TimedOut => "timed out".to_owned(),
        Verdict::Interrupted(_) => "interrupted".to_owned(),
        Verdict::NotStarted(cause) => format!(
            "not started: {}",
            cause.split_whitespace().collect::<Vec<_>>().join(" ")
        ),
    }
}

fn result_name(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Passed => "passed",
        Verdict::Failed(_) => "failed",
        Verdict::TimedOut => "timed out",
        Verdict::Interrupted(_) => "interrupted",
        Verdict::NotStarted(_) => "not started",
    }
}

fn seconds(outcome: &Outcome) -> f64 {
    (outcome.duration.as_secs_f64() * 10.0).round() / 10.0
}

fn entry(outcome: &Outcome) -> Value {
    let mut entry = json!({
        "name": outcome.name,
        "result": result_name(&outcome.verdict),
        "seconds": seconds(outcome),
        "log": outcome.log.display().to_string(),
    });
    let code = match &outcome.verdict {
        Verdict::Passed => Some(0),
        Verdict::Failed(code) | Verdict::Interrupted(code) => Some(*code),
        Verdict::TimedOut | Verdict::NotStarted(_) => None,
    };
    if let (Some(code), Value::Object(map)) = (code, &mut entry) {
        map.insert("code".to_owned(), json!(code));
    }
    entry
}

fn line(outcome: &Outcome) -> String {
    format!(
        "{} {} ({:.1}s)",
        outcome.name,
        how(&outcome.verdict),
        seconds(outcome)
    )
}

/// The report of a merge stopped by a check: what ran, the failing check's log, and the
/// failure. The base is unchanged and the temporary worktree is kept.
fn failing(id: MissionId, merge: &PreparedMerge, outcomes: &[Outcome], failed: &Outcome) -> Output {
    let mut text: Vec<String> = outcomes.iter().map(line).collect();
    text.extend(tail(&failed.log));
    text.push(format!("log: {}", failed.log.display()));
    let output = Output::new(
        text,
        json!({
            "mission": id.to_string(),
            "merged": false,
            "base": merge.base,
            "checks": outcomes.iter().map(entry).collect::<Vec<_>>(),
        }),
    );
    let output = match &failed.verdict {
        Verdict::Interrupted(code) => output.with_code(*code),
        Verdict::Passed | Verdict::Failed(_) | Verdict::TimedOut | Verdict::NotStarted(_) => output,
    };
    output.failed(Failure::new(
        format!("cannot merge {id}"),
        format!(
            "the check {} {}; {} is unchanged, and its log is {}",
            failed.name,
            how(&failed.verdict),
            merge.base,
            failed.log.display()
        ),
        Some(format!(
            "fix it on minifactory/{id}, then run minifactory merge {id} again; the merged result is kept in {}",
            merge.path.display()
        )),
    ))
}

fn merged(store: &Store, id: MissionId, merge: &PreparedMerge, outcomes: &[Outcome]) -> Output {
    let had_worktree = matches!(store.mission_worktree(id), Ok(Some(_)));
    // The rules of `minifactory worktree --remove`: refused while it holds uncommitted
    // work or unsaved drive files. The base has moved, so a refusal is a warning.
    let removal = worktree::run(&id.to_string(), true);
    let mut text = vec![format!(
        "merged {id} into {} at {}",
        merge.base, merge.commit
    )];
    text.extend(outcomes.iter().map(line));
    let mut warning = None;
    let removed = match removal {
        Ok(_) if had_worktree => {
            text.push(format!("{id} worktree removed"));
            true
        }
        Ok(_) => {
            text.push(format!("{id} had no worktree"));
            false
        }
        Err(err) => {
            text.push(format!("{id} worktree kept"));
            warning = Some(format!("{id} worktree kept: {err}"));
            false
        }
    };
    let mut output = Output::new(
        text,
        json!({
            "mission": id.to_string(),
            "merged": true,
            "base": merge.base,
            "commit": merge.commit.to_string(),
            "tip": merge.tip.to_string(),
            "checks": outcomes.iter().map(entry).collect::<Vec<_>>(),
            "worktree_removed": removed,
        }),
    );
    if let Some(warning) = warning {
        output.warn(warning);
    }
    output
}

/// The last `SHOWN_LINES` lines of the file at `path`, as far as it can be read.
fn tail(path: &Path) -> Vec<String> {
    let read = || -> std::io::Result<Vec<u8>> {
        let mut file = std::fs::File::open(path)?;
        let len = file.metadata()?.len();
        let from = len.saturating_sub(TAIL_BYTES);
        file.seek(SeekFrom::Start(from))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        if from > 0 {
            // The first line may be cut in two.
            let cut = bytes
                .iter()
                .position(|b| *b == b'\n')
                .map_or(0, |at| at + 1);
            bytes.drain(..cut);
        }
        Ok(bytes)
    };
    let text = read().map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    let text = text.unwrap_or_else(|err| format!("(cannot read the log: {err})"));
    let lines: Vec<&str> = text.lines().collect();
    let skip = lines.len().saturating_sub(SHOWN_LINES);
    lines
        .iter()
        .skip(skip)
        .map(|line| (*line).to_owned())
        .collect()
}

#[cfg(test)]
mod tests;
