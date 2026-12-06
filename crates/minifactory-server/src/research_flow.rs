//! Research staleness against the code (DEC-0071, DEC-0107): the model judges an entry
//! from a set of changed sources, and this builds that set from the code host's history
//! since the commit at which the entry was last checked.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use minifactory_model::research::{Changed, Periods, Research, Staleness};
use minifactory_model::{ResearchId, Timestamp};

use crate::code::CodeBackend;

/// How long an answer for one commit is reused. The base moves on, so an answer is not
/// kept for good.
const FRESH: Duration = Duration::from_secs(60);

/// The note that comes with a judgement made on age alone.
pub const CODE_UNREADABLE: &str = "the code could not be read, judged on age alone";

/// What one read says of an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub staleness: Staleness,
    /// Set when the code host could not be read, so a path that moved may be missed.
    pub note: Option<&'static str>,
}

pub struct ChangedSources {
    backend: Arc<dyn CodeBackend>,
    repository: String,
    cache: Mutex<HashMap<String, (Instant, Changed)>>,
}

impl ChangedSources {
    pub fn new(backend: Arc<dyn CodeBackend>, repository: impl Into<String>) -> Self {
        Self {
            backend,
            repository: repository.into(),
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// What changed since `commit`, or None when the host could not be read. One answer
    /// per commit is kept, and a failure is not.
    async fn since(&self, commit: &str) -> Option<Changed> {
        if let Ok(cache) = self.cache.lock()
            && let Some((at, changed)) = cache.get(commit)
            && at.elapsed() < FRESH
        {
            return Some(changed.clone());
        }
        let (backend, repository, since) = (
            Arc::clone(&self.backend),
            self.repository.clone(),
            commit.to_owned(),
        );
        let changed =
            tokio::task::spawn_blocking(move || backend.changed_paths(&repository, &since))
                .await
                .ok()?
                .ok()?;
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(commit.to_owned(), (Instant::now(), changed.clone()));
        }
        Some(changed)
    }

    /// Whether `research` can be trusted at `now`. An entry with no recorded commit has no
    /// history to read, and is judged on age without a note.
    pub async fn staleness(
        &self,
        research: &Research,
        now: Timestamp,
        periods: &Periods,
    ) -> Judged {
        let Some(commit) = research.commit.as_deref() else {
            return Judged {
                staleness: research.staleness(now, periods, &Changed::default()),
                note: None,
            };
        };
        match self.since(commit).await {
            Some(changed) => Judged {
                staleness: research.staleness(now, periods, &changed),
                note: None,
            },
            None => Judged {
                staleness: research.staleness(now, periods, &Changed::default()),
                note: Some(CODE_UNREADABLE),
            },
        }
    }

    /// The stale ones among `cited`, as `minifactory_model::research::stale_among` but with
    /// each entry's own changed set.
    pub async fn stale_among<'a>(
        &self,
        cited: impl IntoIterator<Item = &'a Research>,
        now: Timestamp,
        periods: &Periods,
    ) -> Vec<ResearchId> {
        let mut stale = Vec::new();
        for research in cited {
            if self
                .staleness(research, now, periods)
                .await
                .staleness
                .is_stale()
            {
                stale.push(research.id);
            }
        }
        stale
    }
}
