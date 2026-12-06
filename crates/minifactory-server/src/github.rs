//! GitHub behind [`CodeBackend`], as an App (DEC-0102, DEC-0107): a JWT signed with the
//! App's key buys an installation token, which signs every call. The server merges
//! without a human's login. Nothing here leaks past this module: callers see changes
//! and checks.

use std::io::Read;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use minifactory_model::{
    ChangeId, ChangeRuns, ChangeText, CheckJob, CheckRun, Checks, ChecksOutcome, FailedJob, Head,
    Mergeability, RunState,
};
use ring::rand::SystemRandom;
use ring::signature::{RSA_PKCS1_SHA256, RsaKeyPair};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::code::{CodeBackend, CodeError, OpenChange, WorkflowText};
use crate::config::GithubApp;
use minifactory_model::research::Changed;

const HOST: &str = "GitHub";
const REQUEST: Duration = Duration::from_secs(30);
/// How much of a failed job's log a fix round gets: its end holds the error.
const LOG_TAIL_BYTES: usize = 4000;
/// A token is renewed this long before GitHub says it ends.
const TOKEN_MARGIN: u64 = 120;

pub struct GitHub {
    app_id: u64,
    installation_id: u64,
    key: RsaKeyPair,
    api: String,
    agent: ureq::Agent,
    token: Mutex<Option<(String, u64)>>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

fn credentials(cause: impl Into<String>) -> CodeError {
    CodeError::Credentials {
        host: HOST,
        cause: cause.into(),
    }
}

fn unreachable(cause: impl ToString) -> CodeError {
    CodeError::Unreachable {
        host: HOST,
        cause: cause.to_string(),
    }
}

/// The DER inside a PEM of one block, from a PKCS#1 (`RSA PRIVATE KEY`) or PKCS#8 key.
fn pem_der(pem: &str) -> Result<(Vec<u8>, bool), CodeError> {
    let pkcs8 = pem.contains("BEGIN PRIVATE KEY");
    let body: String = pem
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .flat_map(|line| line.split_whitespace())
        .collect();
    if body.is_empty() {
        return Err(credentials("the private key file holds no PEM block"));
    }
    STANDARD
        .decode(body)
        .map(|der| (der, pkcs8))
        .map_err(|err| credentials(format!("the private key is not valid PEM: {err}")))
}

impl GitHub {
    pub fn new(config: &GithubApp) -> Result<Self, CodeError> {
        let pem = std::fs::read_to_string(&config.private_key).map_err(|err| {
            credentials(format!(
                "cannot read {}: {err}",
                config.private_key.display()
            ))
        })?;
        Self::from_pem(
            config.app_id,
            config.installation_id,
            &pem,
            config.api.clone(),
        )
    }

    pub fn from_pem(
        app_id: u64,
        installation_id: u64,
        pem: &str,
        api: String,
    ) -> Result<Self, CodeError> {
        crate::http::install_ring();
        let (der, pkcs8) = pem_der(pem)?;
        let key = if pkcs8 {
            RsaKeyPair::from_pkcs8(&der)
        } else {
            RsaKeyPair::from_der(&der)
        }
        .map_err(|err| credentials(format!("the private key is not an RSA key: {err}")))?;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            // A refusal is an answer to read, not an error of the transport.
            .http_status_as_error(false)
            .timeout_global(Some(REQUEST))
            .build()
            .into();
        Ok(Self {
            app_id,
            installation_id,
            key,
            api: api.trim_end_matches('/').to_owned(),
            agent,
            token: Mutex::new(None),
        })
    }

    /// The App's JWT: valid for ten minutes at most, backdated against clock drift.
    fn jwt(&self) -> Result<String, CodeError> {
        let issued = now().saturating_sub(60);
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"RS256","typ":"JWT"}"#);
        let claims = URL_SAFE_NO_PAD.encode(
            json!({"iat": issued, "exp": issued + 600, "iss": self.app_id.to_string()}).to_string(),
        );
        let signing = format!("{header}.{claims}");
        let mut signature = vec![0; self.key.public().modulus_len()];
        self.key
            .sign(
                &RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                signing.as_bytes(),
                &mut signature,
            )
            .map_err(|err| credentials(format!("cannot sign with the private key: {err}")))?;
        Ok(format!("{signing}.{}", URL_SAFE_NO_PAD.encode(signature)))
    }

    fn installation_token(&self) -> Result<String, CodeError> {
        let mut cached = self
            .token
            .lock()
            .map_err(|_| credentials("the token cache is poisoned"))?;
        if let Some((token, ends)) = cached.as_ref()
            && *ends > now() + TOKEN_MARGIN
        {
            return Ok(token.clone());
        }
        #[derive(Deserialize)]
        struct Minted {
            token: String,
            expires_at: String,
        }
        let path = format!("/app/installations/{}/access_tokens", self.installation_id);
        let minted: Minted = self.send(
            "POST",
            &path,
            &self.jwt()?,
            Some(&json!({})),
            "an installation token",
        )?;
        let ends = parse_time(&minted.expires_at).unwrap_or_else(|| now() + 600);
        *cached = Some((minted.token.clone(), ends));
        Ok(minted.token)
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        bearer: &str,
        body: Option<&Value>,
    ) -> Result<(u16, Vec<u8>), CodeError> {
        let url = format!("{}{path}", self.api);
        let builder = ureq::http::Request::builder()
            .method(method)
            .uri(&url)
            .header("Authorization", format!("Bearer {bearer}"))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("User-Agent", "minifactory-server");
        let mut response = match body {
            Some(body) => {
                let request = builder
                    .header("Content-Type", "application/json")
                    .body(body.to_string())
                    .map_err(unreachable)?;
                self.agent.run(request)
            }
            None => {
                let request = builder.body(()).map_err(unreachable)?;
                self.agent.run(request)
            }
        }
        .map_err(unreachable)?;
        let status = response.status().as_u16();
        let mut bytes = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(8 * 1024 * 1024)
            .read_to_end(&mut bytes)
            .map_err(unreachable)?;
        Ok((status, bytes))
    }

    /// One call as the installation, answered as `T`.
    fn call<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        what: &str,
    ) -> Result<T, CodeError> {
        let token = self.installation_token()?;
        self.send(method, path, &token, body, what)
    }

    fn send<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        path: &str,
        bearer: &str,
        body: Option<&Value>,
        what: &str,
    ) -> Result<T, CodeError> {
        let (status, bytes) = self.request(method, path, bearer, body)?;
        self.read(status, &bytes, what)
            .and_then(|()| serde_json::from_slice(&bytes).map_err(unreachable))
    }

    /// A call whose answer is not read.
    fn call_unit(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        what: &str,
    ) -> Result<(), CodeError> {
        let token = self.installation_token()?;
        let (status, bytes) = self.request(method, path, &token, body)?;
        self.read(status, &bytes, what)
    }

    fn read(&self, status: u16, bytes: &[u8], what: &str) -> Result<(), CodeError> {
        if (200..300).contains(&status) {
            return Ok(());
        }
        let message = serde_json::from_slice::<Value>(bytes)
            .ok()
            .and_then(|value| {
                value
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| String::from_utf8_lossy(bytes).chars().take(200).collect());
        Err(CodeError::Refused {
            host: HOST,
            what: what.to_owned(),
            status,
            message,
        })
    }

    fn number(change: &ChangeId) -> &str {
        change.as_str()
    }

    fn pull(&self, repository: &str, change: &ChangeId) -> Result<Pull, CodeError> {
        self.call(
            "GET",
            &format!("/repos/{repository}/pulls/{}", Self::number(change)),
            None,
            "a change",
        )
    }

    /// The end of a job's log, which holds its error.
    fn log_tail(&self, repository: &str, job: u64) -> String {
        let token = match self.installation_token() {
            Ok(token) => token,
            Err(err) => return format!("(log unavailable: {err})"),
        };
        match self.request(
            "GET",
            &format!("/repos/{repository}/actions/jobs/{job}/logs"),
            &token,
            None,
        ) {
            Ok((status, bytes)) if (200..300).contains(&status) => {
                let text = String::from_utf8_lossy(&bytes);
                let start = text.len().saturating_sub(LOG_TAIL_BYTES);
                let start = (start..=text.len())
                    .find(|at| text.is_char_boundary(*at))
                    .unwrap_or(text.len());
                text.get(start..).unwrap_or_default().to_owned()
            }
            Ok((status, _)) => format!("(log unavailable: {HOST} answered {status})"),
            Err(err) => format!("(log unavailable: {err})"),
        }
    }
}

/// Seconds since the epoch of an RFC 3339 UTC time like `2026-12-05T10:00:00Z`.
fn parse_time(text: &str) -> Option<u64> {
    let (date, time) = text.trim_end_matches('Z').split_once('T')?;
    let mut d = date.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (d.next()??, d.next()??, d.next()??);
    let mut t = time.split(':').map(|part| part.parse::<i64>().ok());
    let (hour, minute, second) = (t.next()??, t.next()??, t.next()??);
    // Days since 1970-01-01 of a civil date.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400 + hour * 3600 + minute * 60 + second).ok()
}

#[derive(Deserialize)]
struct Pull {
    number: u64,
    head: PullHead,
    mergeable: Option<bool>,
}

#[derive(Deserialize)]
struct PullHead {
    sha: String,
}

#[derive(Deserialize)]
struct Runs {
    check_runs: Vec<Run>,
}

/// Pages of 100 check runs read for one head.
const MAX_PAGES: u32 = 10;

#[derive(Deserialize)]
struct Run {
    id: u64,
    name: String,
    status: String,
    conclusion: Option<String>,
    #[serde(default)]
    details_url: Option<String>,
}

/// The number of the workflow run a job belongs to, which its page names; a job without
/// one is its own run.
fn run_number(run: &Run) -> u64 {
    run.details_url
        .as_deref()
        .and_then(|url| url.split("/runs/").nth(1))
        .and_then(|rest| rest.split('/').next())
        .and_then(|number| number.parse().ok())
        .unwrap_or(run.id)
}

fn job_state(run: &Run) -> RunState {
    if run.status != "completed" {
        return RunState::Pending;
    }
    match run.conclusion.as_deref() {
        Some("success" | "neutral" | "skipped") => RunState::Passed,
        Some(_) | None => RunState::Failed,
    }
}

#[derive(Deserialize)]
struct RunJobs {
    jobs: Vec<RunJob>,
}

#[derive(Deserialize)]
struct RunJob {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
struct RunFile {
    path: String,
    head_sha: String,
}

#[derive(Deserialize)]
struct Contents {
    content: String,
}

fn change_id(number: u64) -> Result<ChangeId, CodeError> {
    ChangeId::new(number.to_string()).map_err(unreachable)
}

impl CodeBackend for GitHub {
    fn open_change(&self, open: &OpenChange<'_>) -> Result<ChangeId, CodeError> {
        let owner = open.repository.split('/').next().unwrap_or_default();
        let existing: Vec<Pull> = self.call(
            "GET",
            &format!(
                "/repos/{}/pulls?state=open&head={owner}:{}",
                open.repository, open.branch
            ),
            None,
            "the open changes of a branch",
        )?;
        if let Some(found) = existing.first() {
            return change_id(found.number);
        }
        let base = self.base(open.repository)?;
        let created: Pull = self.call(
            "POST",
            &format!("/repos/{}/pulls", open.repository),
            Some(&json!({
                "title": open.text.title,
                "body": open.text.body,
                "head": open.branch,
                "base": base,
            })),
            "a new change",
        )?;
        change_id(created.number)
    }

    fn update_change(
        &self,
        repository: &str,
        change: &ChangeId,
        text: &ChangeText,
    ) -> Result<(), CodeError> {
        self.call_unit(
            "PATCH",
            &format!("/repos/{repository}/pulls/{}", Self::number(change)),
            Some(&json!({"title": text.title, "body": text.body})),
            "a change's text",
        )
    }

    fn label_change(
        &self,
        repository: &str,
        change: &ChangeId,
        label: &str,
    ) -> Result<(), CodeError> {
        self.call_unit(
            "POST",
            &format!("/repos/{repository}/issues/{}/labels", Self::number(change)),
            Some(&json!({"labels": [label]})),
            "a label",
        )
    }

    fn checks(&self, repository: &str, change: &ChangeId) -> Result<Checks, CodeError> {
        let pull = self.pull(repository, change)?;
        let runs: Runs = self.call(
            "GET",
            &format!(
                "/repos/{repository}/commits/{}/check-runs?per_page=100",
                pull.head.sha
            ),
            None,
            "the checks of a head",
        )?;
        let failed_run = |run: &&Run| {
            run.status == "completed"
                && matches!(
                    run.conclusion.as_deref(),
                    Some(
                        "failure"
                            | "timed_out"
                            | "cancelled"
                            | "action_required"
                            | "startup_failure"
                    )
                )
        };
        let failed: Vec<FailedJob> = runs
            .check_runs
            .iter()
            .filter(failed_run)
            .map(|run| FailedJob {
                name: run.name.clone(),
                log_tail: self.log_tail(repository, run.id),
            })
            .collect();
        let pending = runs.check_runs.iter().any(|run| run.status != "completed");
        let outcome = if !failed.is_empty() {
            ChecksOutcome::Failed(failed)
        } else if pending || runs.check_runs.is_empty() {
            ChecksOutcome::Pending
        } else {
            ChecksOutcome::Passed
        };
        Ok(Checks {
            head: Head(pull.head.sha),
            outcome,
        })
    }

    fn runs(&self, repository: &str, change: &ChangeId) -> Result<ChangeRuns, CodeError> {
        let pull = self.pull(repository, change)?;
        // A failed job on a later page must not be missed, or a failing change would pass.
        let mut listed = Runs {
            check_runs: Vec::new(),
        };
        for page in 1..=MAX_PAGES {
            let batch: Runs = self.call(
                "GET",
                &format!(
                    "/repos/{repository}/commits/{}/check-runs?per_page=100&page={page}",
                    pull.head.sha
                ),
                None,
                "the runs of a head",
            )?;
            let full = batch.check_runs.len() >= 100;
            listed.check_runs.extend(batch.check_runs);
            if !full {
                break;
            }
        }
        let head = Head(pull.head.sha);
        let mut runs: Vec<CheckRun> = Vec::new();
        for job in &listed.check_runs {
            let number = run_number(job);
            let entry = CheckJob {
                name: job.name.clone(),
                state: job_state(job),
            };
            match runs.iter_mut().find(|run| run.run == number) {
                Some(run) => run.jobs.push(entry),
                None => runs.push(CheckRun {
                    run: number,
                    head: head.clone(),
                    jobs: vec![entry],
                }),
            }
        }
        Ok(ChangeRuns { head, runs })
    }

    fn job_log(&self, repository: &str, run: u64, job: &str) -> Result<String, CodeError> {
        let jobs: RunJobs = self.call(
            "GET",
            &format!("/repos/{repository}/actions/runs/{run}/jobs?per_page=100"),
            None,
            "the jobs of a run",
        )?;
        let Some(found) = jobs.jobs.iter().find(|candidate| candidate.name == job) else {
            return Err(CodeError::Refused {
                host: HOST,
                what: "the log of a job".to_owned(),
                status: 404,
                message: format!("run {run} has no job called {job}"),
            });
        };
        let token = self.installation_token()?;
        let (status, bytes) = self.request(
            "GET",
            &format!("/repos/{repository}/actions/jobs/{}/logs", found.id),
            &token,
            None,
        )?;
        self.read(status, &bytes, "the log of a job")?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn workflow(&self, repository: &str, run: u64) -> Result<WorkflowText, CodeError> {
        let found: RunFile = self.call(
            "GET",
            &format!("/repos/{repository}/actions/runs/{run}"),
            None,
            "a run",
        )?;
        // A run's path may carry the ref it ran on after an `@`.
        let path = found.path.split('@').next().unwrap_or_default().to_owned();
        let content: Contents = self.call(
            "GET",
            &format!("/repos/{repository}/contents/{path}?ref={}", found.head_sha),
            None,
            "the workflow of a run",
        )?;
        let packed: String = content
            .content
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let bytes = STANDARD.decode(packed).map_err(unreachable)?;
        Ok(WorkflowText {
            path,
            text: String::from_utf8_lossy(&bytes).into_owned(),
        })
    }

    fn rerun_failed(&self, repository: &str, run: u64) -> Result<(), CodeError> {
        self.call_unit(
            "POST",
            &format!("/repos/{repository}/actions/runs/{run}/rerun-failed-jobs"),
            None,
            "the rerun of a run",
        )
    }

    fn merge(&self, repository: &str, change: &ChangeId, head: &Head) -> Result<(), CodeError> {
        self.call_unit(
            "PUT",
            &format!("/repos/{repository}/pulls/{}/merge", Self::number(change)),
            Some(&json!({"merge_method": "squash", "sha": head.0})),
            "a squash merge",
        )
    }

    fn mergeability(&self, repository: &str, change: &ChangeId) -> Result<Mergeability, CodeError> {
        Ok(match self.pull(repository, change)?.mergeable {
            Some(true) => Mergeability::Clean,
            Some(false) => Mergeability::Conflicting,
            None => Mergeability::Unknown,
        })
    }

    fn close_issue(&self, repository: &str, number: u64) -> Result<(), CodeError> {
        self.call_unit(
            "PATCH",
            &format!("/repos/{repository}/issues/{number}"),
            Some(&json!({"state": "closed", "state_reason": "completed"})),
            "an issue",
        )
    }

    fn base(&self, repository: &str) -> Result<String, CodeError> {
        #[derive(Deserialize)]
        struct Repo {
            default_branch: String,
        }
        let repo: Repo = self.call("GET", &format!("/repos/{repository}"), None, "a repository")?;
        Ok(repo.default_branch)
    }

    fn changed_paths(&self, repository: &str, since: &str) -> Result<Changed, CodeError> {
        #[derive(Deserialize)]
        struct Compare {
            #[serde(default)]
            files: Vec<File>,
        }
        #[derive(Deserialize)]
        struct File {
            filename: String,
            previous_filename: Option<String>,
        }
        if since.is_empty()
            || !since
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err(CodeError::Refused {
                host: "github",
                what: "a comparison".to_owned(),
                status: 400,
                message: format!("{since:?} is not a commit"),
            });
        }
        const PAGE: usize = 100;
        // The host lists at most 3000 files of a comparison; a longer one is read as far
        // as it goes, which still marks the sources among the first changed.
        const PAGES: usize = 30;
        let base = self.base(repository)?;
        let mut changed = Changed::default();
        for page in 1..=PAGES {
            let compare: Compare = self.call(
                "GET",
                &format!(
                    "/repos/{repository}/compare/{since}...{base}?per_page={PAGE}&page={page}"
                ),
                None,
                "a comparison",
            )?;
            let count = compare.files.len();
            for file in compare.files {
                if let Some(old) = file.previous_filename {
                    changed.renamed.push((old, file.filename.clone()));
                }
                changed.paths.push(file.filename);
            }
            if count < PAGE {
                break;
            }
        }
        Ok(changed)
    }
}
