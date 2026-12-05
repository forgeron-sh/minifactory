//! The checkpoints of the inspection (DEC-0091), files of `rules/inspection/*.toml` that
//! `rules check` reads so a bad one is found before an inspection needs it.

use std::path::Path;

use minifactory_model::friction::Checkpoint;
use serde_json::{Value, json};

use crate::failure::Failure;

/// Where checkpoints are declared, from the root of a worktree.
const DIR: &str = "rules/inspection";

/// A line and a JSON value per checkpoint file of `root`; nothing when the directory is
/// absent. The first bad file refuses the whole check, naming the file.
pub(crate) fn check(root: &Path, views: &[String]) -> Result<Vec<(String, Value)>, Failure> {
    let dir = root.join(DIR);
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(unreadable(&dir, &err)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(|err| unreadable(&dir, &err))?.path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            files.push(path);
        }
    }
    files.sort();
    let mut found = Vec::new();
    for path in files {
        let shown = format!(
            "{DIR}/{}",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        let text = std::fs::read_to_string(&path).map_err(|err| unreadable(&path, &err))?;
        let refused = |cause: &dyn std::fmt::Display| {
            Failure::new(
                format!("cannot use the checkpoint {shown}"),
                cause,
                Some(
                    "name, view, recommendation and [thresholds] green and orange, with a view `events query` knows".to_owned(),
                ),
            )
        };
        let checkpoint = Checkpoint::parse(&text).map_err(|err| refused(&err))?;
        checkpoint.check_view(views).map_err(|err| refused(&err))?;
        found.push((
            format!("checkpoint {} view {} ok", checkpoint.name, checkpoint.view),
            json!({ "file": shown, "name": checkpoint.name, "view": checkpoint.view }),
        ));
    }
    Ok(found)
}

fn unreadable(path: &Path, err: &std::io::Error) -> Failure {
    Failure::new(
        "cannot read the checkpoints",
        format!("{}: {err}", path.display()),
        None,
    )
}
