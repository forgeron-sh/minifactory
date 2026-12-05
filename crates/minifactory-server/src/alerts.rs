//! The project's alert rules (DEC-0090), run by the server over the events it appends
//! (MIS-0259). The rules are the files of `<project>/rules/alerts/*.toml`, read again at
//! each evaluation so an edit takes effect without a restart. An evaluation reads the
//! warehouse through its own connection and writes its alerts through its own writer, so
//! it never holds the lock that appends take: ingestion does not wait for a slow rule.
//! Which alert is already fired is the state file of `minifactory_events::alert`, keyed by
//! rule and group, so the same cause writes one alert and not one per batch.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

use minifactory_events::alert::{Rule, evaluate};
use minifactory_events::write::Writer;
use minifactory_events::{Event, EventsError, Warehouse as Files};

use crate::error::ServerError;

/// Where a project's rules are, under its directory.
pub(crate) const RULES: &str = "rules/alerts";

/// The `source` of the events an evaluation writes.
const SOURCE: &str = "alerts://server";

const IDLE: u8 = 0;
const RUNNING: u8 = 1;
/// Running, and asked again since it started: it goes round once more.
const ASKED: u8 = 2;

/// What one evaluation did.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct AlertRun {
    /// How many rules ran.
    pub rules: usize,
    /// The alerts fired or resolved, as written.
    pub fired: Vec<Event>,
    /// One line for each rule file that did not parse; the other rules ran.
    pub unreadable: Vec<String>,
}

pub(crate) struct Alerts {
    dir: PathBuf,
    files: Files,
    /// One evaluation at a time: they share the state file. The writer is opened at the
    /// first alert, so a project without rules creates no file.
    writer: Mutex<Option<Writer>>,
    phase: AtomicU8,
    /// What was last said on stderr, so a rule that stays broken is said once.
    said: Mutex<Vec<String>>,
}

impl Alerts {
    pub(crate) fn new(project: &Path, files: Files) -> Self {
        Self {
            dir: project.join(RULES),
            files,
            writer: Mutex::new(None),
            phase: AtomicU8::new(IDLE),
            said: Mutex::new(Vec::new()),
        }
    }

    /// Reads the rules of the directory: those that parse, and a line for each that does
    /// not.
    fn read(&self) -> Result<(Vec<Rule>, Vec<String>), ServerError> {
        let entries = match std::fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Ok((Vec::new(), Vec::new()));
            }
            Err(err) => return Err(ServerError::io(&self.dir)(err)),
        };
        let mut paths = Vec::new();
        for entry in entries {
            let path = entry.map_err(ServerError::io(&self.dir))?.path();
            if path.is_file() && path.extension().is_some_and(|ext| ext == "toml") {
                paths.push(path);
            }
        }
        paths.sort();
        let (mut rules, mut unreadable) = (Vec::new(), Vec::new());
        for path in paths {
            let text = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(err) => {
                    unreadable.push(format!("{}: {err}", path.display()));
                    continue;
                }
            };
            match Rule::parse(&text, &path) {
                Ok(rule) => rules.push(rule),
                Err(err) => unreadable.push(err.to_string()),
            }
        }
        Ok((rules, unreadable))
    }

    pub(crate) fn run(&self, now_ms: i64) -> Result<AlertRun, ServerError> {
        let (rules, unreadable) = self.read()?;
        let mut guard = self
            .writer
            .lock()
            .map_err(|_| EventsError::Query("the alert writer is poisoned".to_owned()))?;
        let writer = match guard.as_mut() {
            Some(writer) => writer,
            None => guard.insert(Writer::for_process(&self.files, "alerts")?),
        };
        let fired = evaluate(&self.files, &rules, SOURCE, now_ms, writer)?;
        Ok(AlertRun {
            rules: rules.len(),
            fired,
            unreadable,
        })
    }

    fn say(&self, lines: Vec<String>) {
        let Ok(mut said) = self.said.lock() else {
            return;
        };
        if *said != lines {
            for line in &lines {
                eprintln!("alerts: {line}");
            }
            *said = lines;
        }
    }

    /// Evaluates on a thread of its own and returns at once. Asks that come while one
    /// runs are one more evaluation after it, not one each.
    pub(crate) fn run_later(self: &std::sync::Arc<Self>, now_ms: i64) {
        loop {
            match self
                .phase
                .compare_exchange(IDLE, RUNNING, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => break,
                Err(ASKED) => return,
                Err(RUNNING) => {
                    if self
                        .phase
                        .compare_exchange(RUNNING, ASKED, Ordering::AcqRel, Ordering::Acquire)
                        .is_ok()
                    {
                        return;
                    }
                }
                Err(_) => {}
            }
        }
        let alerts = std::sync::Arc::clone(self);
        let spawned = std::thread::Builder::new()
            .name("alerts".to_owned())
            .spawn(move || {
                let mut at = now_ms;
                loop {
                    // A panic in a rule must not leave the phase RUNNING, or no later
                    // batch would ever evaluate.
                    let done =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| alerts.run(at)));
                    match done {
                        Ok(Ok(run)) => alerts.say(run.unreadable),
                        Ok(Err(err)) => alerts.say(vec![err.to_string()]),
                        Err(_) => alerts.say(vec!["an evaluation panicked".to_owned()]),
                    }
                    if alerts
                        .phase
                        .compare_exchange(RUNNING, IDLE, Ordering::AcqRel, Ordering::Acquire)
                        .is_ok()
                    {
                        break;
                    }
                    alerts.phase.store(RUNNING, Ordering::Release);
                    // The extra pass is for batches that came meanwhile: its window ends now.
                    at = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .ok()
                        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
                        .unwrap_or(at);
                }
            });
        if let Err(err) = spawned {
            self.phase.store(IDLE, Ordering::Release);
            eprintln!("alerts: cannot start an evaluation: {err}");
        }
    }

    /// Waits until no evaluation runs, up to `limit`, and says whether none does.
    pub(crate) fn wait(&self, limit: Duration) -> bool {
        let start = Instant::now();
        while self.phase.load(Ordering::Acquire) != IDLE {
            if start.elapsed() >= limit {
                return false;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        true
    }
}
