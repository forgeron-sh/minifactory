//! `minifactory merge`: a done mission's branch is merged into the base in a temporary
//! worktree, checked, and the base moved (DEC-0022, DEC-0023, DEC-0024).

use anyhow::Result;
use minifactory_model::{EntityKind, MissionId, MissionSnapshot, MissionState};
use minifactory_store::{Prepared, PreparedMerge, Store, StoreError};
use serde_json::{Value, json};

use crate::actor::{Actor, require_human};
use crate::checks::{self, FILE as CHECKS_FILE, Outcome, Verdict};
use crate::failure::Failure;
use crate::output::Output;
use crate::session::{Watch, ignored_signals};
use crate::shown;
use crate::worktree;

pub fn run(input: &str) -> Result<Output> {
    match try_said(input)? {
        Tried::Merged(output, _) => Ok(output),
        // The merge command opens no merge round: `run` does (DEC-0042).
        Tried::Conflicted(conflict) => Err(conflict.refusal.into()),
    }
}

/// A merge that conflicted: what the merge round's item says, and the refusal the merge
/// command gives when no round is opened.
#[derive(Debug)]
pub(crate) struct Conflict {
    /// The base branch.
    pub(crate) base: String,
    /// The commit of the base the merge was tried on.
    pub(crate) tip: String,
    pub(crate) paths: Vec<String>,
    refusal: Failure,
}

/// How a merge ended, when it was tried.
pub(crate) enum Tried {
    /// The merge ended: what it printed, and the lines `orchestrate` says for it (the first
    /// line of the text, and the push's). A merge that a check or an interrupt stopped is
    /// one that ended, with its failure in the output.
    Merged(Output, Vec<String>),
    /// The two sides changed the same lines.
    Conflicted(Conflict),
}

/// [`run`], and the lines `orchestrate` says for the merge, or the conflict.
pub(crate) fn try_said(input: &str) -> Result<Tried> {
    require_human(Actor::from_env()?, "merge")?;
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    // Before the first step, so no signal of the whole merge goes unseen (DEC-0026).
    let watch = Watch::start().map_err(|why| {
        Failure::new(
            format!("cannot merge {id}"),
            why,
            Some(
                "run minifactory where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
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
                "a mission is done after a valid verdict, or after minifactory mission resolve; then run minifactory run {id}"
            )),
        )
        .into());
    }
    let what = format!("cannot merge {id}");
    let prepared = match store.prepare_merge(id) {
        Ok(prepared) => prepared,
        Err(StoreError::MergeConflict {
            path,
            paths,
            base,
            tip,
        }) => {
            let err = StoreError::MergeConflict {
                path,
                paths: paths.clone(),
                base: base.clone(),
                tip,
            };
            let refusal = Failure::store_or(
                &what,
                &err,
                format!("resolve the conflict on minifactory/{id}, then run minifactory run {id}"),
            );
            return Ok(Tried::Conflicted(Conflict {
                base,
                tip: tip.to_string(),
                paths,
                refusal,
            }));
        }
        Err(err) => return Err(refused(&store, &what, id, &err).into()),
    };
    let merge = match prepared {
        Prepared::AlreadyMerged => {
            let output = already_merged(id);
            let said = said(&output);
            return Ok(Tried::Merged(output, said));
        }
        Prepared::Ready(merge) => merge,
    };
    let mut steps = Real {
        store: &store,
        merge: &merge,
        id,
        what: &what,
        watch: &watch,
    };
    Ok(match proceed(&mut steps)? {
        Course::Failed { outcomes, failed } => {
            let output = failing(id, &merge, &outcomes, &failed);
            let said = said(&output);
            Tried::Merged(output, said)
        }
        Course::Interrupted { outcomes, code } => {
            let output = interrupted(id, &merge, &outcomes, code);
            let said = said(&output);
            Tried::Merged(output, said)
        }
        Course::Moved {
            outcomes,
            then,
            pushes,
        } => {
            let output = merged(&store, id, &merge, &outcomes, then, &pushes);
            let mut said = said(&output);
            said.extend(pushes.lines.iter().cloned());
            Tried::Merged(output, said)
        }
    })
}

/// The failure of a merge that could not be prepared, other than a conflict.
fn refused(store: &Store, what: &str, id: MissionId, err: &StoreError) -> Failure {
    if matches!(err, StoreError::MergeOntoMissionBranch { .. }) {
        // A mission worktree is where the human is when the merge is refused: the fix is
        // the main worktree, where the base is checked out.
        let main = store.main_root().map_or_else(
            |_| "the main worktree".to_owned(),
            |path| path.display().to_string(),
        );
        Failure::store_or(what, err, format!("cd {main}, then minifactory run {id}"))
    } else {
        Failure::store(what, err)
    }
}

/// The first line of an output's text: all `orchestrate` says of it.
fn said(output: &Output) -> Vec<String> {
    output.text().lines().take(1).map(str::to_owned).collect()
}

/// The steps of a merge on the repository, watching the signals.
struct Real<'a> {
    store: &'a Store,
    merge: &'a PreparedMerge,
    id: MissionId,
    what: &'a str,
    watch: &'a Watch,
}

impl Steps for Real<'_> {
    fn interrupted(&mut self) -> Option<u8> {
        self.watch.pending().exit_code()
    }

    fn checks(&mut self) -> Result<Vec<Outcome>> {
        run_checks(self.merge, self.what, self.watch)
    }

    fn move_base(&mut self) -> Result<()> {
        let id = self.id;
        let fix = format!(
            "clean or commit the base worktree if it holds changes, then run minifactory run {id}"
        );
        self.store
            .move_base(self.merge)
            .map_err(|err| Failure::store_or(self.what, &err, fix))?;
        self.store
            .remove_merge_worktree(id)
            .map_err(|err| Failure::store(format!("{}: the base moved, but", self.what), &err))?;
        Ok(())
    }

    fn push(&mut self) -> Pushes {
        push_to_authority(self.store, self.merge, self.id)
    }
}

/// Pushes the mission's branch, then the base, to the authority when one is set
/// (DEC-0022). The base goes only when it is not the authority's default branch: that
/// one is the human's (DEC-0021), and so it is when the default cannot be read. Each
/// branch goes on its own, so a refusal of one stops neither the other nor the merge,
/// whose base has moved: it is a warning that names the push to do by hand.
fn push_to_authority(store: &Store, merge: &PreparedMerge, id: MissionId) -> Pushes {
    let mut pushes = Pushes::default();
    let Some(authority) = store.authority() else {
        return pushes;
    };
    let base = merge.base.as_str();
    let mission = format!("minifactory/{id}");
    let push = |pushes: &mut Pushes, branch: &str| match store.push_branch(&authority, branch) {
        Ok(()) => {
            pushes.lines.push(format!("pushed {branch} {authority}"));
            pushes.pushed.push(branch.to_owned());
        }
        Err(err) => pushes.warnings.push(format!(
            "{branch} not pushed to {authority}: {}; git push {authority} {branch}",
            cause(&err)
        )),
    };
    push(&mut pushes, &mission);
    match store.remote_default_branch(&authority) {
        Ok(Some(default)) if default == base => pushes.lines.push(format!(
            "unpushed {base} {authority} it is the default branch; git push {authority} {base} publishes it"
        )),
        Ok(None) => pushes.lines.push(format!(
            "unpushed {base} {authority} its default branch cannot be read; git push {authority} {base} publishes it"
        )),
        Ok(Some(_)) => push(&mut pushes, base),
        Err(err) => pushes.warnings.push(format!(
            "{base} not pushed to {authority}: {}; git push {authority} {base}",
            cause(&err)
        )),
    }
    pushes
}

/// What a store error says, on one line.
fn cause(err: &StoreError) -> String {
    err.to_string()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// How far a merge got, in the order of its steps (DEC-0026).
#[derive(Debug)]
pub(crate) enum Course {
    /// A check did not pass: the base is unchanged.
    Failed {
        outcomes: Vec<Outcome>,
        failed: Outcome,
    },
    /// An interrupt was seen before the base moved, or ended a check: the base is
    /// unchanged. The code is the interrupt's.
    Interrupted { outcomes: Vec<Outcome>, code: u8 },
    /// The base moved. An interrupt seen after the move is `then`.
    Moved {
        outcomes: Vec<Outcome>,
        then: Option<u8>,
        pushes: Pushes,
    },
}

/// What the push to the authority said after the base moved: the lines for stdout, a
/// warning for each branch the authority did not take, and the branches it took.
#[derive(Debug, Default)]
pub(crate) struct Pushes {
    pub(crate) lines: Vec<String>,
    pub(crate) warnings: Vec<String>,
    pub(crate) pushed: Vec<String>,
}

/// The steps of a merge that the order decides, apart from git.
pub(crate) trait Steps {
    /// The code of the interrupt caught so far, if any.
    fn interrupted(&mut self) -> Option<u8>;
    fn checks(&mut self) -> Result<Vec<Outcome>>;
    /// The move of the base and the removal of the temporary worktree: one step, which
    /// finishes once started.
    fn move_base(&mut self) -> Result<()>;
    /// The push of the mission's branch and of the base to the authority, when one is
    /// set. The base has moved, so it never fails the merge.
    fn push(&mut self) -> Pushes;
}

/// Runs the steps in order: no step starts once an interrupt is seen, and the move of the
/// base, once started, finishes.
pub(crate) fn proceed(steps: &mut impl Steps) -> Result<Course> {
    if let Some(code) = steps.interrupted() {
        return Ok(Course::Interrupted {
            outcomes: Vec::new(),
            code,
        });
    }
    let outcomes = steps.checks()?;
    if let Some(failed) = outcomes.iter().find(|outcome| !outcome.verdict.passed()) {
        let failed = failed.clone();
        return Ok(match failed.verdict {
            Verdict::Interrupted { code, .. } => Course::Interrupted { outcomes, code },
            Verdict::Passed
            | Verdict::Failed(_)
            | Verdict::TimedOut
            | Verdict::NotStarted(_)
            | Verdict::Lost(_) => Course::Failed { outcomes, failed },
        });
    }
    if let Some(code) = steps.interrupted() {
        return Ok(Course::Interrupted { outcomes, code });
    }
    steps.move_base()?;
    let then = steps.interrupted();
    // No step starts once an interrupt is seen: the human pushes by hand.
    let pushes = if then.is_none() {
        steps.push()
    } else {
        Pushes::default()
    };
    Ok(Course::Moved {
        outcomes,
        then,
        pushes,
    })
}

fn already_merged(id: MissionId) -> Output {
    already_merged_with(
        id,
        json!({ "mission": id.to_string(), "merged": false, "already_merged": true }),
    )
}

/// The `already-merged` output with the JSON of the command that says it.
pub(crate) fn already_merged_with(id: MissionId, value: serde_json::Value) -> Output {
    Output::new(vec![format!("already-merged {id}")], value).with_human(vec![
        crate::ui::ok(&format!("{id} already merged")),
        crate::ui::note("its branch is in the base, and nothing changed"),
    ])
}

/// The checks of the merged result, read from the temporary worktree and run there, up
/// to the first that does not pass.
fn run_checks(merge: &PreparedMerge, what: &str, watch: &Watch) -> Result<Vec<Outcome>> {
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
                "run minifactory where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
    Ok(checks::run_all(&merge.path, &checks, ignored, &|| {
        watch.pending().exit_code()
    })?)
}

fn how(verdict: &Verdict) -> String {
    match verdict {
        Verdict::Passed => "passed".to_owned(),
        Verdict::Failed(code) => format!("failed with code {code}"),
        Verdict::TimedOut => "timed out".to_owned(),
        Verdict::Interrupted { .. } => "interrupted".to_owned(),
        Verdict::NotStarted(cause) => format!(
            "not started: {}",
            cause.split_whitespace().collect::<Vec<_>>().join(" ")
        ),
        Verdict::Lost(cause) => format!(
            "lost: {}",
            cause.split_whitespace().collect::<Vec<_>>().join(" ")
        ),
    }
}

fn result_name(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Passed => "passed",
        Verdict::Failed(_) => "failed",
        Verdict::TimedOut => "timed out",
        Verdict::Interrupted { .. } => "interrupted",
        Verdict::NotStarted(_) => "not started",
        Verdict::Lost(_) => "lost",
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
    let code = outcome.verdict.code();
    if let (Some(code), Value::Object(map)) = (code, &mut entry) {
        map.insert("code".to_owned(), json!(code));
    }
    entry
}

/// The report of a merge stopped by a check: what ran, the failing check's log, and the
/// failure. The base is unchanged and the temporary worktree is kept.
fn failing(id: MissionId, merge: &PreparedMerge, outcomes: &[Outcome], failed: &Outcome) -> Output {
    let mut text: Vec<String> = Vec::new();
    let mut human: Vec<String> = Vec::new();
    for outcome in outcomes {
        let (plain, styled) = crate::checks::check_line(outcome);
        text.push(plain);
        human.push(styled);
    }
    let (plain, styled) = crate::checks::evidence(failed);
    text.extend(plain);
    human.extend(styled);
    let output = Output::new(
        text,
        json!({
            "mission": id.to_string(),
            "merged": false,
            "base": merge.base,
            "checks": outcomes.iter().map(entry).collect::<Vec<_>>(),
        }),
    )
    .with_human(human);
    let output = match &failed.verdict {
        Verdict::Interrupted { code, .. } => output.with_code(*code),
        Verdict::Passed
        | Verdict::Failed(_)
        | Verdict::TimedOut
        | Verdict::NotStarted(_)
        | Verdict::Lost(_) => output,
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
            "fix it on minifactory/{id}, then run minifactory run {id}; the merged result is kept in {}",
            merge.path.display()
        )),
    ))
}

/// The report of a merge an interrupt ended before the base moved: what ran, and how to
/// go on. The base is unchanged and the temporary worktree is kept.
fn interrupted(id: MissionId, merge: &PreparedMerge, outcomes: &[Outcome], code: u8) -> Output {
    let mut text: Vec<String> = Vec::new();
    let mut human: Vec<String> = Vec::new();
    for outcome in outcomes {
        let (plain, styled) = crate::checks::check_line(outcome);
        text.push(plain);
        human.push(styled);
    }
    if let Some(last) = outcomes
        .last()
        .filter(|last| matches!(last.verdict, Verdict::Interrupted { .. }))
    {
        let (plain, styled) = crate::checks::evidence(last);
        text.extend(plain);
        human.extend(styled);
    }
    let output = Output::new(
        text,
        json!({
            "mission": id.to_string(),
            "merged": false,
            "interrupted": true,
            "base": merge.base,
            "checks": outcomes.iter().map(entry).collect::<Vec<_>>(),
        }),
    )
    .with_human(human)
    .with_code(code);
    output.failed(Failure::new(
        format!("cannot merge {id}"),
        format!(
            "interrupted before the base moved; {} is unchanged",
            merge.base
        ),
        Some(format!(
            "minifactory run {id}; the merged result is kept in {}",
            merge.path.display()
        )),
    ))
}

fn merged(
    store: &Store,
    id: MissionId,
    merge: &PreparedMerge,
    outcomes: &[Outcome],
    then: Option<u8>,
    pushes: &Pushes,
) -> Output {
    let had_worktree = matches!(store.mission_worktree(id), Ok(Some(_)));
    // The rules of `minifactory worktree --remove`: refused while it holds uncommitted
    // work or unsaved drive files. The base has moved, so a refusal is a warning.
    let removal = worktree::run(&id.to_string(), true);
    // The move had started when the interrupt was seen, so it finished.
    let first = format!("merged {id} into {} at {}", merge.base, merge.commit);
    let mut text = vec![first];
    let mut human = vec![crate::ui::ok(&format!(
        "merged {id} into {}  {}",
        merge.base, merge.commit
    ))];
    if then.is_some() {
        text.push("interrupted".to_owned());
        human.push(crate::ui::warn("interrupted after the base moved"));
    }
    for push in &pushes.lines {
        text.push(push.clone());
        human.push(match push.split(' ').collect::<Vec<_>>().as_slice() {
            ["pushed", branch, authority] => {
                crate::ui::note(&format!("pushed {branch} to {authority}"))
            }
            ["unpushed", base, authority, reason @ ..] => crate::ui::note(&format!(
                "{base} not pushed to {authority}: {}",
                reason.join(" ")
            )),
            _ => crate::ui::note(push),
        });
    }
    for outcome in outcomes {
        let (plain, styled) = crate::checks::check_line(outcome);
        text.push(plain);
        human.push(styled);
    }
    let mut warning = None;
    let removed = match removal {
        Ok(_) if had_worktree => {
            text.push(format!("worktree {id} removed"));
            human.push(crate::ui::note(&format!("{id} worktree removed")));
            true
        }
        Ok(_) => {
            text.push(format!("worktree {id} none"));
            human.push(crate::ui::note(&format!("{id} had no worktree")));
            false
        }
        Err(err) => {
            text.push(format!("worktree {id} kept"));
            human.push(crate::ui::note(&format!("{id} worktree kept")));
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
            "pushed": pushes.pushed,
        }),
    )
    .with_human(human);
    if let Some(warning) = warning {
        output.warn(warning);
    }
    for warning in &pushes.warnings {
        output.warn(warning.clone());
    }
    if then.is_some() {
        output.insert("interrupted", json!(true));
        // Not a failure: the base moved. The exit code tells the interrupt.
        return output.with_code(1);
    }
    output
}

#[cfg(test)]
mod tests;
