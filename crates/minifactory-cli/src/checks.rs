//! The checks a repository names in `.minifactory/checks.toml` (DEC-0023): an ordered
//! list of programs that must all exit 0 before anything merges.

use std::io::{Read, Seek, SeekFrom};
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::failure::Failure;
use crate::output::Output;
use crate::session::{
    Ended, Ignored, SessionError, Watch, exit_code, ignored_signals, spawn_and_wait,
};

/// One check: a program and its arguments, run without a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// Also the name of its log, so it is restricted to what a file name can hold safely.
    name: String,
    command: Vec<String>,
    timeout_seconds: Option<NonZeroU64>,
}

const NAME_MAX: usize = 40;
const TIMEOUT_MAX: u64 = 86_400;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    check: Vec<Entry>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    command: Vec<String>,
    timeout_seconds: Option<i64>,
}

/// Whether `name` can be a file name under `.minifactory/checks/` and nothing else.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= NAME_MAX
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Reads the text of the file called `file`, or the one-line failure that names it. The
/// whole file is checked before any check is returned, so none runs from a file that is
/// refused.
pub fn parse(text: &str, file: &str) -> Result<Vec<Check>, Failure> {
    let refused = |why: String| {
        Failure::new(
            format!("cannot use the checks in {file}"),
            why,
            Some(FORMAT.to_owned()),
        )
    };
    let parsed: File = toml::from_str(text).map_err(|err| refused(err.message().to_owned()))?;
    if parsed.check.is_empty() {
        return Err(refused("it has no [[check]]".to_owned()));
    }
    let mut checks: Vec<Check> = Vec::new();
    for entry in parsed.check {
        let name = entry.name;
        if !valid_name(&name) {
            return Err(refused(format!(
                "the name {name:?} is not 1 to {NAME_MAX} characters from a-z, 0-9 and -, not starting with -"
            )));
        }
        if checks.iter().any(|check| check.name == name) {
            return Err(refused(format!("the name {name:?} is used twice")));
        }
        if entry.command.is_empty() {
            return Err(refused(format!("the command of {name:?} is empty")));
        }
        let timeout_seconds = match entry.timeout_seconds {
            None => None,
            Some(seconds) => Some(
                u64::try_from(seconds)
                    .ok()
                    .filter(|seconds| *seconds <= TIMEOUT_MAX)
                    .and_then(NonZeroU64::new)
                    .ok_or_else(|| {
                        refused(format!(
                            "timeout_seconds of {name:?} is {seconds}, not from 1 to {TIMEOUT_MAX}"
                        ))
                    })?,
            ),
        };
        checks.push(Check {
            name,
            command: entry.command,
            timeout_seconds,
        });
    }
    Ok(checks)
}

/// What a fix for a refused file points at.
const FORMAT: &str =
    "[[check]] with name, command (a program and its arguments) and optional timeout_seconds";

/// Where the checks are named, from the root of a worktree.
pub(crate) const FILE: &str = ".minifactory/checks.toml";

/// Where each check's output goes, from the root of a worktree.
const LOG_DIR: &str = ".minifactory/checks";

/// How many lines of a log that did not pass are shown.
const SHOWN_LINES: usize = 20;

/// How much of the end of a log is read to show those lines.
const TAIL_BYTES: u64 = 64 * 1024;

/// How one check ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Passed,
    /// It exited with this code, or 128 and its signal as a shell reports it.
    Failed(u8),
    /// Its time was up: it was stopped with its children.
    TimedOut,
    /// It ended after an interrupt, a termination or a hangup reached this process.
    /// `exited` is the check's own exit code, none when it was stopped before it started.
    /// `code` is the code the command ends with: the signal's, else 1.
    Interrupted {
        exited: Option<u8>,
        code: u8,
    },
    /// The program could not be spawned, with the cause.
    NotStarted(String),
    /// The program was spawned and its end is unknown, with the cause.
    Lost(String),
}

impl Verdict {
    pub const fn passed(&self) -> bool {
        match self {
            Self::Passed => true,
            Self::Failed(_)
            | Self::TimedOut
            | Self::Interrupted { .. }
            | Self::NotStarted(_)
            | Self::Lost(_) => false,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed(_) => "failed",
            Self::TimedOut => "timed out",
            Self::Interrupted { .. } => "interrupted",
            Self::NotStarted(_) => "not started",
            Self::Lost(_) => "lost",
        }
    }

    /// The code the check exited with, when it did.
    pub(crate) const fn code(&self) -> Option<u8> {
        match self {
            Self::Passed => Some(0),
            Self::Failed(code) => Some(*code),
            // The check's own code, not the command's.
            Self::Interrupted { exited, .. } => *exited,
            Self::TimedOut | Self::NotStarted(_) | Self::Lost(_) => None,
        }
    }
}

/// What running one check gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub(crate) name: String,
    pub(crate) verdict: Verdict,
    pub(crate) duration: Duration,
    pub(crate) log: PathBuf,
}

/// The instant `seconds` from now, or none for a check without a timeout. A time the
/// clock cannot hold is refused before the check starts.
fn deadline(seconds: Option<NonZeroU64>) -> Option<Option<Instant>> {
    match seconds {
        None => Some(None),
        Some(seconds) => Instant::now()
            .checked_add(Duration::from_secs(seconds.get()))
            .map(Some),
    }
}

/// Runs `checks` in order, each started in `root` with its output in
/// `root/.minifactory/checks/<name>.log`, until one does not pass: the outcomes are those
/// of the checks that ran, the last one being the one that did not pass, if any. The
/// orchestrator runs the checks of a merged result through this function. `stop` is asked
/// before each check starts: an interrupt's exit code ends the run with that check
/// `Interrupted` and not started, its log made and empty (DEC-0026).
pub fn run_all(
    root: &Path,
    checks: &[Check],
    ignored: Ignored,
    stop: &dyn Fn() -> Option<u8>,
) -> Result<Vec<Outcome>, Failure> {
    let what = "cannot run the checks";
    // The name is the name of a log: none is written for one that is not a file name.
    if let Some(check) = checks.iter().find(|check| !valid_name(&check.name)) {
        return Err(Failure::new(
            what,
            format!(
                "the name {:?} is not 1 to {NAME_MAX} characters from a-z, 0-9 and -, not starting with -",
                check.name
            ),
            Some(format!("rename it in {FILE}")),
        ));
    }
    let logs = root.join(LOG_DIR);
    std::fs::create_dir_all(&logs).map_err(|err| {
        Failure::new(
            what,
            format!("cannot create {}: {err}", logs.display()),
            None,
        )
    })?;
    let mut outcomes = Vec::new();
    for check in checks {
        let outcome = run_one(root, &logs, check, ignored, stop, what)?;
        let passed = outcome.verdict.passed();
        outcomes.push(outcome);
        if !passed {
            break;
        }
    }
    Ok(outcomes)
}

fn run_one(
    root: &Path,
    logs: &Path,
    check: &Check,
    ignored: Ignored,
    stop: &dyn Fn() -> Option<u8>,
    what: &str,
) -> Result<Outcome, Failure> {
    let log = logs.join(format!("{}.log", check.name));
    let io = |err: std::io::Error| {
        Failure::new(what, format!("cannot write {}: {err}", log.display()), None)
    };
    let out = std::fs::File::create(&log).map_err(io)?;
    let err = out.try_clone().map_err(io)?;
    let deadline = deadline(check.timeout_seconds).ok_or_else(|| {
        Failure::new(
            what,
            format!(
                "timeout_seconds of {:?} is past what this system's clock can hold",
                check.name
            ),
            Some(format!("give it a smaller number in {FILE}")),
        )
    })?;
    if let Some(code) = stop() {
        return Ok(Outcome {
            name: check.name.clone(),
            verdict: Verdict::Interrupted { exited: None, code },
            duration: Duration::ZERO,
            log,
        });
    }
    let verdict_of = |ended: Result<Ended, SessionError>| match ended {
        Ok(Ended::Exited(status)) if status.success() => Verdict::Passed,
        Ok(Ended::Exited(status)) => Verdict::Failed(exit_code(status)),
        Ok(Ended::TimedOut) => Verdict::TimedOut,
        // An interrupted check that still exited 0 is not a pass: nothing merges on it.
        // The code is the signal's when the caller holds a watch that tells which came.
        Ok(Ended::Interrupted(status)) => Verdict::Interrupted {
            exited: Some(exit_code(status)),
            code: match exit_code(status) {
                0 => stop().unwrap_or(1),
                code => code,
            },
        },
        Err(err @ SessionError::NotStarted(_)) => Verdict::NotStarted(err.to_string()),
        Err(err @ SessionError::NotWaited(_)) => Verdict::Lost(err.to_string()),
    };
    let start = Instant::now();
    let ended = match check.command.split_first() {
        Some((program, args)) => {
            let mut command = Command::new(program);
            command
                .args(args)
                .current_dir(root)
                // A check that reads the terminal would wait for ever.
                .stdin(Stdio::null())
                .stdout(out)
                .stderr(err);
            spawn_and_wait(command, deadline, ignored, &mut || {})
        }
        // `parse` refuses an empty command; one that got here could not be spawned.
        None => Err(SessionError::NotStarted(std::io::Error::other(
            "the command is empty",
        ))),
    };
    Ok(Outcome {
        name: check.name.clone(),
        verdict: verdict_of(ended),
        duration: start.elapsed(),
        log,
    })
}

/// The last `SHOWN_LINES` lines of the file at `path`, as far as it can be read.
pub(crate) fn tail(path: &Path) -> Vec<String> {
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

/// `minifactory checks`.
pub fn run() -> anyhow::Result<Output> {
    let what = "cannot run the checks";
    let store = crate::init::open()?;
    let root = store.workdir().ok_or_else(|| {
        Failure::new(
            what,
            "this is a bare repository, which has no worktree to run checks in",
            Some("run minifactory checks in a worktree".to_owned()),
        )
    })?;
    let path = root.join(FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Err(Failure::new(
                what,
                format!("{FILE} is missing, and the orchestrator merges nothing without it"),
                Some(format!("create it, then git add -f {FILE}")),
            )
            .into());
        }
        Err(err) => {
            return Err(
                Failure::new(what, format!("cannot read {}: {err}", path.display()), None).into(),
            );
        }
    };
    let checks = parse(&text, FILE)?;
    let ignored = ignored_signals().map_err(|why| {
        Failure::new(
            what,
            why,
            Some(
                "run minifactory checks where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
    let watch = Watch::start().map_err(|why| {
        Failure::new(
            what,
            why,
            Some(
                "run minifactory checks where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
    let outcomes = run_all(root, &checks, ignored, &|| watch.pending().exit_code())?;
    Ok(report(&outcomes, checks.len()))
}

/// The plain and the human line of one check's outcome: `check <name> <result> <seconds>s`,
/// then a detail when there is one (an exit code, a cause), which is free text and last.
pub(crate) fn check_line(outcome: &Outcome) -> (String, String) {
    let seconds = (outcome.duration.as_secs_f64() * 10.0).round() / 10.0;
    let (word, detail) = match &outcome.verdict {
        Verdict::Passed => ("passed", String::new()),
        Verdict::Failed(code) => ("failed", format!("code {code}")),
        Verdict::TimedOut => ("timed-out", String::new()),
        Verdict::Interrupted { .. } => ("interrupted", String::new()),
        Verdict::NotStarted(cause) => ("not-started", one_line(cause)),
        Verdict::Lost(cause) => ("lost", one_line(cause)),
    };
    let plain = format!(
        "check {} {word} {seconds:.1}s {detail}",
        crate::ui::token(&outcome.name)
    )
    .trim_end()
    .to_owned();
    let tail = if detail.is_empty() {
        String::new()
    } else {
        format!("  {detail}")
    };
    let human = if outcome.verdict.passed() {
        crate::ui::ok(&format!("{}  {seconds:.1}s", outcome.name))
    } else {
        crate::ui::fail(&format!(
            "{}  {}  {seconds:.1}s{tail}",
            outcome.name,
            word.replace('-', " ")
        ))
    };
    (plain, human)
}

/// The log of a check that did not pass: its last lines, then where the whole is.
pub(crate) fn evidence(outcome: &Outcome) -> (Vec<String>, Vec<String>) {
    let mut plain: Vec<String> = tail(&outcome.log)
        .into_iter()
        .map(|line| format!("output {line}"))
        .collect();
    let mut human: Vec<String> = tail(&outcome.log)
        .iter()
        .map(|line| crate::ui::note(line))
        .collect();
    plain.push(format!("log {}", outcome.log.display()));
    human.push(crate::ui::note(&format!("log {}", outcome.log.display())));
    (plain, human)
}

fn report(outcomes: &[Outcome], total: usize) -> Output {
    let passed = outcomes.len() == total && outcomes.iter().all(|o| o.verdict.passed());
    let mut text = Vec::new();
    let mut human = Vec::new();
    let mut entries = Vec::new();
    for outcome in outcomes {
        let seconds = (outcome.duration.as_secs_f64() * 10.0).round() / 10.0;
        let (plain_line, human_line) = check_line(outcome);
        text.push(plain_line);
        human.push(human_line);
        if !outcome.verdict.passed() {
            let (plain_tail, human_tail) = evidence(outcome);
            text.extend(plain_tail);
            human.extend(human_tail);
        }
        let mut entry = json!({
            "name": outcome.name,
            "result": outcome.verdict.name(),
            "seconds": seconds,
            "log": outcome.log.display().to_string(),
        });
        if let (Some(code), Value::Object(map)) = (outcome.verdict.code(), &mut entry) {
            map.insert("code".to_owned(), json!(code));
        }
        entries.push(entry);
    }
    let output =
        Output::new(text, json!({ "passed": passed, "checks": entries })).with_human(human);
    match outcomes.last().map(|o| &o.verdict) {
        _ if passed => output,
        Some(Verdict::Interrupted { code, .. }) => output.with_code(*code),
        Some(
            Verdict::Passed
            | Verdict::Failed(_)
            | Verdict::TimedOut
            | Verdict::NotStarted(_)
            | Verdict::Lost(_),
        )
        | None => output.with_code(1),
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests;
